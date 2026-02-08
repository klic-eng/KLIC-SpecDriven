//! Phase 2 완료 검증 통합 테스트

use gido::muse::{
    observer::Observer,
    storage::JsonlStorage,
    memory::Memory,
    rules::{Rule, RuleManager, RulePriority},
    errors::{ErrorLearning, ErrorPattern},
    sync::{SyncEngine, ConflictResolution},
    state::MarkdownFile,
};
use tempfile::TempDir;

#[tokio::test]
async fn test_phase2_full_data_flow() {
    let temp_dir = TempDir::new().unwrap();
    let storage_path = temp_dir.path().join("observations.jsonl");
    let storage = JsonlStorage::new(storage_path.clone());
    let observer = Observer::new();
    let memory = Memory::new(JsonlStorage::new(storage_path));

    // 1. Observer로 관찰
    let obs = observer.observe_event(
        "UserPromptSubmit",
        serde_json::json!({"prompt": "test"})
    ).await;

    // 2. Storage에 저장
    storage.append(&obs).await.unwrap();

    // 3. Memory에 기억
    memory.store("last_prompt", "test").await.unwrap();

    // 4. Memory에서 회상
    let recalled = memory.recall("last_prompt").await.unwrap();
    assert_eq!(recalled, Some("test".to_string()));
}

#[tokio::test]
async fn test_phase2_rules_and_errors() {
    // Rules 테스트
    let mut rule_manager = RuleManager::new();
    let rule = Rule {
        id: "test-rule".to_string(),
        name: "Test Rule".to_string(),
        description: "Test description".to_string(),
        priority: RulePriority::High,
        category: "testing".to_string(),
    };
    rule_manager.add(rule).unwrap();

    // Errors 테스트
    let mut error_learning = ErrorLearning::new();
    error_learning.track("CompilationError", "missing semicolon").await.unwrap();

    let patterns = error_learning.get_patterns("CompilationError").unwrap();
    assert_eq!(patterns.len(), 1);
}

#[tokio::test]
async fn test_phase2_sync_with_conflict_resolution() {
    let temp_dir = TempDir::new().unwrap();
    let storage = JsonlStorage::new(temp_dir.path().join("observations.jsonl"));
    let sync = SyncEngine::new(temp_dir.path(), storage);

    // 충돌 상황 시뮬레이션
    let md_path = temp_dir.path().join("memory.md");
    std::fs::write(&md_path, "# Human Content").unwrap();

    // KeepMarkdown 전략 테스트
    sync.sync_with_resolution(ConflictResolution::KeepMarkdown).await.unwrap();

    let content = std::fs::read_to_string(&md_path).unwrap();
    assert!(content.contains("# Human Content")); // 사람 편집 보존
}
