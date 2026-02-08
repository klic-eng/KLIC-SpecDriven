// tests/hooks_script_test.rs
use gido::hooks::script::ScriptExecutor;

#[tokio::test]
async fn test_execute_simple_echo() {
    let executor = ScriptExecutor::new();
    let result = executor.execute("echo 'hello world'").await.unwrap();

    assert!(result.success);
    assert!(result.stdout.contains("hello world"));
}

#[tokio::test]
async fn test_execute_with_environment_variables() {
    let executor = ScriptExecutor::new();
    let result = executor.execute_with_env(
        "echo $TEST_VAR",
        &[("TEST_VAR", "test_value")]
    ).await.unwrap();

    assert!(result.stdout.contains("test_value"));
}

#[tokio::test]
async fn test_execute_failing_command() {
    let executor = ScriptExecutor::new();
    let result = executor.execute("exit 1").await.unwrap();

    assert!(!result.success);
    assert_eq!(result.exit_code, Some(1));
}
