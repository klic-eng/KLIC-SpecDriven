// tests/muse_storage_test.rs
use gido::muse::{storage::JsonlStorage, state::StorageState, types::Observation};
use std::path::PathBuf;
use tempfile::TempDir;

fn create_test_obs(id: &str) -> Observation {
    Observation {
        id: id.to_string(),
        timestamp: chrono::Utc::now(),
        event_type: "TestEvent".to_string(),
        data: serde_json::json!({"test": true}),
    }
}

#[tokio::test]
async fn test_storage_append_observation() {
    let temp_dir = tempfile::tempdir().unwrap();
    let storage = JsonlStorage::new(temp_dir.path().join("observations.jsonl"));

    let obs = create_test_obs("test-001");

    storage.append(&obs).await.unwrap();

    let loaded = storage.load_all::<Observation>().await.unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].id, "test-001");
}

#[tokio::test]
async fn test_storage_persistence() {
    let temp_dir = tempfile::tempdir().unwrap();
    let file_path = temp_dir.path().join("observations.jsonl");

    // 첫 번째 저장
    let storage1 = JsonlStorage::new(file_path.clone());
    storage1.append(&create_test_obs("obs-1")).await.unwrap();

    // 두 번째 로드 (파일에서 다시 읽기)
    let storage2 = JsonlStorage::new(file_path);
    let loaded = storage2.load_all::<Observation>().await.unwrap();

    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].id, "obs-1");
}
