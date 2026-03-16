use std::io::Read;
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use wait_timeout::ChildExt;

pub fn run_metric_command(
    command: &str,
    working_dir: &Path,
    timeout_seconds: u64,
) -> Result<String, String> {
    // Use sh -c to handle quoted arguments and pipes
    let mut child = Command::new("sh")
        .args(["-c", command])
        .current_dir(working_dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("metric 커맨드 실행 실패: {e}"))?;

    let timeout = Duration::from_secs(timeout_seconds);

    // Read stdout/stderr in threads BEFORE wait to prevent pipe buffer deadlock
    let stdout_thread = child.stdout.take().map(|out| {
        std::thread::spawn(move || {
            let mut s = String::new();
            let mut reader = out;
            reader.read_to_string(&mut s).ok();
            s
        })
    });
    let stderr_thread = child.stderr.take().map(|err| {
        std::thread::spawn(move || {
            let mut s = String::new();
            let mut reader = err;
            reader.read_to_string(&mut s).ok();
            s
        })
    });

    match child
        .wait_timeout(timeout)
        .map_err(|e| format!("metric 커맨드 대기 실패: {e}"))?
    {
        Some(_status) => {
            let stdout = stdout_thread
                .map(|t| t.join().unwrap_or_default())
                .unwrap_or_default();
            let stderr = stderr_thread
                .map(|t| t.join().unwrap_or_default())
                .unwrap_or_default();
            Ok(format!("{stdout}\n{stderr}"))
        }
        None => {
            child.kill().ok();
            Err(format!(
                "metric 커맨드 타임아웃 ({timeout_seconds}초 초과)"
            ))
        }
    }
}
