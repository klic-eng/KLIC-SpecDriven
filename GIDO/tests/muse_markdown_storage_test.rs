// tests/muse/markdown_storage_test.rs
use gido::muse::markdown::{MarkdownEntry, MarkdownStorage, MarkdownType};
use tempfile::TempDir;

#[tokio::test]
async fn test_storage_initialize_creates_files() {
    let temp_dir = TempDir::new().unwrap();
    let storage = MarkdownStorage::new(temp_dir.path());

    storage.initialize().await.unwrap();

    assert!(temp_dir
        .path()
        .join(".gido")
        .join("muse")
        .join("soul.md")
        .exists());
    assert!(temp_dir
        .path()
        .join(".gido")
        .join("muse")
        .join("memory.md")
        .exists());
    assert!(temp_dir
        .path()
        .join(".gido")
        .join("muse")
        .join("heartbeat.md")
        .exists());
}

#[tokio::test]
async fn test_storage_read_soul() {
    let temp_dir = TempDir::new().unwrap();
    let storage = MarkdownStorage::new(temp_dir.path());

    storage.initialize().await.unwrap();

    let soul = storage.read(MarkdownType::Soul).await.unwrap();
    assert!(soul.contains("# SOUL"));
    assert!(soul.contains("GIDO 어시스턴트"));
}

#[tokio::test]
async fn test_storage_append_memory() {
    let temp_dir = TempDir::new().unwrap();
    let storage = MarkdownStorage::new(temp_dir.path());

    storage.initialize().await.unwrap();

    let entry = MarkdownEntry::new(
        "Test Pattern".to_string(),
        "Learned a new pattern".to_string(),
        vec!["pattern".to_string()],
    );

    storage.append(MarkdownType::Memory, &entry).await.unwrap();

    let memory = storage.read(MarkdownType::Memory).await.unwrap();
    assert!(memory.contains("## Test Pattern"));
    assert!(memory.contains("Learned a new pattern"));
}

#[tokio::test]
async fn test_storage_append_heartbeat() {
    let temp_dir = TempDir::new().unwrap();
    let storage = MarkdownStorage::new(temp_dir.path());

    storage.initialize().await.unwrap();

    let entry = MarkdownEntry::new(
        "Session Complete".to_string(),
        "Finished Phase 2.5".to_string(),
        vec!["phase2.5".to_string()],
    );

    storage
        .append(MarkdownType::Heartbeat, &entry)
        .await
        .unwrap();

    let heartbeat = storage.read(MarkdownType::Heartbeat).await.unwrap();
    assert!(heartbeat.contains("## Session Complete"));
}
