// tests/muse_sync_test.rs
use gido::muse::{
    sync::{SyncEngine, ConflictResolution},
    state::{StorageState, MarkdownFile},
    storage::JsonlStorage,
    types::Observation,
};
use tempfile::TempDir;
use chrono::Utc;

fn create_test_observation() -> Observation {
    Observation {
        id: "test-001".to_string(),
        timestamp: Utc::now(),
        event_type: "TestEvent".to_string(),
        data: serde_json::json!({}),
    }
}

#[tokio::test]
async fn test_sync_jsonl_to_markdown() {
    let temp_dir = TempDir::new().unwrap();
    let storage_path = temp_dir.path().join("observations.jsonl");
    let storage = JsonlStorage::new(storage_path.clone());

    // JSONL에 데이터 추가
    storage.append(&create_test_observation()).await.unwrap();

    let sync = SyncEngine::new(temp_dir.path(), JsonlStorage::new(storage_path));

    // Markdown로 동기화
    sync.jsonl_to_markdown().await.unwrap();

    // Markdown 파일이 생성되었는지 확인
    let markdown_path = temp_dir.path().join("memory.md");
    assert!(markdown_path.exists());
}

#[tokio::test]
async fn test_conflict_resolution_keep_markdown() {
    let temp_dir = TempDir::new().unwrap();
    let storage_path = temp_dir.path().join("observations.jsonl");

    // Markdown에 먼저 쓰기
    let md_path = temp_dir.path().join("memory.md");
    std::fs::write(&md_path, "# Manual Edit\n").unwrap();

    // JSONL에도 데이터 추가 (충돌 상황)
    let storage = JsonlStorage::new(storage_path.clone());
    storage.append(&create_test_observation()).await.unwrap();

    let sync = SyncEngine::new(temp_dir.path(), JsonlStorage::new(storage_path));

    // KeepMarkdown 전략으로 동기화
    sync.sync_with_resolution(ConflictResolution::KeepMarkdown).await.unwrap();

    let content = std::fs::read_to_string(&md_path).unwrap();
    assert!(content.contains("# Manual Edit")); // 사람 편집 유지
}
