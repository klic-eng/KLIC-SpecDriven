use gido::sponte::mem::Memory;
use gido::sponte::session::{ExperimentRecord, Session};
use tempfile::TempDir;

#[test]
fn test_resume_no_session_returns_error() {
    let tmp = TempDir::new().unwrap();
    let session_path = tmp.path().join("session.md");

    // Session::load should fail when file doesn't exist
    let result = Session::load(&session_path);
    assert!(result.is_err());
}

#[test]
fn test_resume_with_session_loads_correctly() {
    let tmp = TempDir::new().unwrap();
    let session_path = tmp.path().join("session.md");
    let mem_path = tmp.path().join("mem.md");

    // Create a session with an experiment
    let mut session = Session::new("src/main.rs", "code");
    session.current_strategy_round = 2;
    session.append_experiment(ExperimentRecord {
        id: "R1".to_string(),
        score_before: None,
        score_after: 75.0,
        status: "KEEP".to_string(),
        description: "Refactor error handling".to_string(),
        retrieval_reasoning: "No prior knowledge".to_string(),
        belief_update: "Error handling improved score".to_string(),
        research_bottleneck: None,
        research_sources: vec![],
        research_duration_ms: None,
        lines_added: 0,
        lines_removed: 0,
    });
    session.save(&session_path).unwrap();

    // Create a mem.md
    let mut mem = Memory::default();
    mem.confirmed_facts
        .push("[R1] Error handling improves score".to_string());
    mem.active_hypotheses
        .push("Caching might help".to_string());
    mem.bad_patterns
        .push("[R1] Premature optimization".to_string());
    mem.save(&mem_path).unwrap();

    // Reload and verify session
    let reloaded = Session::load(&session_path).unwrap();
    assert_eq!(reloaded.target, "src/main.rs");
    assert_eq!(reloaded.track, "code");
    assert_eq!(reloaded.current_strategy_round, 2);
    assert_eq!(reloaded.experiments.len(), 1);
    assert_eq!(reloaded.best_score, Some(75.0));

    // Reload and verify memory
    let reloaded_mem = Memory::load(&mem_path).unwrap();
    assert_eq!(reloaded_mem.confirmed_facts.len(), 1);
    assert_eq!(reloaded_mem.active_hypotheses.len(), 1);
    assert_eq!(reloaded_mem.bad_patterns.len(), 1);
}
