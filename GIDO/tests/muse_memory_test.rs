// tests/muse_memory_test.rs
use gido::muse::{memory::Memory, storage::JsonlStorage, types::Observation};
use tempfile::TempDir;

#[tokio::test]
async fn test_memory_store_and_recall() {
    let temp_dir = TempDir::new().unwrap();
    let storage = JsonlStorage::new(temp_dir.path().join("observations.jsonl"));
    let memory = Memory::new(storage);

    // 기억 저장
    memory.store("test-key", "test-value").await.unwrap();

    // 기억 회상
    let recalled = memory.recall("test-key").await.unwrap();
    assert_eq!(recalled, Some("test-value".to_string()));
}

#[tokio::test]
async fn test_memory_recall_nonexistent() {
    let temp_dir = TempDir::new().unwrap();
    let storage = JsonlStorage::new(temp_dir.path().join("observations.jsonl"));
    let memory = Memory::new(storage);

    let recalled = memory.recall("nonexistent-key").await.unwrap();
    assert_eq!(recalled, None);
}

#[tokio::test]
async fn test_memory_search_by_prefix() {
    let temp_dir = TempDir::new().unwrap();
    let storage = JsonlStorage::new(temp_dir.path().join("observations.jsonl"));
    let memory = Memory::new(storage);

    // 여러 기억 저장
    memory.store("session:context:user", "user123").await.unwrap();
    memory.store("session:context:project", "gido").await.unwrap();
    memory.store("other:key", "value").await.unwrap();

    // 접두사로 검색
    let results = memory.search_prefix("session:context:").await.unwrap();
    assert_eq!(results.len(), 2);
}
