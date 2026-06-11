//! MUSE Storage
//!
//! JSONL 기반 저장소 - 빠른 검색과 자동 분석을 위한 기계용 저장

use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, Write};
use std::path::Path;

/// JSONL Storage
#[deprecated(since = "0.2.0", note = "Use MuseStore (memvid-backed) instead")]
#[allow(deprecated)]
pub struct JsonlStorage {
    file_path: std::path::PathBuf,
}

#[allow(deprecated)]
impl JsonlStorage {
    /// 새 저장소 생성
    pub fn new(file_path: std::path::PathBuf) -> Self {
        // 디렉토리가 없으면 생성
        if let Some(parent) = file_path.parent() {
            ensure_real_dir(parent).ok();
        }

        Self { file_path }
    }

    fn ensure_parent_dir(&self) -> Result<(), String> {
        if let Some(parent) = self.file_path.parent() {
            ensure_real_dir(parent)?;
        }
        Ok(())
    }

    fn writable_file_path(&self) -> Result<&Path, String> {
        self.ensure_parent_dir()?;
        if path_exists_no_follow(&self.file_path) && !is_real_file(&self.file_path) {
            return Err(format!(
                "Storage path is not a real file: {}",
                self.file_path.display()
            ));
        }

        Ok(&self.file_path)
    }

    fn existing_file_path(&self) -> Result<Option<&Path>, String> {
        self.ensure_parent_dir()?;
        if !path_exists_no_follow(&self.file_path) {
            return Ok(None);
        }
        if !is_real_file(&self.file_path) {
            return Err(format!(
                "Storage path is not a real file: {}",
                self.file_path.display()
            ));
        }

        Ok(Some(&self.file_path))
    }

    /// Observation 추가 (append)
    pub async fn append<T: Serialize>(&self, item: &T) -> Result<(), String> {
        let json =
            serde_json::to_string(item).map_err(|e| format!("Failed to serialize: {}", e))?;
        let path = self.writable_file_path()?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|e| format!("Failed to open file: {}", e))?;

        writeln!(file, "{}", json).map_err(|e| format!("Failed to write: {}", e))?;

        Ok(())
    }

    /// 전체 아이템 로드 (파일 없으면 빈 Vec 반환)
    pub async fn load_all<T: DeserializeOwned>(&self) -> Result<Vec<T>, String> {
        let Some(path) = self.existing_file_path()? else {
            return Ok(Vec::new());
        };

        let file = File::open(path).map_err(|e| format!("Failed to open file: {}", e))?;

        let reader = std::io::BufReader::new(file);
        let mut items = Vec::new();

        for line in reader.lines() {
            let line = line.map_err(|e| format!("Failed to read line: {}", e))?;
            if line.trim().is_empty() {
                continue;
            }
            let item: T =
                serde_json::from_str(&line).map_err(|e| format!("Failed to parse JSON: {}", e))?;
            items.push(item);
        }

        Ok(items)
    }

    /// 마지막 아이템 조회
    pub async fn get_last<T: DeserializeOwned>(&self) -> Result<Option<T>, String> {
        let items = self.load_all::<T>().await?;
        Ok(items.into_iter().last())
    }

    /// 전체 아이템 저장 (덮어쓰기)
    pub async fn save_all<T: Serialize>(&self, items: &[T]) -> Result<(), String> {
        self.ensure_parent_dir()?;
        // 파일 삭제 (존재하는 경우)
        if path_exists_no_follow(&self.file_path) {
            if !is_real_file(&self.file_path) {
                return Err(format!(
                    "Storage path is not a real file: {}",
                    self.file_path.display()
                ));
            }
            std::fs::remove_file(&self.file_path)
                .map_err(|e| format!("Failed to remove file: {}", e))?;
        }

        // 모든 아이템 append
        for item in items {
            self.append(item).await?;
        }

        Ok(())
    }

    /// 파일 경로 반환
    pub fn path(&self) -> &Path {
        &self.file_path
    }
}

fn path_exists_no_follow(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

fn is_real_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

fn is_real_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
}

fn ensure_real_dir(path: &Path) -> Result<(), String> {
    if path_exists_no_follow(path) {
        if is_real_dir(path) {
            return Ok(());
        }
        return Err(format!(
            "Storage dir is not a real directory: {}",
            path.display()
        ));
    }

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        ensure_real_dir(parent)?;
    }
    std::fs::create_dir(path).map_err(|e| format!("Failed to create storage dir: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[tokio::test]
    async fn jsonl_storage_rejects_symlinked_files() {
        let dir = tempfile::tempdir().expect("dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        let link = dir.path().join("items.jsonl");
        std::os::unix::fs::symlink(outside.path(), &link).expect("jsonl symlink");

        let storage = JsonlStorage::new(link);

        assert!(storage.append(&"item").await.is_err());
        assert!(storage.load_all::<String>().await.is_err());
        assert!(storage.save_all(&["item"]).await.is_err());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn jsonl_storage_rejects_symlinked_parent_dir() {
        let dir = tempfile::tempdir().expect("dir");
        let outside = tempfile::tempdir().expect("outside dir");
        let link_dir = dir.path().join("storage");
        std::os::unix::fs::symlink(outside.path(), &link_dir).expect("storage symlink");
        let storage = JsonlStorage::new(link_dir.join("items.jsonl"));

        assert!(storage.append(&"item").await.is_err());
        assert!(!outside.path().join("items.jsonl").exists());
    }
}
