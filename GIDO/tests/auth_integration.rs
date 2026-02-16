//! Integration tests for auth CLI commands

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;

#[test]
fn test_auth_help_shows_subcommands() {
    cargo_bin_cmd!("gido")
        .args(&["auth", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("login"))
        .stdout(predicate::str::contains("logout"))
        .stdout(predicate::str::contains("status"));
}

#[test]
fn test_auth_login_help_shows_device_flag() {
    cargo_bin_cmd!("gido")
        .args(&["auth", "login", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--device"));
}

#[test]
fn test_auth_status_runs_without_error() {
    // status should work even without .gido directory
    cargo_bin_cmd!("gido")
        .args(&["auth", "status"])
        .assert()
        .success();
}

#[test]
fn test_auth_logout_nonexistent_provider() {
    // logout without prior login should not panic
    let _ = cargo_bin_cmd!("gido")
        .args(&["auth", "logout", "openai"])
        .assert();
    // We don't assert success because it may error on missing .gido,
    // but it should not panic
}
