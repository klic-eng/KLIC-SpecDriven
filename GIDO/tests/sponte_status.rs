use gido::sponte::results::{load_results, ExperimentResult};
use gido::sponte::veritas::Verdict;
use tempfile::TempDir;

fn make_result(id: &str, verdict: Verdict) -> ExperimentResult {
    ExperimentResult {
        experiment_id: id.to_string(),
        track: "code".to_string(),
        timestamp: "2026-03-16T00:00:00+09:00".to_string(),
        description: format!("experiment {id}"),
        metric_value: 50.0,
        status: verdict,
        commit_hash: "abc1234".to_string(),
        reasoning_quality: 0.8,
        wasted_attempts: 0,
        belief_changes: 1,
        changes: None,
        guard_results: None,
        checkpoint_results: None,
    }
}

#[test]
fn test_count_verdicts() {
    let tmp = TempDir::new().unwrap();
    let results_path = tmp.path().join("results.jsonl");

    // Create 4 results: 2 Keep, 1 Discard, 1 Crash
    let results = vec![
        make_result("R1", Verdict::Keep),
        make_result("R2", Verdict::Keep),
        make_result("R3", Verdict::Discard),
        make_result("R4", Verdict::Crash),
    ];

    // Write JSONL
    let mut content = String::new();
    for r in &results {
        content.push_str(&serde_json::to_string(r).unwrap());
        content.push('\n');
    }
    std::fs::write(&results_path, &content).unwrap();

    // Load and filter
    let loaded = load_results(&results_path).unwrap();
    assert_eq!(loaded.len(), 4);

    let keep_count = loaded.iter().filter(|r| r.status == Verdict::Keep).count();
    let discard_count = loaded
        .iter()
        .filter(|r| r.status == Verdict::Discard)
        .count();
    let crash_count = loaded
        .iter()
        .filter(|r| r.status == Verdict::Crash)
        .count();

    assert_eq!(keep_count, 2);
    assert_eq!(discard_count, 1);
    assert_eq!(crash_count, 1);
}
