//! Shared MuseStore singleton for knowledge.muse
//!
//! **중요:** 이 싱글톤은 `knowledge.muse` (MUSE 도메인)에만 해당.
//! `SponteStore`는 트랙별 별도 파일(`.gido/sponte/{track}/beliefs.sponte`)을 사용하므로
//! **이 싱글톤에 포함되지 않음**. SponteStore는 기존 방식 유지.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::gido_paths;
use crate::muse::memvid_store::MuseStore;

/// knowledge.muse 전용 싱글톤. SponteStore는 별도 파일 사용.
///
/// `Mutex<Option<>>` 기반 lazy 초기화 — 초기화 실패 시 재시도 가능.
pub static SHARED_MUSE: Mutex<Option<Arc<MuseStore>>> = Mutex::new(None);

/// Get shared MuseStore singleton
///
/// 프로덕션 코드에서 knowledge.muse에 접근할 때 사용.
/// 첫 호출 시 파일을 열고, 이후 호출에서는 캐시된 인스턴스 반환.
///
/// **테스트에서는 사용하지 마세요.** 테스트에서는 `MuseStore::create(temp_path)`를
/// 직접 사용하여 격리를 유지해야 합니다.
///
/// # Errors
///
/// - `.gido/muse/` 디렉토리 생성 실패
/// - memvid 파일 열기 실패 (다른 프로세스가 이미 사용 중인 경우 포함)
pub fn shared_muse_store() -> Result<Arc<MuseStore>, String> {
    let mut guard = SHARED_MUSE
        .lock()
        .map_err(|e| format!("Lock poisoned: {}", e))?;
    if let Some(ref store) = *guard {
        return Ok(Arc::clone(store));
    }
    let path = gido_paths::muse_memvid();
    if let Some(parent) = path.parent() {
        ensure_real_dir(parent).map_err(|e| format!("Failed to create muse directory: {}", e))?;
    }
    let muse =
        open_or_recover(path).map_err(|e| format!("Failed to open knowledge.muse: {}", e))?;
    let store = Arc::new(muse);
    *guard = Some(Arc::clone(&store));
    Ok(store)
}

fn open_or_recover(path: PathBuf) -> Result<MuseStore, String> {
    match MuseStore::open_or_create(path.clone()) {
        Ok(store) => Ok(store),
        Err(primary_error) => {
            if let Some(pid) = running_web_pid() {
                return Err(format!(
                    "{}; web server PID {} is running, so recovery was skipped to avoid mutating an active knowledge store",
                    primary_error, pid
                ));
            }
            recover_muse_store(path, primary_error)
        }
    }
}

fn recover_muse_store(path: PathBuf, primary_error: String) -> Result<MuseStore, String> {
    if path_exists_no_follow(&path) && !is_real_file(&path) {
        return Err(format!(
            "{}; knowledge store path is not a real file: {}",
            primary_error,
            path.display()
        ));
    }

    let archive = corrupt_archive_path(&path);
    if is_real_file(&path) {
        std::fs::rename(&path, &archive).map_err(|e| {
            format!(
                "{}; failed to preserve corrupt store at {}: {}",
                primary_error,
                archive.display(),
                e
            )
        })?;
        eprintln!(
            "[muse] preserved unreadable knowledge store at {}",
            archive.display()
        );
    }

    let backup = backup_path(&path);
    if is_real_file(&backup) {
        std::fs::copy(&backup, &path).map_err(|e| {
            format!(
                "{}; failed to restore backup {}: {}",
                primary_error,
                backup.display(),
                e
            )
        })?;
        match MuseStore::open(path.clone()) {
            Ok(store) => return Ok(store),
            Err(backup_error) => {
                let restored_archive = corrupt_archive_path(&path);
                if is_real_file(&path) {
                    std::fs::rename(&path, &restored_archive).map_err(|e| {
                        format!(
                            "{}; restored backup {} failed to open: {}; failed to preserve restored copy at {}: {}",
                            primary_error,
                            backup.display(),
                            backup_error,
                            restored_archive.display(),
                            e
                        )
                    })?;
                }
                eprintln!(
                    "[muse] backup {} is unreadable; starting with a new knowledge store",
                    backup.display()
                );
            }
        }
    }

    MuseStore::create(path).map_err(|e| {
        format!(
            "{}; no readable backup was found and creating a new store failed: {}",
            primary_error, e
        )
    })
}

