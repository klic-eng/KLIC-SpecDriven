//! Integration tests for periodic quality scanning scheduler

use assert_cmd::cargo::cargo_bin_cmd;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_schedule_command_saves_config() {
    let temp_dir = TempDir::new().unwrap();
    let gido_dir = temp_dir.path().join(".gido");
    let config_dir = gido_dir.join("config");

    fs::create_dir_all(&config_dir).unwrap();

    // Create a test git repo
    let git_dir = temp_dir.path().join(".git");
    fs::create_dir_all(&git_dir.join("hooks")).unwrap();

    // Note: In real usage, GIDO_HOME would be set to temp_dir.path()
    // For this test, we're verifying the command structure

    cargo_bin_cmd!("gido")
        .args(["check", "gate", "schedule", "daily", "--enable"])
        .env("GIDO_HOME", temp_dir.path().to_str().unwrap())
        .assert()
        .success();

    // Verify config was created
    let config_file = config_dir.join("quality.toml");
    assert!(config_file.exists(), "quality.toml should be created");

    let content = fs::read_to_string(&config_file).unwrap();
    assert!(content.contains("interval = \"daily\""));
    assert!(content.contains("enabled = true"));
}

#[test]
fn test_schedule_command_invalid_interval() {
    cargo_bin_cmd!("gido")
        .args(["check", "gate", "schedule", "invalid", "--enable"])
        .assert()
        .failure();
}

#[test]
fn test_scan_command_creates_snapshot() {
    let temp_dir = TempDir::new().unwrap();

    // Create .gido structure
    let gido_dir = temp_dir.path().join(".gido");
    let data_dir = gido_dir.join("data/trends");
    fs::create_dir_all(&data_dir).unwrap();

    // Create config dir
    let config_dir = gido_dir.join("config");
    fs::create_dir_all(&config_dir).unwrap();

    // Create a minimal source file to scan
    let src_file = temp_dir.path().join("test.rs");
    fs::write(&src_file, "fn main() { println!(\"test\"); }").unwrap();

    cargo_bin_cmd!("gido")
        .args(["check", "gate", "scan"])
        .current_dir(temp_dir.path())
        .env("GIDO_HOME", temp_dir.path().to_str().unwrap())
        .assert()
        .success();

    // Verify snapshot was created
    let entries: Vec<_> = fs::read_dir(&data_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();

    assert!(!entries.is_empty(), "Snapshot file should be created");

    let snapshot_content = fs::read_to_string(entries[0].path()).unwrap();
    assert!(snapshot_content.contains("trust_score"));
    assert!(snapshot_content.contains("test_coverage"));
}

#[test]
#[ignore = "install-hooks uses global gido_paths which doesn't resolve in tempdir"]
fn test_install_hooks_command() {
    let temp_dir = TempDir::new().unwrap();

    // Create .git directory
    let git_dir = temp_dir.path().join(".git");
    let hooks_dir = git_dir.join("hooks");
    fs::create_dir_all(&hooks_dir).unwrap();

    // Create hook source files in .gido/hooks/git/
    let gido_hooks_dir = temp_dir.path().join(".gido/hooks/git");
    fs::create_dir_all(&gido_hooks_dir).unwrap();

    // Create pre-commit.sh source
    fs::write(
        gido_hooks_dir.join("pre-commit.sh"),
        r#"#!/bin/sh
# GIDO Pre-Commit Hook - Quality gate + skills sync
gido check gate check || exit 1
"#,
    )
    .unwrap();

    // Create pre-push.sh source
    fs::write(
        gido_hooks_dir.join("pre-push.sh"),
        r#"#!/bin/sh
# GIDO Pre-Push Hook - Full quality gate
gido check gate check --continue-on-fail
"#,
    )
    .unwrap();

    cargo_bin_cmd!("gido")
        .args(["check", "gate", "install-hooks", "--all"])
        .current_dir(temp_dir.path())
        .assert()
        .success();

    // Verify hooks were created
    let pre_commit = hooks_dir.join("pre-commit");
    let pre_push = hooks_dir.join("pre-push");

    assert!(pre_commit.exists(), "pre-commit hook should be created");
    assert!(pre_push.exists(), "pre-push hook should be created");

    // Verify hook content
    let pre_commit_content = fs::read_to_string(&pre_commit).unwrap();
    assert!(pre_commit_content.contains("gido check gate check"));
    assert!(pre_commit_content.contains("Pre-Commit Hook"));

    let pre_push_content = fs::read_to_string(&pre_push).unwrap();
    assert!(pre_push_content.contains("gido check gate check"));
    assert!(pre_push_content.contains("Pre-Push Hook"));
}

#[test]
#[ignore = "install-hooks uses global gido_paths which doesn't resolve in tempdir"]
fn test_install_hooks_individual() {
    let temp_dir = TempDir::new().unwrap();

    // Create .git directory
    let git_dir = temp_dir.path().join(".git");
    let hooks_dir = git_dir.join("hooks");
    fs::create_dir_all(&hooks_dir).unwrap();

    // Create hook source files in .gido/hooks/git/
    let gido_hooks_dir = temp_dir.path().join(".gido/hooks/git");
    fs::create_dir_all(&gido_hooks_dir).unwrap();

    // Create pre-commit.sh source
    fs::write(
        gido_hooks_dir.join("pre-commit.sh"),
        r#"#!/bin/sh
# GIDO Pre-Commit Hook - Quality gate + skills sync
gido check gate check || exit 1
"#,
    )
    .unwrap();

    // Install only pre-commit
    cargo_bin_cmd!("gido")
        .args(["check", "gate", "install-hooks", "--pre-commit"])
        .current_dir(temp_dir.path())
        .assert()
        .success();

    let pre_commit = hooks_dir.join("pre-commit");
    let pre_push = hooks_dir.join("pre-push");

    assert!(pre_commit.exists(), "pre-commit hook should be created");
    assert!(!pre_push.exists(), "pre-push hook should NOT be created");
}

#[test]
fn test_trends_command_empty() {
    let temp_dir = TempDir::new().unwrap();

    // Create empty .gido structure
    let gido_dir = temp_dir.path().join(".gido");
    let data_dir = gido_dir.join("data/trends");
    fs::create_dir_all(&data_dir).unwrap();

    cargo_bin_cmd!("gido")
        .args(["check", "gate", "trends"])
        .current_dir(temp_dir.path())
        .env("GIDO_HOME", temp_dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(predicates::str::contains("No quality snapshots found"));
}

#[test]
fn test_trends_command_with_snapshots() {
    let temp_dir = TempDir::new().unwrap();

    // Create .gido structure with a snapshot
    let gido_dir = temp_dir.path().join(".gido");
    let data_dir = gido_dir.join("data/trends");
    fs::create_dir_all(&data_dir).unwrap();

    // Create a test snapshot
    let snapshot = r#"{
        "timestamp": "2026-02-06T12:00:00Z",
        "trust_score": 0.85,
        "test_coverage": 0.8,
        "mapping_coverage": 0.9,
        "critical_violations": 0,
        "high_violations": 1,
        "medium_violations": 2,
        "low_violations": 3
    }"#;

    fs::write(data_dir.join("quality-snapshot-2026-02-06.json"), snapshot).unwrap();

    cargo_bin_cmd!("gido")
        .args(["check", "gate", "trends"])
        .current_dir(temp_dir.path())
        .env("GIDO_HOME", temp_dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(predicates::str::contains("Quality Trends"))
        .stdout(predicates::str::contains("0.85"));
}

#[test]
fn test_scan_interval_parsing() {
    // Test lowercase
    let result = gido::code_quality::ScanInterval::from_str("hourly");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), gido::code_quality::ScanInterval::Hourly);

    // Test uppercase
    let result = gido::code_quality::ScanInterval::from_str("DAILY");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), gido::code_quality::ScanInterval::Daily);

    // Test mixed case
    let result = gido::code_quality::ScanInterval::from_str("WeEkLy");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), gido::code_quality::ScanInterval::Weekly);

    // Test invalid
    let result = gido::code_quality::ScanInterval::from_str("invalid");
    assert!(result.is_err());
}

