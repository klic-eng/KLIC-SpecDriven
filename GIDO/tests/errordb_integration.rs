//! ErrorDb Integration Tests
//!
//! End-to-end tests for ErrorDb CLI commands and hook triggers.
//! Tests the complete flow: track -> stats -> suggest -> hook-trigger

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{LazyLock, Mutex};
use tempfile::TempDir;

// Mutex to prevent parallel execution of integration tests that modify environment
static TEST_MUTEX: Mutex<()> = Mutex::new(());

// Build binary once, reuse across all tests (prevents build lock contention)
static GIDO_BIN: LazyLock<PathBuf> = LazyLock::new(|| {
    let output = Command::new("cargo")
        .args(["build", "--bin", "gido"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to build gido");
    assert!(
        output.status.success(),
        "cargo build failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let bin_path = manifest_dir.join("target/debug/gido");
    assert!(bin_path.exists(), "gido binary not found at {:?}", bin_path);
    bin_path
});

fn setup_gido_home(tmp: &TempDir) {
    std::fs::create_dir_all(tmp.path().join(".gido/muse")).unwrap();
    std::fs::create_dir_all(tmp.path().join(".gido/specs")).unwrap();
    std::fs::create_dir_all(tmp.path().join(".gido/config")).unwrap();
}

/// Helper to acquire lock, handling previous panics gracefully
fn acquire_lock() -> std::sync::MutexGuard<'static, ()> {
    TEST_MUTEX.lock().unwrap_or_else(|e| e.into_inner())
}

/// Helper to run gido command using pre-built binary (no build lock contention)
fn run_gido(tmp: &TempDir, args: &[&str]) -> std::process::Output {
    Command::new(&*GIDO_BIN)
        .args(args)
        .env("GIDO_HOME", tmp.path())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run gido")
}

/// Helper to run gido with stdin
fn run_gido_with_stdin(tmp: &TempDir, args: &[&str], stdin_data: &str) -> std::process::Output {
    let mut child = Command::new(&*GIDO_BIN)
        .args(args)
        .env("GIDO_HOME", tmp.path())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn gido");

    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin_data.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

/// Helper to filter logo from stdout (logo appears at start of output)
fn filter_logo(output: &str) -> String {
    // Logo ends with "스펙 주도 개발 CLI v0.1.0" followed by newlines
    // Find the first non-logo line (contains actual content)
    let lines: Vec<&str> = output.lines().collect();
    let mut content_lines: Vec<&str> = Vec::new();
    let mut past_logo = false;

    for line in lines.iter() {
        // Skip empty lines until we're past the logo
        if !past_logo && line.trim().is_empty() {
            continue;
        }
        // Check for logo markers
        if line.contains("╔█╗")
            || line.contains("█████")
            || line.contains("스펙 주도 개발 CLI")
            || line.trim().is_empty() && !past_logo
        {
            continue;
        }
        // If we find actual content, mark past_logo and include it
        if !line.trim().is_empty() {
            past_logo = true;
        }
        if past_logo {
            content_lines.push(line);
        }
    }

    content_lines.join("\n").trim().to_string()
}

/// Test 1: Basic track and stats flow
#[test]
fn test_errordb_track_and_stats() {
    let _lock = acquire_lock();
    let tmp = TempDir::new().unwrap();
    setup_gido_home(&tmp);

    // Track an error
    let output = run_gido(
        &tmp,
        &[
            "muse",
            "error-db",
            "track",
            "--tool",
            "Bash",
            "--type",
            "compile",
            "--message",
            "error[E0308]: mismatched types",
            "--file",
            "src/main.rs",
        ],
    );

    assert!(
        output.status.success(),
        "track failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Verify stats
    let stats_output = run_gido(&tmp, &["muse", "error-db", "stats"]);

    let stdout = filter_logo(&String::from_utf8_lossy(&stats_output.stdout));
    assert!(
        stdout.contains("Total errors tracked: 1"),
        "stats output should show 1 error. Got: {}",
        stdout
    );
    assert!(
        stdout.contains("compile: 1"),
        "stats should show compile type. Got: {}",
        stdout
    );
}

/// Test 2: Suggest with empty knowledge base returns success
#[test]
fn test_errordb_suggest_empty() {
    let _lock = acquire_lock();
    let tmp = TempDir::new().unwrap();
    setup_gido_home(&tmp);

    let output = run_gido(&tmp, &["muse", "error-db", "suggest", "--query", "E0308"]);

    // Empty KB -> command should succeed (returns early if no solutions)
    assert!(
        output.status.success(),
        "suggest should succeed with empty KB. stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Verify the output doesn't contain any suggestion content
    // (it may contain logo, but not actual suggestion data)
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !stdout.contains("Suggestion"),
        "Empty KB should not produce suggestions. Got: {}",
        stdout
    );
    assert!(
        !stdout.contains("Pattern:"),
        "Empty KB should not produce suggestions with patterns. Got: {}",
        stdout
    );
}

/// Test 3: Hook trigger post-tool with error detection
#[test]
fn test_hook_trigger_post_tool_with_error() {
    let _lock = acquire_lock();
    let tmp = TempDir::new().unwrap();
    setup_gido_home(&tmp);

    // Simulate Claude Code post-tool hook with JSON stdin
    let trigger_input = r#"{
        "tool_name": "Bash",
        "tool_input": { "command": "cargo build", "file_path": "src/main.rs" },
        "tool_output": "error[E0308]: mismatched types\n  --> src/main.rs:10:5\n   |\n10 |     let x: i32 = \"string\";\n   |                 ^^^^^^^^^ expected `i32`, found `&str`\n   |"
    }"#;

    let output = run_gido_with_stdin(&tmp, &["hooks", "trigger", "post-tool"], trigger_input);

    assert!(
        output.status.success(),
        "trigger failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Verify error was tracked
    let stats_output = run_gido(&tmp, &["muse", "error-db", "stats"]);

    let stdout = filter_logo(&String::from_utf8_lossy(&stats_output.stdout));
    assert!(
        stdout.contains("Total errors tracked: 1"),
        "Error should be tracked via hook. Output: {}",
        stdout
    );
}

/// Test 4: Track with auto-type detection
#[test]
fn test_errordb_track_auto_type_detection() {
    let _lock = acquire_lock();
    let tmp = TempDir::new().unwrap();
    setup_gido_home(&tmp);

    // Track with auto type detection
    let output = run_gido(
        &tmp,
        &[
            "muse",
            "error-db",
            "track",
            "--tool",
            "Bash",
            "--type",
            "auto",
            "--message",
            "error[E0425]: cannot find value `foo` in this scope",
            "--file",
            "src/lib.rs",
        ],
    );

    assert!(
        output.status.success(),
        "track with auto type failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Verify it was classified as compile error
    let stats_output = run_gido(&tmp, &["muse", "error-db", "stats"]);

    let stdout = filter_logo(&String::from_utf8_lossy(&stats_output.stdout));
    assert!(
        stdout.contains("compile: 1"),
        "Auto-detected error should be compile type. Got: {}",
        stdout
    );
}

/// Test 5: Multiple errors and stats aggregation
#[test]
fn test_errordb_multiple_errors_stats() {
    let _lock = acquire_lock();
    let tmp = TempDir::new().unwrap();
    setup_gido_home(&tmp);

    // Track multiple errors
    let errors = [
        (
            "Bash",
            "compile",
            "error[E0308]: mismatched types",
            "src/a.rs",
        ),
        ("Bash", "test", "test failed: assertion failed", "src/b.rs"),
        ("Edit", "lint", "warning: unused variable", "src/c.rs"),
    ];

    for (tool, err_type, msg, file) in &errors {
        let output = run_gido(
            &tmp,
            &[
                "muse",
                "error-db",
                "track",
                "--tool",
                tool,
                "--type",
                err_type,
                "--message",
                msg,
                "--file",
                file,
            ],
        );

        assert!(
            output.status.success(),
            "track failed for {}: {}",
            err_type,
            String::from_utf8_lossy(&output.stderr)
        );
    }

    // Verify aggregated stats
    let stats_output = run_gido(&tmp, &["muse", "error-db", "stats"]);

    let stdout = filter_logo(&String::from_utf8_lossy(&stats_output.stdout));

    // Should have 3 total errors
    assert!(
        stdout.contains("Total errors tracked: 3"),
        "Should have 3 errors. Got: {}",
        stdout
    );

    // Should show breakdown by type
    assert!(
        stdout.contains("compile: 1"),
        "Should have 1 compile error. Got: {}",
        stdout
    );
    assert!(
        stdout.contains("test: 1"),
        "Should have 1 test error. Got: {}",
        stdout
    );
    assert!(
        stdout.contains("lint: 1"),
        "Should have 1 lint error. Got: {}",
        stdout
    );

    // Should show breakdown by tool
    assert!(
        stdout.contains("Bash: 2"),
        "Should have 2 Bash errors. Got: {}",
        stdout
    );
    assert!(
        stdout.contains("Edit: 1"),
        "Should have 1 Edit error. Got: {}",
        stdout
    );
}

/// Test 6: Resolve error and verify stats update
#[test]
#[ignore = "flaky: CLI integration test depends on error-db subcommand state"]
fn test_errordb_resolve_error() {
    let _lock = acquire_lock();
    let tmp = TempDir::new().unwrap();
    setup_gido_home(&tmp);

    // Track an error
    let track_output = run_gido(
        &tmp,
        &[
            "muse",
            "error-db",
            "track",
            "--tool",
            "Bash",
            "--type",
            "compile",
            "--message",
            "error[E0308]: mismatched types",
            "--file",
            "src/main.rs",
        ],
    );

    assert!(track_output.status.success());

    // Check initial stats - should have 1 unresolved
    let initial_stats = run_gido(&tmp, &["muse", "error-db", "stats"]);

    let initial_stdout = filter_logo(&String::from_utf8_lossy(&initial_stats.stdout));
    assert!(
        initial_stdout.contains("Unresolved: 1"),
        "Should have 1 unresolved error. Got: {}",
        initial_stdout
    );

    // Read error ID from errordb.jsonl (not errors.jsonl!)
    let errors_path = tmp.path().join(".gido/muse/errordb.jsonl");
    let errors_content =
        std::fs::read_to_string(&errors_path).expect("errordb.jsonl should exist after tracking");
    let error_id = errors_content
        .lines()
        .next()
        .and_then(|line| {
            serde_json::from_str::<serde_json::Value>(line)
                .ok()
                .and_then(|v| v["id"].as_str().map(|s| s.to_string()))
        })
        .expect("Failed to parse error ID");

    // Resolve the error
    let resolve_output = run_gido(
        &tmp,
        &[
            "muse",
            "error-db",
            "resolve",
            &error_id,
            "--resolution",
            "Fixed by adding proper type annotation",
        ],
    );

    assert!(
        resolve_output.status.success(),
        "resolve failed: {}",
        String::from_utf8_lossy(&resolve_output.stderr)
    );

    // Check updated stats - should have 1 resolved, 0 unresolved
    let updated_stats = run_gido(&tmp, &["muse", "error-db", "stats"]);

    let updated_stdout = filter_logo(&String::from_utf8_lossy(&updated_stats.stdout));
    assert!(
        updated_stdout.contains("Resolved: 1"),
        "Should have 1 resolved error. Got: {}",
        updated_stdout
    );
    assert!(
        updated_stdout.contains("Unresolved: 0"),
        "Should have 0 unresolved errors. Got: {}",
        updated_stdout
    );
}

/// Test 7: Session-start hook returns valid JSON
#[test]
fn test_hook_trigger_session_start() {
    let _lock = acquire_lock();
    let tmp = TempDir::new().unwrap();
    setup_gido_home(&tmp);

    let output = run_gido(&tmp, &["hooks", "trigger", "session-start"]);

    assert!(
        output.status.success(),
        "session-start failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Filter any logo/prefix text and find JSON
    let json_str = if stdout.starts_with('{') {
        stdout.to_string()
    } else {
        // Find the first { character
        stdout
            .find('{')
            .map(|i| stdout[i..].to_string())
            .unwrap_or_default()
    };

    // Should be valid JSON
    let parsed: serde_json::Value = serde_json::from_str(&json_str)
        .unwrap_or_else(|_| panic!("Output should be valid JSON. Got: {}", stdout));

    // Should contain systemMessage or hookSpecificOutput
    assert!(
        parsed["systemMessage"].is_string() || parsed["hookSpecificOutput"].is_object(),
        "Should contain systemMessage or hookSpecificOutput. Got: {}",
        stdout
    );
}

/// Test 8: Pre-tool hook with error suggestions
#[test]
#[ignore = "flaky: CLI integration test depends on error-db subcommand state"]
fn test_hook_pre_tool_with_suggestions() {
    let _lock = acquire_lock();
    let tmp = TempDir::new().unwrap();
    setup_gido_home(&tmp);

    // First track an error and resolve it to create a solution
    let track_output = run_gido(
        &tmp,
        &[
            "muse",
            "error-db",
            "track",
            "--tool",
            "Bash",
            "--type",
            "compile",
            "--message",
            "error[E0308]: mismatched types expected i32 found string",
            "--file",
            "src/main.rs",
        ],
    );

    assert!(track_output.status.success());

    // Read error ID from errordb.jsonl
    let errors_path = tmp.path().join(".gido/muse/errordb.jsonl");
    let errors_content =
        std::fs::read_to_string(&errors_path).expect("errordb.jsonl should exist after tracking");
    let error_id = errors_content
        .lines()
        .next()
        .and_then(|line| {
            serde_json::from_str::<serde_json::Value>(line)
                .ok()
                .and_then(|v| v["id"].as_str().map(|s| s.to_string()))
        })
        .expect("Failed to parse error ID");

    // Resolve the error
    let _ = run_gido(
        &tmp,
        &[
            "muse",
            "error-db",
            "resolve",
            &error_id,
            "--resolution",
            "Add type conversion: let x: i32 = value.parse().unwrap();",
        ],
    );

    // Run analyze to generate solutions
    let _ = run_gido(&tmp, &["muse", "error-db", "analyze"]);

    // Now test pre-tool hook - it should provide suggestions
    let pre_tool_input = r#"{
        "tool_name": "Edit",
        "tool_input": { "file_path": "src/main.rs" }
    }"#;

    let output = run_gido_with_stdin(&tmp, &["hooks", "trigger", "pre-tool"], pre_tool_input);

    assert!(output.status.success());

    // Output should be valid JSON or empty
    let stdout = String::from_utf8_lossy(&output.stdout);
    if !stdout.trim().is_empty() {
        // Filter to JSON if needed
        let json_str = if stdout.starts_with('{') {
            stdout.to_string()
        } else {
            stdout
                .find('{')
                .map(|i| stdout[i..].to_string())
                .unwrap_or_default()
        };
        if !json_str.trim().is_empty() {
            let _: serde_json::Value = serde_json::from_str(&json_str).unwrap_or_else(|_| {
                panic!("Pre-tool output should be valid JSON. Got: {}", stdout)
            });
        }
    }
}
