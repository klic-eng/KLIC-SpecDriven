use assert_cmd::cargo::cargo_bin_cmd;
use gido::sponte::dispatch::build_corpus_prompt;
use gido::sponte::scaffold::{create_scaffold, PolicyTrackConfig, TrackConfig};
use gido::sponte::Track;
use predicates::prelude::*;
use predicates::str::contains;
use std::path::Path;
use tempfile::tempdir;

#[test]
fn policy_track_uses_policy_directory_prefix() {
    let root = Path::new("/tmp/sponte-root");
    let path = Track::Policy.base_dir(root, "ruleset");
    assert_eq!(path, root.join("policy-ruleset"));
    assert_eq!(Track::Policy.as_str(), "policy");
}

#[test]
fn policy_corpus_prompt_forbids_broad_rewrites() {
    let prompt = build_corpus_prompt(
        "- What: tighten one constitution rule wording",
        "## 도메인\npolicy",
        "policy",
    );

    assert!(prompt.contains("정책 파일만 수정"));
    assert!(prompt.contains("전면 재작성 금지"));
    assert!(prompt.contains("한 번에 하나의 정책 패치만"));
}

#[test]
fn sponte_help_mentions_policy_setup_but_not_policy_run() {
    cargo_bin_cmd!("gido")
        .args(["sponte", "--help"])
        .assert()
        .success()
        .stdout(contains("gido sponte setup --track policy"))
        .stdout(predicate::str::contains("gido sponte run --track policy").not());
}

#[test]
fn policy_track_run_fails_fast_with_actionable_error() {
    let temp = tempdir().unwrap();
    let config = TrackConfig::Policy(PolicyTrackConfig {
        target_files: vec![".gido/config/constitution.toml".to_string()],
        metric_command: "cargo test --test sponte_policy_track_run".to_string(),
        extract_pattern: "(\\d+\\.?\\d*)".to_string(),
        direction: "higher_is_better".to_string(),
        keep_threshold: 0.0,
        strategy_interval: 10,
        frozen_files: vec![],
        constraints: vec!["minimal diff only".to_string()],
        guards: vec![],
    });

    create_scaffold(temp.path(), "ruleset", config).unwrap();
    std::fs::create_dir_all(temp.path().join(".gido/sponte")).unwrap();
    std::fs::rename(
        temp.path().join("policy-ruleset"),
        temp.path().join(".gido/sponte/policy-ruleset"),
    )
    .unwrap();

    cargo_bin_cmd!("gido")
        .current_dir(temp.path())
        .args([
            "sponte",
            "run",
            "--track",
            "policy",
            "--project",
            "ruleset",
            "--rounds",
            "1",
        ])
        .assert()
        .failure()
        .stderr(contains("policy track run은 아직 지원되지 않습니다"))
        .stderr(contains(
            "gido sponte setup --track policy --project <name>",
        ));
}
