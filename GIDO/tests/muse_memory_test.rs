// tests/muse_session_store_test.rs
use gido::muse::{memvid_store::MuseStore, session_store::SessionStore};
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_muse_store() -> MuseStore {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join("gido_test_session_store");
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join(format!("test_{}_{}.muse", std::process::id(), id));
    MuseStore::create(path).unwrap()
}

#[tokio::test]
async fn test_session_store_and_recall() {
    let store = temp_muse_store();
    let session = SessionStore::new(store);

    session.store("test-key", "test-value").await.unwrap();

    let recalled = session.recall("test-key").await.unwrap();
    assert_eq!(recalled, Some("test-value".to_string()));
}

#[tokio::test]
async fn test_session_store_recall_nonexistent() {
    let store = temp_muse_store();
    let session = SessionStore::new(store);

    let recalled = session.recall("nonexistent-key").await.unwrap();
    assert_eq!(recalled, None);
}

#[tokio::test]
async fn test_session_store_search_by_prefix() {
    let store = temp_muse_store();
    let session = SessionStore::new(store);

    session
        .store("session:context:user", "user123")
        .await
        .unwrap();
    session
        .store("session:context:project", "gido")
        .await
        .unwrap();
    session.store("other:key", "value").await.unwrap();

    let results = session.search_prefix("session:context:").await.unwrap();
    assert_eq!(results.len(), 2);
}
