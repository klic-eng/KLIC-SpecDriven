use std::path::PathBuf;

#[test]
fn test_track_base_dir_code() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Code;
    let result = track.base_dir(&root);
    assert_eq!(result, root.join("code"));
}

#[test]
fn test_track_base_dir_spec() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Spec;
    let result = track.base_dir(&root);
    assert_eq!(result, root.join("spec"));
}

#[test]
fn test_track_results_dir() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Code;
    assert_eq!(track.results_dir(&root), root.join("code/results"));
}

#[test]
fn test_track_mem_path() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Code;
    assert_eq!(track.mem_path(&root), root.join("code/mem.md"));
}

#[test]
fn test_track_session_path() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Spec;
    assert_eq!(track.session_path(&root), root.join("spec/session.md"));
}

#[test]
fn test_track_metric_definition_path() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Code;
    assert_eq!(
        track.metric_definition_path(&root),
        root.join("code/eval/metric_definition.toml")
    );
}

#[test]
fn test_track_program_path() {
    let root = PathBuf::from("/tmp/test-project/.gido/sponte");
    let track = gido::sponte::Track::Code;
    assert_eq!(
        track.program_path(&root),
        root.join("code/strategy/program.md")
    );
}