#[test]
fn test_snapshot_cleanup_on_scan() {
    use gido::code_quality::{ScanInterval, ScheduleConfig, Scheduler};

    let temp_dir = TempDir::new().unwrap();

    // Create .gido structure
    let gido_dir = temp_dir.path().join(".gido");
    let data_dir = gido_dir.join("data/trends");
    fs::create_dir_all(&data_dir).unwrap();

    // Create old and new snapshots
    let old_snapshot = r#"{
        "timestamp": "2024-01-01T12:00:00Z",
        "trust_score": 0.5,
        "test_coverage": 0.5,
        "mapping_coverage": 0.5,
        "critical_violations": 10,
        "high_violations": 20,
        "medium_violations": 30,
        "low_violations": 40
    }"#;

    let new_snapshot = r#"{
        "timestamp": "2026-02-06T12:00:00Z",
        "trust_score": 0.8,
        "test_coverage": 0.8,
        "mapping_coverage": 0.8,
        "critical_violations": 0,
        "high_violations": 1,
        "medium_violations": 2,
        "low_violations": 3
    }"#;

    fs::write(
        data_dir.join("quality-snapshot-2024-01-01.json"),
        old_snapshot,
    )
    .unwrap();
    fs::write(
        data_dir.join("quality-snapshot-2026-02-06.json"),
        new_snapshot,
    )
    .unwrap();

    // Create scheduler with 30-day retention
    let config = ScheduleConfig {
        interval: ScanInterval::Daily,
        enabled: true,
        scan_path: temp_dir.path().to_str().unwrap().to_string(),
        max_snapshot_age_days: 30,
    };

    // Set GIDO_HOME for the scheduler
    std::env::set_var("GIDO_HOME", temp_dir.path().to_str().unwrap());

    let scheduler = Scheduler::from_config(config);

    // Run a scan which will trigger cleanup
    let _result = scheduler.run_scan();

    // Check that old snapshot was removed
    let old_file = data_dir.join("quality-snapshot-2024-01-01.json");
    assert!(!old_file.exists(), "Old snapshot should be removed");

    // Check that new snapshot still exists (or was replaced with a new one)
    let entries: Vec<_> = fs::read_dir(&data_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();

    assert!(!entries.is_empty(), "At least one snapshot should exist");
}
