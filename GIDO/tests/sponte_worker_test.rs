use gido::sponte::queue::WorkerTask;
use gido::sponte::worker::execute_task;
use std::path::PathBuf;

#[test]
fn test_execute_task_with_invalid_worktree_returns_crash() {
    let task = WorkerTask {
        worker_id: 1,
        round: 1,
        hypothesis: "test".into(),
        worktree_path: PathBuf::from("/nonexistent"),
        metric_config_path: PathBuf::from("/nonexistent/metric.toml"),
        goal_md: "".into(),
        pre_commit_hash: "abc".into(),
        best_value: None,
        previous_value: None,
    };
    let result = execute_task(&task).unwrap();
    assert_eq!(result.verdict, "CRASH");
    assert!(result.error.is_some());
}
