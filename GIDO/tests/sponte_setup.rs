use std::fs;
use tempfile::TempDir;

#[test]
fn test_scaffold_creates_code_track_structure() {
    let tmp = TempDir::new().unwrap();
    let sponte_root = tmp.path().join(".gido/sponte");

    gido::sponte::scaffold::create_scaffold(
        &sponte_root,
        gido::sponte::scaffold::TrackConfig::Code(gido::sponte::scaffold::CodeTrackConfig {
            target_files: vec!["src/main.rs".to_string()],
            metric_command: "cargo test".to_string(),
            extract_pattern: r"test result: ok\. (\d+) passed".to_string(),
            direction: "higher_is_better".to_string(),
            keep_threshold: 0.0,
            experiment_seconds: 60,
            strategy_interval: 30,
            frozen_files: vec![],
            constraints: vec![],
            guards: vec![],
        }),
    )
    .unwrap();

    // Verify directory structure
    assert!(sponte_root.join("code/eval").is_dir());
    assert!(sponte_root.join("code/strategy").is_dir());
    assert!(sponte_root.join("code/meta_eval").is_dir());
    assert!(sponte_root.join("code/results").is_dir());
    assert!(sponte_root.join("code/backups").is_dir());

    // Verify files
    assert!(sponte_root.join("code/eval/metric_definition.toml").is_file());
    assert!(sponte_root.join("code/strategy/program.md").is_file());
    assert!(sponte_root.join("code/mem.md").is_file());
    assert!(sponte_root.join("code/session.md").is_file());
    assert!(sponte_root.join("code/meta_eval/meta_eval.toml").is_file());

    // Verify metric_definition.toml content
    let toml_content = fs::read_to_string(
        sponte_root.join("code/eval/metric_definition.toml"),
    )
    .unwrap();
    assert!(toml_content.contains("higher_is_better"));
    assert!(toml_content.contains("cargo test"));

    // Verify program.md contains target file
    let program = fs::read_to_string(
        sponte_root.join("code/strategy/program.md"),
    )
    .unwrap();
    assert!(program.contains("src/main.rs"));

    // Verify mem.md has correct structure
    let mem = fs::read_to_string(sponte_root.join("code/mem.md")).unwrap();
    assert!(mem.contains("## Confirmed Facts"));
    assert!(mem.contains("## Bad Patterns"));
}

#[test]
fn test_scaffold_creates_spec_track_structure() {
    let tmp = TempDir::new().unwrap();
    let sponte_root = tmp.path().join(".gido/sponte");

    gido::sponte::scaffold::create_scaffold(
        &sponte_root,
        gido::sponte::scaffold::TrackConfig::Spec(gido::sponte::scaffold::SpecTrackConfig {
            target_specs: vec![".gido/specs/auth/requirements.md".to_string()],
            weights_trust_plus: 0.40,
            weights_ears: 0.30,
            weights_completeness: 0.20,
            weights_constitution: 0.10,
            keep_threshold: 0.0,
            strategy_interval: 30,
            frozen_areas: vec![],
            constraints: vec![],
        }),
    )
    .unwrap();

    assert!(sponte_root.join("spec/eval/metric_definition.toml").is_file());
    assert!(sponte_root.join("spec/strategy/program.md").is_file());
    assert!(sponte_root.join("spec/mem.md").is_file());

    let toml_content = fs::read_to_string(
        sponte_root.join("spec/eval/metric_definition.toml"),
    )
    .unwrap();
    assert!(toml_content.contains("spec_quality"));
    assert!(toml_content.contains("trust_plus"));
}
