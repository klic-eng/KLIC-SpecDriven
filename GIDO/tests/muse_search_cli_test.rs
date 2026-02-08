//! MUSE Search CLI tests

use assert_cmd::Command;

#[test]
fn test_search_command() {
    Command::cargo_bin("gido")
        .unwrap()
        .args(["muse", "search", "test query"])
        .assert()
        .success();
}

#[test]
fn test_vsearch_command() {
    Command::cargo_bin("gido")
        .unwrap()
        .args(["muse", "vsearch", "semantic query"])
        .assert()
        .success();
}

#[test]
fn test_query_command() {
    Command::cargo_bin("gido")
        .unwrap()
        .args(["muse", "query", "hybrid query"])
        .assert()
        .success();
}
