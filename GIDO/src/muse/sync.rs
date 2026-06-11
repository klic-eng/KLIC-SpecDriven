//! MUSE Sync Engine
//!
//! JSONL(기계용)과 Markdown(사람용) 사이의 동기화를 관리

use crate::muse::memvid_store::MuseStore;
use crate::muse::scopes::ScopeRegistry;
use crate::muse::{
    markdown::{MarkdownEntry, MarkdownStorage, MarkdownType},
    state::{MarkdownFile, StorageState},
    types::Observation,
};
use std::path::Path;
use std::sync::Arc;

/// 충돌 해결 전략
#[derive(Default)]
pub enum ConflictResolution {
    /// 사람 편집 우선 (기본)
    #[default]
    KeepMarkdown,
    /// 자동화 우선
    KeepJsonl,
    /// 병합 시도
    Merge,
    /// 사용자에게 묻기
    PromptUser,
}

/// 동기화 엔진
pub struct SyncEngine {
    base_dir: std::path::PathBuf,
    store: Arc<MuseStore>,
}

impl SyncEngine {
    pub fn new(base_dir: &Path, store: Arc<MuseStore>) -> Self {
        Self {
            base_dir: base_dir.to_path_buf(),
            store,
        }
    }

    /// JSONL → Markdown 동기화
    pub async fn jsonl_to_markdown(&self) -> Result<(), String> {
        // 관찰 데이터를 로드
        let observations = self
            .store
            .get_json_by_scope(ScopeRegistry::MUSE_OBSERVATION)
            .await?;

        // Markdown 파일에 추가
        let md_path = self.base_dir.join("memory.md");
        let mut content = read_optional_file_no_follow(&md_path)?;

        // 세션 요약 생성
        let summary = format!(
            "\n## Session Summary ({})\n- Observations: {}\n",
            chrono::Utc::now().format("%Y-%m-%d"),
            observations.len()
        );

        content.push_str(&summary);
        write_file_no_follow(&md_path, content)?;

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
        // memvid 수정 시간 확인
        let json_time = self.get_file_modified_time(self.store.path()).await;

        // Markdown 수정 시간 확인
        let md_path = self.base_dir.join("memory.md");
        let md_time = self.get_file_modified_time(&md_path).await;

        // 비교하여 상태 반환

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
        if !is_real_file(path) {
            return None;
        }
        std::fs::symlink_metadata(path)
            .ok()
            .and_then(|m| m.modified().ok())
    }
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
        return Err(format!("Path is not a real directory: {}", path.display()));
    }

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        ensure_real_dir(parent)?;
    }
    std::fs::create_dir(path).map_err(|e| format!("Failed to create directory: {}", e))
}

fn read_optional_file_no_follow(path: &Path) -> Result<String, String> {
    if !path_exists_no_follow(path) {
        return Ok(String::new());
    }
    if !is_real_file(path) {
        return Err(format!("Path is not a real file: {}", path.display()));
    }
    std::fs::read_to_string(path).map_err(|e| format!("Failed to read markdown: {}", e))
}

fn write_file_no_follow(path: &Path, content: String) -> Result<(), String> {
    if path_exists_no_follow(path) && !is_real_file(path) {
        return Err(format!("Path is not a real file: {}", path.display()));
    }
    if let Some(parent) = path.parent() {
        ensure_real_dir(parent)?;
    }
    std::fs::write(path, content).map_err(|e| format!("Failed to write markdown: {}", e))
}

/// Markdown 동기화 엔진
pub struct MarkdownSync {
    store: Arc<MuseStore>,
    md_storage: MarkdownStorage,
}

impl MarkdownSync {
    /// 새 동기화 엔진 생성
    pub fn new(store: Arc<MuseStore>, md_storage: MarkdownStorage) -> Self {
        Self { store, md_storage }
    }

    /// observations.jsonl → MEMORY.md 동기화
    pub async fn sync_to_memory(&self) -> Result<(), String> {
        // 관찰 데이터 로드
        let json_values = self
            .store
            .get_json_by_scope(ScopeRegistry::MUSE_OBSERVATION)
            .await?;

        // Convert to Observation
        let observations: Vec<Observation> = json_values
            .into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect();

        if observations.is_empty() {
            return Ok(());
        }

        // 패턴 발견 내용 추출
        let patterns: Vec<_> = observations
            .iter()
            .filter(|obs| obs.event_type == "PatternDetected")
            .collect();

        if !patterns.is_empty() {
            let entry = MarkdownEntry::new(
                "자동 동기화된 패턴".to_string(),
                format!(
                    "{}개의 패턴이 발견되었습니다.\n\n{}",
                    patterns.len(),
                    patterns
                        .iter()
                        .enumerate()
                        .map(|(i, obs)| {
                            let pattern = obs
                                .data
                                .get("pattern")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Unknown");
                            let desc = obs
                                .data
                                .get("description")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            format!("{}. **{}**: {}", i + 1, pattern, desc)
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                ),
                vec!["sync".to_string(), "pattern".to_string()],
            );

            self.md_storage.append(MarkdownType::Memory, &entry).await?;
        }

        // 에러 해결 내용 추출
        let errors: Vec<_> = observations
            .iter()
            .filter(|obs| obs.event_type == "ErrorResolved")
            .collect();

        if !errors.is_empty() {
            let entry = MarkdownEntry::new(
                "자동 동기화된 에러 해결".to_string(),
                format!(
                    "{}개의 에러가 해결되었습니다.\n\n{}",
                    errors.len(),
                    errors
                        .iter()
                        .enumerate()
                        .map(|(i, obs)| {
                            let error = obs
                                .data
                                .get("error")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Unknown");
                            let solution = obs
                                .data
                                .get("solution")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            format!("{}. **{}**: {}", i + 1, error, solution)
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                ),
                vec!["sync".to_string(), "error".to_string()],
            );

            self.md_storage.append(MarkdownType::Memory, &entry).await?;
        }

        Ok(())
    }

    /// 관찰 데이터를 HEARTBEAT.md에 기록
    pub async fn log_heartbeat(&self, activity: &str) -> Result<(), String> {
        let entry = MarkdownEntry::new(
            "세션 활동".to_string(),
            activity.to_string(),
            vec!["heartbeat".to_string()],
        );

        self.md_storage
            .append(MarkdownType::Heartbeat, &entry)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[tokio::test]
    async fn jsonl_to_markdown_rejects_symlinked_memory_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        let muse_path = dir.path().join("knowledge.muse");
        let memory_path = dir.path().join("memory.md");
        std::fs::write(outside.path(), "outside").unwrap();
        std::os::unix::fs::symlink(outside.path(), &memory_path).unwrap();
        let store = Arc::new(MuseStore::create(muse_path).unwrap());
        let sync = SyncEngine::new(dir.path(), store);

        assert!(sync.jsonl_to_markdown().await.is_err());
        assert_eq!(std::fs::read_to_string(outside.path()).unwrap(), "outside");
    }
}
