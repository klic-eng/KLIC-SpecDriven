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
            std::fs::create_dir_all(parent).ok();
        }

        Self { file_path }
    }

    /// Observation 추가 (append)
    pub async fn append<T: Serialize>(&self, item: &T) -> Result<(), String> {
        let json =
            serde_json::to_string(item).map_err(|e| format!("Failed to serialize: {}", e))?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file_path)
            .map_err(|e| format!("Failed to open file: {}", e))?;

        writeln!(file, "{}", json).map_err(|e| format!("Failed to write: {}", e))?;

        Ok(())
    }

    /// 전체 아이템 로드 (파일 없으면 빈 Vec 반환)
    pub async fn load_all<T: DeserializeOwned>(&self) -> Result<Vec<T>, String> {
        if !self.file_path.exists() {
            return Ok(Vec::new());
        }

        let file =
            File::open(&self.file_path).map_err(|e| format!("Failed to open file: {}", e))?;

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
        // 파일 삭제 (존재하는 경우)
        if self.file_path.exists() {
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
