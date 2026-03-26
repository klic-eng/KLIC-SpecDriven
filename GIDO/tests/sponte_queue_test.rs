use gido::sponte::queue::{Queue, WorkerResult, WorkerTask};
use std::path::PathBuf;
use tempfile::TempDir;

#[test]
fn test_submit_and_poll_task() {
    let tmp = TempDir::new().unwrap();
    let q = Queue::new(tmp.path()).unwrap();
    let task = WorkerTask {
        worker_id: 1,
        round: 1,
        hypothesis: "test hypothesis".into(),
        worktree_path: PathBuf::from("/tmp/w1"),
        metric_config_path: PathBuf::from("metric.toml"),
        goal_md: "goal content".into(),
        pre_commit_hash: "abc123".into(),
        best_value: None,
        previous_value: None,
    };
    q.submit_task(&task).unwrap();
    let polled = q.poll_task(1).unwrap().unwrap();
    assert_eq!(polled.hypothesis, "test hypothesis");
    assert_eq!(polled.worker_id, 1);
}

#[test]
fn test_poll_nonexistent_returns_none() {
    let tmp = TempDir::new().unwrap();
    let q = Queue::new(tmp.path()).unwrap();
    assert!(q.poll_task(99).unwrap().is_none());
}

#[test]
fn test_submit_result_and_collect() {
    let tmp = TempDir::new().unwrap();
    let q = Queue::new(tmp.path()).unwrap();
    let result = WorkerResult {
        worker_id: 1,
        round: 1,
        verdict: "KEEP".into(),
        metric_value: 42.5,
        hypothesis: "test".into(),
        belief_update_text: "confirmed".into(),
        commit_hash: "def456".into(),
        error: None,
    };
    q.submit_result(&result).unwrap();
    let results = q.collect_results(&[1], 1).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].metric_value, 42.5);
}

#[test]
fn test_collect_timeout_missing_worker() {
    let tmp = TempDir::new().unwrap();
    let q = Queue::new(tmp.path()).unwrap();
    let result = WorkerResult {
        worker_id: 1,
        round: 1,
        verdict: "KEEP".into(),
        metric_value: 1.0,
        hypothesis: "h".into(),
        belief_update_text: "b".into(),
        commit_hash: "c".into(),
        error: None,
    };
    q.submit_result(&result).unwrap();
    let results = q.collect_results(&[1, 2], 1).unwrap();
    assert_eq!(results.len(), 1);
}

#[test]
fn test_cleanup_removes_files() {
    let tmp = TempDir::new().unwrap();
    let q = Queue::new(tmp.path()).unwrap();
    let task = WorkerTask {
        worker_id: 1,
        round: 1,
        hypothesis: "h".into(),
        worktree_path: PathBuf::from("/tmp"),
        metric_config_path: PathBuf::from("m"),
        goal_md: "g".into(),
        pre_commit_hash: "a".into(),
        best_value: None,
        previous_value: None,
    };
    q.submit_task(&task).unwrap();
    q.cleanup().unwrap();
    assert!(q.poll_task(1).unwrap().is_none());
}
