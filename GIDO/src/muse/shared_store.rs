//! Shared MuseStore singleton for knowledge.muse
//!
//! **중요:** 이 싱글톤은 `knowledge.muse` (MUSE 도메인)에만 해당.
//! `SponteStore`는 트랙별 별도 파일(`.gido/sponte/{track}/beliefs.sponte`)을 사용하므로
//! **이 싱글톤에 포함되지 않음**. SponteStore는 기존 방식 유지.

use std::sync::{Arc, Mutex};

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
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create muse directory: {}", e))?;
    }
    let muse = MuseStore::open_or_create(path)
        .map_err(|e| format!("Failed to open knowledge.muse: {}", e))?;
    let store = Arc::new(muse);
    *guard = Some(Arc::clone(&store));
    Ok(store)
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
}
