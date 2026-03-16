use std::fs;
use tempfile::TempDir;

use gido::sponte::orchestrator::run_metric_command;

#[test]
fn test_run_metric_command_captures_stdout() {
    let tmp = TempDir::new().unwrap();
    let script = tmp.path().join("bench.sh");
    fs::write(&script, "#!/bin/bash\necho 'execution_time_ms: 42.5'").unwrap();

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    }

    let log = run_metric_command(script.to_str().unwrap(), tmp.path(), 60).unwrap();

    assert!(log.contains("execution_time_ms: 42.5"));
}

#[test]
fn test_run_metric_command_captures_stderr() {
    let tmp = TempDir::new().unwrap();
    let script = tmp.path().join("warn.sh");
    fs::write(
        &script,
        "#!/bin/bash\necho 'metric: 10' && echo 'WARNING: slow' >&2",
    )
    .unwrap();

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    }

    let log = run_metric_command(script.to_str().unwrap(), tmp.path(), 60).unwrap();

    assert!(log.contains("metric: 10"));
    assert!(log.contains("WARNING: slow"));
}

#[test]
fn test_run_metric_command_timeout() {
    let tmp = TempDir::new().unwrap();
    let script = tmp.path().join("slow.sh");
    fs::write(&script, "#!/bin/bash\nsleep 30").unwrap();

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    }

    let result = run_metric_command(script.to_str().unwrap(), tmp.path(), 1);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("타임아웃"));
}

#[test]
fn test_run_metric_command_with_sh_c_pipes() {
    let tmp = TempDir::new().unwrap();
    let log = run_metric_command("echo 'hello world' | tr 'h' 'H'", tmp.path(), 60).unwrap();

    assert!(log.contains("Hello world"));
}
