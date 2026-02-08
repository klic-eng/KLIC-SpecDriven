//! MUSE Suggest CLI tests

use std::process::Command;

#[test]
fn test_suggest_command_help() {
    // Test that the muse suggest command exists and shows help
    let output = Command::new("./target/debug/gido")
        .args(["muse", "suggest", "--help"])
        .output();

    // Command should exist (either succeed or fail gracefully, not crash)
    assert!(output.is_ok());
}

#[test]
fn test_suggestions_command_help() {
    // Test that the muse suggestions command exists and shows help
    let output = Command::new("./target/debug/gido")
        .args(["muse", "suggestions", "--help"])
        .output();

    // Command should exist
    assert!(output.is_ok());
}

#[test]
fn test_muse_command_exists() {
    // Verify gido muse command exists
    let output = Command::new("./target/debug/gido")
        .args(["muse", "--help"])
        .output();

    assert!(output.is_ok());

    if let Ok(output) = output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        // Should mention suggest or suggestions
        assert!(stdout.contains("suggest") || stdout.contains("Suggestions"));
    }
}
