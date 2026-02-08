//! MUSE Sync Engine
//!
//! JSONL(기계용)과 Markdown(사람용) 사이의 동기화를 관리

use crate::muse::{
    state::{StorageState, MarkdownFile},
    storage::JsonlStorage,
};
use std::path::Path;

/// 충돌 해결 전략
pub enum ConflictResolution {
    /// 사람 편집 우선 (기본)
    KeepMarkdown,
    /// 자동화 우선
    KeepJsonl,
    /// 병합 시도
    Merge,
    /// 사용자에게 묻기
    PromptUser,
}

impl Default for ConflictResolution {
    fn default() -> Self {
        Self::KeepMarkdown
    }
}

/// 동기화 엔진
pub struct SyncEngine {
    base_dir: std::path::PathBuf,
    storage: JsonlStorage,
}

impl SyncEngine {
    pub fn new(base_dir: &Path, storage: JsonlStorage) -> Self {
        Self {
            base_dir: base_dir.to_path_buf(),
            storage,
        }
    }

    /// JSONL → Markdown 동기화
    pub async fn jsonl_to_markdown(&self) -> Result<(), String> {
        // 관찰 데이터를 로드
        let observations = self.storage.load_all::<serde_json::Value>().await?;

        // Markdown 파일에 추가
        let md_path = self.base_dir.join("memory.md");
        let mut content = std::fs::read_to_string(&md_path).unwrap_or_default();

        // 세션 요약 생성
        let summary = format!(
            "\n## Session Summary ({})\n- Observations: {}\n",
            chrono::Utc::now().format("%Y-%m-%d"),
            observations.len()
        );

        content.push_str(&summary);
        std::fs::write(&md_path, content)
            .map_err(|e| format!("Failed to write markdown: {}", e))?;

        Ok(())
    }

    /// 충돌 해결 전략으로 동기화
    pub async fn sync_with_resolution(&self, resolution: ConflictResolution) -> Result<(), String> {
        match resolution {
            ConflictResolution::KeepMarkdown => {
                // Markdown이 최신, JSONL은 덮어쓰지 않음
                println!("Keeping Markdown (human edit priority)");
            }
            ConflictResolution::KeepJsonl => {
                // JSONL이 최신, Markdown을 다시 생성
                self.jsonl_to_markdown().await?;
            }
            ConflictResolution::Merge => {
                // 양쪽 내용 병합 (간단 구현)
                self.jsonl_to_markdown().await?;
            }
            ConflictResolution::PromptUser => {
                // 사용자에게 물어봄 (CLI에서 처리)
                println!("Conflict detected. Please choose resolution strategy.");
            }
        }
        Ok(())
    }

    /// 상태 확인
    pub async fn check_state(&self) -> StorageState {
        // JSONL 수정 시간 확인
        let json_time = self.get_file_modified_time(&self.storage.path()).await;

        // Markdown 수정 시간 확인
        let md_path = self.base_dir.join("memory.md");
        let md_time = self.get_file_modified_time(&md_path).await;

        // 비교하여 상태 반환
        use std::time::UNIX_EPOCH;
        if let (Some(json), Some(md)) = (json_time, md_time) {
            if json > md {
                StorageState::FreshObservation {
                    timestamp: chrono::Utc::now(),
                    event_type: "JsonModified".to_string(),
                }
            } else if md > json {
                StorageState::HumanEdit {
                    file: MarkdownFile::Memory,
                    markdown_dirty: true,
                }
            } else {
                StorageState::SessionSummary {
                    date: chrono::Utc::now().to_rfc3339(),
                    observation_count: 0,
                    key_patterns: vec![],
                }
            }
        } else {
            StorageState::SessionSummary {
                date: chrono::Utc::now().to_rfc3339(),
                observation_count: 0,
                key_patterns: vec![],
            }
        }
    }

    async fn get_file_modified_time(&self, path: &Path) -> Option<std::time::SystemTime> {
        std::fs::metadata(path)
            .ok()
            .and_then(|m| m.modified().ok())
    }
}
