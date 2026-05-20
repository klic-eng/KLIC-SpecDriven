// tests/muse_storage_test.rs
use gido::muse::{memvid_store::MuseStore, types::Observation};
use std::sync::atomic::{AtomicU64, Ordering};

fn create_test_obs(id: &str) -> Observation {
    Observation {
        id: id.to_string(),
        timestamp: chrono::Utc::now(),
        event_type: "TestEvent".to_string(),
        data: serde_json::json!({"test": true}),
    }
}

fn temp_muse_store() -> MuseStore {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join("gido_test_storage");
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join(format!("test_{}_{}.muse", std::process::id(), id));
    MuseStore::create(path).unwrap()
}

#[tokio::test]
async fn test_storage_append_observation() {
    let store = temp_muse_store();

    let obs = create_test_obs("test-001");
    let uri = format!("gido://muse/observation/{}", obs.id);
    let json_bytes = serde_json::to_vec(&obs).unwrap();

    store
        .put_and_commit(&uri, &obs.id, &json_bytes, vec![("type", "observation")])
        .await
        .unwrap();

    let loaded = store
        .get_json_by_scope("gido://muse/observation/")
        .await
        .unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0]["id"], "test-001");
}

#[tokio::test]
async fn test_storage_persistence() {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join("gido_test_persistence");
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join(format!("test_{}_{}.muse", std::process::id(), id));

    // 첫 번째 저장
    let store1 = MuseStore::create(path.clone()).unwrap();
    let obs = create_test_obs("obs-1");
    let uri = format!("gido://muse/observation/{}", obs.id);
    let json_bytes = serde_json::to_vec(&obs).unwrap();
    store1
        .put_and_commit(&uri, &obs.id, &json_bytes, vec![("type", "observation")])
        .await
        .unwrap();
    drop(store1); // Close the store

    // 두 번째 로드 (파일에서 다시 읽기)
    let store2 = MuseStore::open(path).unwrap();
    let loaded = store2
        .get_json_by_scope("gido://muse/observation/")
        .await
        .unwrap();

    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0]["id"], "obs-1");
}
