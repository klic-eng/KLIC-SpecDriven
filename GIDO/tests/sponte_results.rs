use gido::sponte::results::{append_result, load_results, ExperimentResult, SpecChange};
use gido::sponte::veritas::Verdict;
use tempfile::TempDir;

#[test]
fn test_append_and_load_results() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("experiment_results.jsonl");

    let r1 = ExperimentResult {
        experiment_id: "R1".to_string(),
        track: "code".to_string(),
        timestamp: "2026-03-16T22:00:00+09:00".to_string(),
        description: "Add index hint".to_string(),
        metric_value: 42.5,
        status: Verdict::Keep,
        commit_hash: "abc1234".to_string(),
        reasoning_quality: 0.8,
        wasted_attempts: 0,
        belief_changes: 2,
        changes: None,
            guard_results: None,
        checkpoint_results: None,
    };

    append_result(&path, &r1).unwrap();
    append_result(
        &path,
        &ExperimentResult {
            experiment_id: "R2".to_string(),
            status: Verdict::Discard,
            metric_value: 45.0,
            ..r1.clone()
        },
    )
    .unwrap();

    let results = load_results(&path).unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].experiment_id, "R1");
    assert_eq!(results[1].status, Verdict::Discard);
}

#[test]
fn test_load_results_missing_file_returns_empty() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("nonexistent.jsonl");

    let results = load_results(&path).unwrap();
    assert!(results.is_empty());
}

#[test]
fn test_append_creates_parent_dirs() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("nested/dir/results.jsonl");

    let r = ExperimentResult {
        experiment_id: "R1".to_string(),
        track: "code".to_string(),
        timestamp: "2026-03-16T22:00:00+09:00".to_string(),
        description: "test".to_string(),
        metric_value: 1.0,
        status: Verdict::Keep,
        commit_hash: "def5678".to_string(),
        reasoning_quality: 0.5,
        wasted_attempts: 1,
        belief_changes: 0,
        changes: None,
            guard_results: None,
        checkpoint_results: None,
    };

    append_result(&path, &r).unwrap();
    assert!(path.exists());

    let results = load_results(&path).unwrap();
    assert_eq!(results.len(), 1);
}

#[test]
fn test_result_with_spec_changes() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("spec_results.jsonl");

    let r = ExperimentResult {
        experiment_id: "S1".to_string(),
        track: "spec".to_string(),
        timestamp: "2026-03-16T23:00:00+09:00".to_string(),
        description: "Improve auth spec".to_string(),
        metric_value: 85.0,
        status: Verdict::Keep,
        commit_hash: "aaa1111".to_string(),
        reasoning_quality: 0.9,
        wasted_attempts: 0,
        belief_changes: 1,
        changes: Some(vec![
            SpecChange {
                req_id: "G-SFR-AUTH-001".to_string(),
                before: Some("SHOULD validate".to_string()),
                after: Some("MUST validate".to_string()),
                reason: "Security requirement upgrade".to_string(),
                category: "security".to_string(),
            },
            SpecChange {
                req_id: "G-SFR-AUTH-002".to_string(),
                before: None,
                after: Some("MUST log failed attempts".to_string()),
                reason: "New audit requirement".to_string(),
                category: "audit".to_string(),
            },
        ]),
        guard_results: None,
        checkpoint_results: None,
    };

    append_result(&path, &r).unwrap();

    let results = load_results(&path).unwrap();
    assert_eq!(results.len(), 1);
    let changes = results[0].changes.as_ref().unwrap();
    assert_eq!(changes.len(), 2);
    assert_eq!(changes[0].req_id, "G-SFR-AUTH-001");
    assert!(changes[1].before.is_none());
}

#[test]
fn test_changes_none_omitted_in_json() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("no_changes.jsonl");

    let r = ExperimentResult {
        experiment_id: "R1".to_string(),
        track: "code".to_string(),
        timestamp: "2026-03-16T22:00:00+09:00".to_string(),
        description: "test".to_string(),
        metric_value: 1.0,
        status: Verdict::Keep,
        commit_hash: "xyz".to_string(),
        reasoning_quality: 0.5,
        wasted_attempts: 0,
        belief_changes: 0,
        changes: None,
            guard_results: None,
        checkpoint_results: None,
    };

    append_result(&path, &r).unwrap();

    let content = std::fs::read_to_string(&path).unwrap();
    assert!(
        !content.contains("\"changes\""),
        "changes field should be omitted when None"
    );
}
