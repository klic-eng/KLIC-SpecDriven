use gido::sponte::session::{ExperimentRecord, Session};
use tempfile::TempDir;

#[test]
fn test_session_create_and_append() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("session.md");

    let mut session = Session::new("src/queries/slow_query.sql", "code");
    assert_eq!(session.current_strategy_round, 0);
    assert!(session.experiments.is_empty());

    session.append_experiment(ExperimentRecord {
        id: "R1".to_string(),
        score_before: None,
        score_after: 42.5,
        status: "KEEP".to_string(),
        description: "Add index hint".to_string(),
        retrieval_reasoning: "Already known: nothing\nGoal: baseline measurement".to_string(),
        belief_update: "Confirmed: index hint effective".to_string(),
        research_bottleneck: None,
        research_sources: vec![],
        research_duration_ms: None,
        lines_added: 0,
        lines_removed: 0,
    });

    assert_eq!(session.experiments.len(), 1);
    assert_eq!(session.best_score, Some(42.5));

    session.save(&path).unwrap();

    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.contains("## 실험 기록"));
    assert!(content.contains("### Experiment R1"));
    assert!(content.contains("KEEP"));
    assert!(content.contains("Retrieval Reasoning"));
}

#[test]
fn test_session_reload() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("session.md");

    let mut session = Session::new("target.sql", "code");
    session.append_experiment(ExperimentRecord {
        id: "R1".to_string(),
        score_before: None,
        score_after: 42.5,
        status: "KEEP".to_string(),
        description: "test".to_string(),
        retrieval_reasoning: "reasoning".to_string(),
        belief_update: "update".to_string(),
        research_bottleneck: None,
        research_sources: vec![],
        research_duration_ms: None,
        lines_added: 0,
        lines_removed: 0,
    });
    session.save(&path).unwrap();

    let reloaded = Session::load(&path).unwrap();
    assert_eq!(reloaded.experiments.len(), 1);
    assert_eq!(reloaded.target, "target.sql");
}