fn backup_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy())
        .unwrap_or_else(|| "knowledge.muse".into());
    path.with_file_name(format!("{file_name}.bak"))
}

fn corrupt_archive_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy())
        .unwrap_or_else(|| "knowledge.muse".into());
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    path.with_file_name(format!("{file_name}.corrupt.{timestamp}"))
}

fn running_web_pid() -> Option<u32> {
    let pid_path = gido_paths::web_pid_file();
    if !is_real_file(&pid_path) {
        return None;
    }
    let pid = std::fs::read_to_string(pid_path)
        .ok()?
        .trim()
        .parse::<u32>()
        .ok()?;
    if pid == std::process::id() {
        return None;
    }
    if process_exists(pid) {
        Some(pid)
    } else {
        None
    }
}

#[cfg(unix)]
fn process_exists(pid: u32) -> bool {
    std::process::Command::new("kill")
        .args(["-0", &pid.to_string()])
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn process_exists(_pid: u32) -> bool {
    false
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn ensure_real_dir(path: &Path) -> Result<(), String> {
    if path_exists_no_follow(path) {
        if is_real_dir(path) {
            return Ok(());
        }
        return Err(format!("path is not a real directory: {}", path.display()));
    }

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        ensure_real_dir(parent)?;
    }
    std::fs::create_dir(path).map_err(|e| e.to_string())
}

/// Reset shared store (테스트 전용)
#[cfg(test)]
pub fn reset_shared_store() {
    if let Ok(mut guard) = SHARED_MUSE.lock() {
        *guard = None;
    }
}

/// Initialize shared store with a temp file for test isolation.
///
/// Creates a temporary `.muse` file and installs it as the singleton,
/// so tests never touch the real `knowledge.muse` (which may be locked
/// by a running GIDO server). Idempotent — safe to call multiple times.
#[cfg(test)]
pub fn init_test_store() {
    let mut guard = SHARED_MUSE.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_some() {
        return;
    }
    let dir = tempfile::tempdir().expect("Failed to create temp dir for test MuseStore");
    let path = dir.path().join("test.muse");
    let store = MuseStore::create(path).expect("Failed to create test MuseStore");
    *guard = Some(Arc::new(store));
    // TempDir must outlive the MuseStore. `forget` prevents cleanup
    // until the process exits — acceptable for test-only code.
    std::mem::forget(dir);
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_shared_store_returns_same_instance() {
        reset_shared_store();
        init_test_store();
        let store1 = shared_muse_store();
        let store2 = shared_muse_store();
        assert_eq!(Arc::as_ptr(&store1.unwrap()), Arc::as_ptr(&store2.unwrap()));
    }

    #[test]
    fn test_temp_store_isolation() {
        let dir = TempDir::new().unwrap();
        let path1 = dir.path().join("test1.muse");
        let path2 = dir.path().join("test2.muse");
        let store1 = MuseStore::create(path1).unwrap();
        let store2 = MuseStore::create(path2).unwrap();
        assert_ne!(store1.path(), store2.path());
    }

    #[cfg(unix)]
    #[test]
    fn recover_muse_store_rejects_symlinked_store_path() {
        let dir = TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(outside.path(), "outside").unwrap();
        let link = dir.path().join("knowledge.muse");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();

        assert!(recover_muse_store(link.clone(), "primary".to_string()).is_err());
        assert_eq!(std::fs::read_to_string(outside.path()).unwrap(), "outside");
        assert!(link.symlink_metadata().unwrap().file_type().is_symlink());
    }
}
