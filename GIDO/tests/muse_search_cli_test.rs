//! MUSE Search CLI tests

use assert_cmd::cargo::cargo_bin_cmd;

#[test]
fn test_search_command() {
    cargo_bin_cmd!("gido")
        .args(["muse", "search", "test query"])
        .assert()
        .success();
}

#[test]
fn test_vsearch_command() {
    cargo_bin_cmd!("gido")
        .args(["muse", "vsearch", "semantic query"])
        .assert()
        .success();
}

#[test]
fn test_query_command() {
    cargo_bin_cmd!("gido")
        .args(["muse", "query", "hybrid query"])
        .assert()
        .success();
}
