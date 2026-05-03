//! Integration tests for periodic quality scanning scheduler

use assert_cmd::cargo::cargo_bin_cmd;
use gido::code_quality::scheduler::{install_git_hooks_with_dirs, GitHook};
use std::fs;
use tempfile::TempDir;

#[test]
#[ignore = "schedule command requires .gido/ discovery from CWD"]
fn test_schedule_command_saves_config() {
    let temp_dir = TempDir::new().unwrap();
    let gido_dir = temp_dir.path().join(".gido");
    let data_dir = gido_dir.join("data");
    let config_dir = gido_dir.join("config");
    fs::create_dir_all(&data_dir).unwrap();
    fs::create_dir_all(&config_dir).unwrap();

    cargo_bin_cmd!("gido")
        .args(["check", "gate", "schedule", "--interval", "5"])
        .current_dir(temp_dir.path())
        .assert()
        .success();

    let schedule_file = config_dir.join("quality_schedule.json");
    assert!(schedule_file.exists());
}

#[test]
fn test_scan_command_saves_snapshot() {
    let temp_dir = TempDir::new().unwrap();
    let gido_dir = temp_dir.path().join(".gido");
    let data_dir = gido_dir.join("data/trends");
    fs::create_dir_all(&data_dir).unwrap();

    cargo_bin_cmd!("gido")
        .args(["check", "gate", "scan"])
        .current_dir(temp_dir.path())
        .assert()
        .success();

    let trends_dir = data_dir;
    let files: Vec<_> = fs::read_dir(trends_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    assert!(!files.is_empty(), "scan should create at least one file");
}

#[test]
fn test_install_hooks_all() {
    let temp_dir = TempDir::new().unwrap();

    let git_dir = temp_dir.path().join(".git");
    let hooks_dir = git_dir.join("hooks");
    fs::create_dir_all(&hooks_dir).unwrap();

    let gido_hooks_dir = temp_dir.path().join(".gido/hooks/git");
    fs::create_dir_all(&gido_hooks_dir).unwrap();

    fs::write(
        gido_hooks_dir.join("pre-commit.sh"),
        "#!/bin/sh\ngido check gate check || exit 1\n",
    )
    .unwrap();
    fs::write(
        gido_hooks_dir.join("pre-push.sh"),
        "#!/bin/sh\ngido check gate check --continue-on-fail\n",
    )
    .unwrap();

    install_git_hooks_with_dirs(
        &[GitHook::PreCommit, GitHook::PrePush],
        &git_dir,
        &gido_hooks_dir,
    )
    .unwrap();

    let pre_commit = hooks_dir.join("pre-commit");
    let pre_push = hooks_dir.join("pre-push");
    assert!(pre_commit.exists(), "pre-commit hook should be created");
    assert!(pre_push.exists(), "pre-push hook should be created");
}

#[test]
fn test_install_hooks_individual() {
    let temp_dir = TempDir::new().unwrap();

    let git_dir = temp_dir.path().join(".git");
    let hooks_dir = git_dir.join("hooks");
    fs::create_dir_all(&hooks_dir).unwrap();

    let gido_hooks_dir = temp_dir.path().join(".gido/hooks/git");
    fs::create_dir_all(&gido_hooks_dir).unwrap();

    fs::write(
        gido_hooks_dir.join("pre-commit.sh"),
        "#!/bin/sh\ngido check gate check || exit 1\n",
    )
    .unwrap();

    install_git_hooks_with_dirs(&[GitHook::PreCommit], &git_dir, &gido_hooks_dir).unwrap();

    let pre_commit = hooks_dir.join("pre-commit");
    let pre_push = hooks_dir.join("pre-push");
    assert!(pre_commit.exists(), "pre-commit hook should be created");
    assert!(!pre_push.exists(), "pre-push hook should NOT be created");
}

#[test]
fn test_trends_command_empty() {
    let temp_dir = TempDir::new().unwrap();

    let gido_dir = temp_dir.path().join(".gido");
    let data_dir = gido_dir.join("data/trends");
    fs::create_dir_all(&data_dir).unwrap();

    cargo_bin_cmd!("gido")
        .args(["check", "gate", "trends"])
        .current_dir(temp_dir.path())
        .assert()
        .success();
}
