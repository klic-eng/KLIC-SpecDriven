// tests/muse_sync_test.rs
use chrono::Utc;
use gido::muse::{
    memvid_store::MuseStore,
    sync::{ConflictResolution, SyncEngine},
    types::Observation,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tempfile::TempDir;

fn create_test_observation() -> Observation {
    Observation {
        id: "test-001".to_string(),
        timestamp: Utc::now(),
        event_type: "TestEvent".to_string(),
        data: serde_json::json!({}),
    }
}

fn temp_muse_store() -> Arc<MuseStore> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join("gido_test_sync");
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join(format!("test_{}_{}.muse", std::process::id(), id));
    Arc::new(MuseStore::create(path).unwrap())
}

#[tokio::test]
async fn test_sync_jsonl_to_markdown() {
    let temp_dir = TempDir::new().unwrap();
    let store = temp_muse_store();

    // Store에 데이터 추가
    let obs = create_test_observation();
    let uri = format!("gido://muse/observation/{}", obs.id);
    store
        .put_and_commit(
            &uri,
            &obs.id,
            &serde_json::to_vec(&obs).unwrap(),
            vec![("type", "observation")],
        )
        .await
        .unwrap();

    let sync = SyncEngine::new(temp_dir.path(), store);

    // Markdown로 동기화
    sync.jsonl_to_markdown().await.unwrap();

    // Markdown 파일이 생성되었는지 확인
    let markdown_path = temp_dir.path().join("memory.md");
    assert!(markdown_path.exists());
}

#[tokio::test]
async fn test_conflict_resolution_keep_markdown() {
    let temp_dir = TempDir::new().unwrap();
    let store = temp_muse_store();

    // Markdown에 먼저 쓰기
    let md_path = temp_dir.path().join("memory.md");
    std::fs::write(&md_path, "# Manual Edit\n").unwrap();

    // Store에도 데이터 추가 (충돌 상황)
    let obs = create_test_observation();
    let uri = format!("gido://muse/observation/{}", obs.id);
    store
        .put_and_commit(
            &uri,
            &obs.id,
            &serde_json::to_vec(&obs).unwrap(),
            vec![("type", "observation")],
        )
        .await
        .unwrap();

    let sync = SyncEngine::new(temp_dir.path(), store);

    // KeepMarkdown 전략으로 동기화
    sync.sync_with_resolution(ConflictResolution::KeepMarkdown)
        .await
        .unwrap();

    let content = std::fs::read_to_string(&md_path).unwrap();
    assert!(content.contains("# Manual Edit")); // 사람 편집 유지
}
