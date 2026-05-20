//! Phase 2.5 Markdown Storage 완료 검증

use chrono::Utc;
use gido::muse::{
    markdown::{MarkdownEntry, MarkdownStorage, MarkdownType},
    memvid_store::MuseStore,
    sync::MarkdownSync,
    types::Observation,
};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tempfile::TempDir;

fn temp_muse_store() -> MuseStore {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join("gido_test_phase2_5");
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join(format!("test_{}_{}.muse", std::process::id(), id));
    MuseStore::create(path).unwrap()
}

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
    let store = temp_muse_store();

    // Store에 테스트 데이터
    let obs = Observation {
        id: "test-001".to_string(),
        timestamp: Utc::now(),
        event_type: "PatternDetected".to_string(),
        data: serde_json::json!({
            "pattern": "Test Pattern",
            "description": "Test description"
        }),
    };
    let uri = format!("gido://muse/observation/{}", obs.id);
    let json_bytes = serde_json::to_vec(&obs).unwrap();
    store
        .put_and_commit(&uri, &obs.id, &json_bytes, vec![("type", "observation")])
        .await
        .unwrap();

    // Markdown 저장소
    let md_storage = MarkdownStorage::new(temp_dir.path());
    md_storage.initialize().await.unwrap();

    // 동기화
    let sync = MarkdownSync::new(Arc::new(store), MarkdownStorage::new(temp_dir.path()));
    sync.sync_to_memory().await.unwrap();

    // 확인
    let memory = md_storage.read(MarkdownType::Memory).await.unwrap();
    assert!(memory.contains("자동 동기화된 패턴"));
    assert!(memory.contains("Test Pattern"));
}

#[tokio::test]
async fn test_phase2_5_heartbeat_workflow() {
    let temp_dir = TempDir::new().unwrap();
    let store = temp_muse_store();

    let storage = MarkdownStorage::new(temp_dir.path());
    storage.initialize().await.unwrap();

    // sync for log_heartbeat
    let sync = MarkdownSync::new(Arc::new(store), MarkdownStorage::new(temp_dir.path()));
    sync.log_heartbeat("Test session completed").await.unwrap();

    let heartbeat = storage.read(MarkdownType::Heartbeat).await.unwrap();
    assert!(heartbeat.contains("세션 활동"));
    assert!(heartbeat.contains("Test session completed"));
}
