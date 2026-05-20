use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;
use std::fs;
use std::process::Command;
use tempfile::TempDir;

#[test]
fn lex_check_command_is_registered_in_cli() {
    let mut cmd = cargo_bin_cmd!("gido");
    cmd.arg("lex").arg("--help");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("check"))
        .stdout(predicate::str::contains("Lex enforcement commands"));
}

#[test]
fn lex_check_help_surfaces_staged_and_spec_arguments() {
    let mut cmd = cargo_bin_cmd!("gido");
    cmd.arg("lex").arg("check").arg("--help");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("--staged"))
        .stdout(predicate::str::contains("[SPEC]"));
}

fn init_git_repo(path: &std::path::Path) {
    let status = Command::new("git")
        .arg("init")
        .current_dir(path)
        .status()
        .expect("git init");
    assert!(status.success());

    let status = Command::new("git")
        .args(["config", "user.email", "lex@example.com"])
        .current_dir(path)
        .status()
        .expect("git config email");
    assert!(status.success());

    let status = Command::new("git")
        .args(["config", "user.name", "Lex Test"])
        .current_dir(path)
        .status()
        .expect("git config name");
    assert!(status.success());
}

fn write_contract(repo: &TempDir, spec_id: &str, source_file: &str, kind: &str) {
    let contract = format!(
        r#"[meta]
spec_id = "{spec_id}"
version = "1.0.0"

[[artifacts]]
path = "{source_file}"
kind = "{kind}"

[constraints]
forbidden_paths = []

[whitelist]
extensions = ["rs"]
paths = ["src"]

[verification]
passed = true
summary = "seed"
"#
    );

    let contracts_dir = repo.path().join(".gido/contracts");
    fs::create_dir_all(&contracts_dir).expect("create contracts dir");
    fs::write(contracts_dir.join(format!("{spec_id}.toml")), contract).expect("write contract");
}

#[test]
fn lex_check_fails_on_real_contract_mismatch() {
    let repo = TempDir::new().expect("temp dir");
    fs::create_dir_all(repo.path().join(".gido")).expect("create .gido");
    fs::create_dir_all(repo.path().join("src")).expect("create src");
    write_contract(&repo, "auth", "src/lib.rs", "rust:public_fn=login");
    fs::write(repo.path().join("src/lib.rs"), "pub fn logout() {}\n").expect("write source");

    let mut cmd = cargo_bin_cmd!("gido");
    cmd.current_dir(repo.path())
        .arg("lex")
        .arg("check")
        .arg("auth");

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("lex check failed"))
        .stderr(predicate::str::contains("missing public functions: login"))
        .stderr(predicate::str::contains(
            "unexpected public functions: logout",
        ));
}

#[test]
fn lex_check_uses_staged_content_when_requested() {
    let repo = TempDir::new().expect("temp dir");
    fs::create_dir_all(repo.path().join(".gido")).expect("create .gido");
    fs::create_dir_all(repo.path().join("src")).expect("create src");
    write_contract(&repo, "auth", "src/lib.rs", "rust:public_fn=login");
    init_git_repo(repo.path());

    let file_path = repo.path().join("src/lib.rs");
    fs::write(&file_path, "pub fn login() {}\n").expect("write staged source");
    let status = Command::new("git")
        .args(["add", "src/lib.rs"])
        .current_dir(repo.path())
        .status()
        .expect("git add");
    assert!(status.success());

    fs::write(&file_path, "pub fn logout() {}\n").expect("write working tree source");

    let mut cmd = cargo_bin_cmd!("gido");
    cmd.current_dir(repo.path())
        .arg("lex")
        .arg("check")
        .arg("auth")
        .arg("--staged");

    cmd.assert().success().stdout(predicate::str::contains(
        "lex check passed: checked 1 file(s)",
    ));
}
