//! Phase 2.5 Markdown Storage 완료 검증

use chrono::Utc;
use gido::muse::{
    markdown::{MarkdownEntry, MarkdownStorage, MarkdownType},
    storage::JsonlStorage,
    sync::MarkdownSync,
    types::Observation,
};
use tempfile::TempDir;

#[tokio::test]
async fn test_phase2_5_full_workflow() {
    let temp_dir = TempDir::new().unwrap();
    let storage = MarkdownStorage::new(temp_dir.path());

    // 1. 초기화
    storage.initialize().await.unwrap();
    assert!(storage.exists(MarkdownType::Soul));
    assert!(storage.exists(MarkdownType::Memory));
    assert!(storage.exists(MarkdownType::Heartbeat));

    // 2. 읽기
    let soul = storage.read(MarkdownType::Soul).await.unwrap();
    assert!(soul.contains("# SOUL"));
    assert!(soul.contains("GIDO"));

    // 3. 쓰기
    let entry = MarkdownEntry::new(
        "Integration Test".to_string(),
        "Phase 2.5 test passed".to_string(),
        vec!["test".to_string()],
    );
    storage.append(MarkdownType::Memory, &entry).await.unwrap();

    // 4. 확인
    let memory = storage.read(MarkdownType::Memory).await.unwrap();
    assert!(memory.contains("## Integration Test"));
    assert!(memory.contains("Phase 2.5 test passed"));
}

#[tokio::test]
async fn test_phase2_5_sync_workflow() {
    let temp_dir = TempDir::new().unwrap();

    // JSONL에 테스트 데이터
    let jsonl_path = temp_dir
        .path()
        .join(".gido")
        .join("muse")
        .join("observations.jsonl");
    let jsonl_storage = JsonlStorage::new(jsonl_path.clone());

    let obs = Observation {
        id: "test-001".to_string(),
        timestamp: Utc::now(),
        event_type: "PatternDetected".to_string(),
        data: serde_json::json!({
            "pattern": "Test Pattern",
            "description": "Test description"
        }),
    };
    jsonl_storage.append(&obs).await.unwrap();

    // Markdown 저장소
    let md_storage = MarkdownStorage::new(temp_dir.path());
    md_storage.initialize().await.unwrap();

    // 동기화 (create new instances to avoid move)
    let sync = MarkdownSync::new(
        JsonlStorage::new(jsonl_path),
        MarkdownStorage::new(temp_dir.path()),
    );
    sync.sync_to_memory().await.unwrap();

    // 확인 (read from original md_storage)
    let memory = md_storage.read(MarkdownType::Memory).await.unwrap();
    assert!(memory.contains("자동 동기화된 패턴"));
    assert!(memory.contains("Test Pattern"));
}

#[tokio::test]
async fn test_phase2_5_heartbeat_workflow() {
    let temp_dir = TempDir::new().unwrap();

    let storage = MarkdownStorage::new(temp_dir.path());
    storage.initialize().await.unwrap();

    let jsonl_path = temp_dir
        .path()
        .join(".gido")
        .join("muse")
        .join("observations.jsonl");
    let jsonl_storage = JsonlStorage::new(jsonl_path);

    // sync for log_heartbeat
    let sync = MarkdownSync::new(jsonl_storage, MarkdownStorage::new(temp_dir.path()));
    sync.log_heartbeat("Test session completed").await.unwrap();

    let heartbeat = storage.read(MarkdownType::Heartbeat).await.unwrap();
    assert!(heartbeat.contains("세션 활동"));
    assert!(heartbeat.contains("Test session completed"));
}
