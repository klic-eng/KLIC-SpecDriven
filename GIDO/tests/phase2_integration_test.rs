//! Phase 2 완료 검증 통합 테스트

use gido::muse::{
    errors::ErrorLearning,
    session_store::SessionStore,
    memvid_store::MuseStore,
    observer::Observer,
    rules::{Rule, RuleManager, RulePriority},
    sync::{ConflictResolution, SyncEngine},
};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tempfile::TempDir;

fn temp_muse_store() -> MuseStore {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join("gido_test_phase2");
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join(format!("test_{}_{}.muse", std::process::id(), id));
    MuseStore::create(path).unwrap()
}

#[tokio::test]
async fn test_phase2_full_data_flow() {
    let temp_dir = TempDir::new().unwrap();
    let store = temp_muse_store();
    let observer = Observer::new();
    let memory = SessionStore::new(temp_muse_store());

    // 1. Observer로 관찰
    let obs = observer
        .observe_event("UserPromptSubmit", serde_json::json!({"prompt": "test"}))
        .await;

    // 2. Store에 저장
    let uri = format!("gido://muse/observation/{}", obs.id);
    let json_bytes = serde_json::to_vec(&obs).unwrap();
    store
        .put_and_commit(&uri, &obs.id, &json_bytes, vec![("type", "observation")])
        .await
        .unwrap();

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
    error_learning
        .track("CompilationError", "missing semicolon")
        .await
        .unwrap();

    let patterns = error_learning.get_patterns("CompilationError").unwrap();
    assert_eq!(patterns.len(), 1);
}

#[tokio::test]
async fn test_phase2_sync_with_conflict_resolution() {
    let temp_dir = TempDir::new().unwrap();
    let store = temp_muse_store();
    let sync = SyncEngine::new(temp_dir.path(), Arc::new(store));

    // 충돌 상황 시뮬레이션
    let md_path = temp_dir.path().join("memory.md");
    std::fs::write(&md_path, "# Human Content").unwrap();

    // KeepMarkdown 전략 테스트
    sync.sync_with_resolution(ConflictResolution::KeepMarkdown)
        .await
        .unwrap();

    let content = std::fs::read_to_string(&md_path).unwrap();
    assert!(content.contains("# Human Content")); // 사람 편집 보존
}
