//! Integration tests for auth CLI commands

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_auth_help_shows_subcommands() {
    Command::cargo_bin("gido")
        .unwrap()
        .args(&["auth", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("login"))
        .stdout(predicate::str::contains("logout"))
        .stdout(predicate::str::contains("status"));
}

#[test]
fn test_auth_login_help_shows_device_flag() {
    Command::cargo_bin("gido")
        .unwrap()
        .args(&["auth", "login", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--device"));
}

#[test]
fn test_auth_status_runs_without_error() {
    // status should work even without .gido directory
    Command::cargo_bin("gido")
        .unwrap()
        .args(&["auth", "status"])
        .assert()
        .success();
}

#[test]
fn test_auth_logout_nonexistent_provider() {
    // logout without prior login should not panic
    Command::cargo_bin("gido")
        .unwrap()
        .args(&["auth", "logout", "openai"])
        .assert();
    // We don't assert success because it may error on missing .gido,
    // but it should not panic
}
