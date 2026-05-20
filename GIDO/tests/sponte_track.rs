use std::path::PathBuf;

#[test]
fn test_track_base_dir_code() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Code;
    let result = track.base_dir(&root, "test");
    assert_eq!(result, root.join("code-test"));
}

#[test]
fn test_track_base_dir_spec() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Spec;
    let result = track.base_dir(&root, "test");
    assert_eq!(result, root.join("spec-test"));
}

#[test]
fn test_track_memory_path() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Code;
    assert_eq!(
        track.memory_path(&root, "test"),
        root.join("code-test/memory.md")
    );
}

#[test]
fn test_track_session_path() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Spec;
    assert_eq!(
        track.session_path(&root, "test"),
        root.join("spec-test/session.md")
    );
}

#[test]
fn test_track_metric_path() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Code;
    assert_eq!(
        track.metric_path(&root, "test"),
        root.join("code-test/metric.toml")
    );
}

#[test]
fn test_track_goal_path() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Code;
    assert_eq!(
        track.goal_path(&root, "test"),
        root.join("code-test/goal.md")
    );
}

#[test]
fn test_track_experiments_path() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Code;
    assert_eq!(
        track.experiments_path(&root, "test"),
        root.join("code-test/experiments.jsonl")
    );
}

#[test]
fn test_track_strategies_path() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Code;
    assert_eq!(
        track.strategies_path(&root, "test"),
        root.join("code-test/strategies.jsonl")
    );
}

#[test]
fn test_track_strategy_log_path() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Code;
    assert_eq!(
        track.strategy_log_path(&root, "test"),
        root.join("code-test/strategy-log.jsonl")
    );
}

#[test]
fn test_track_meta_path() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Code;
    assert_eq!(
        track.meta_path(&root, "test"),
        root.join("code-test/meta.toml")
    );
}
