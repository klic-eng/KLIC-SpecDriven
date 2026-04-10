// tests/muse_memory_test.rs
use gido::muse::{memory::Memory, memvid_store::MuseStore};
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_muse_store() -> MuseStore {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join("gido_test_memory");
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join(format!("test_{}_{}.muse", std::process::id(), id));
    MuseStore::create(path).unwrap()
}

#[tokio::test]
async fn test_memory_store_and_recall() {
    let store = temp_muse_store();
    let memory = Memory::new(store);

    // 기억 저장
    memory.store("test-key", "test-value").await.unwrap();

    // 기억 회상
    let recalled = memory.recall("test-key").await.unwrap();
    assert_eq!(recalled, Some("test-value".to_string()));
}

#[tokio::test]
async fn test_memory_recall_nonexistent() {
    let store = temp_muse_store();
    let memory = Memory::new(store);

    let recalled = memory.recall("nonexistent-key").await.unwrap();
    assert_eq!(recalled, None);
}

#[tokio::test]
async fn test_memory_search_by_prefix() {
    let store = temp_muse_store();
    let memory = Memory::new(store);

    // 여러 기억 저장
    memory
        .store("session:context:user", "user123")
        .await
        .unwrap();
    memory
        .store("session:context:project", "gido")
        .await
        .unwrap();
    memory.store("other:key", "value").await.unwrap();

    // 접두사로 검색
    let results = memory.search_prefix("session:context:").await.unwrap();
    assert_eq!(results.len(), 2);
}
