use crate::harness::config::HarnessConfig;
use crate::harness::git_ops;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

const PROTECTED_BRANCHES: &[&str] = &["main", "master", "trunk", "production"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckResult {
    pub name: String,
    pub passed: bool,
    pub message: String,
}

impl CheckResult {
    pub fn pass(name: &str, msg: &str) -> Self {
        Self {
            name: name.to_string(),
            passed: true,
            message: msg.to_string(),
        }
    }

    pub fn fail(name: &str, msg: &str) -> Self {
        Self {
            name: name.to_string(),
            passed: false,
            message: msg.to_string(),
        }
    }
}

#[derive(Debug)]
pub struct PreconditionReport {
    pub passed: bool,
    pub checks: Vec<CheckResult>,
    pub blockers: Vec<String>,
}

pub struct PreconditionGate;

impl PreconditionGate {
    /// `.git` 디렉토리 존재 확인
    pub fn check_git_repo(dir: &Path) -> CheckResult {
        if dir.join(".git").exists() {
            CheckResult::pass("git_repo", "Git 저장소 확인됨")
        } else {
            CheckResult::fail("git_repo", "Git 저장소가 아님 (.git 디렉토리 없음)")
        }
    }

    /// 보호 브랜치(main/master/trunk/production)에 있는지 확인
    pub fn check_branch(dir: &Path) -> CheckResult {
        match git_ops::branch_name(dir) {
            Ok(name) if PROTECTED_BRANCHES.contains(&name.as_str()) => {
                CheckResult::fail("branch", &format!("보호 브랜치 '{}'에서는 실행 불가", name))
            }
            Ok(name) => CheckResult::pass("branch", &format!("브랜치: {}", name)),
            Err(e) => CheckResult::fail("branch", &format!("브랜치 확인 실패: {e}")),
        }
    }

    /// 미커밋 변경사항 없는지 확인
    pub fn check_clean_tree(dir: &Path) -> CheckResult {
        match git_ops::is_clean(dir) {
            Ok(true) => CheckResult::pass("clean_tree", "작업 트리 깨끗함"),
            Ok(false) => CheckResult::fail("clean_tree", "미커밋 변경사항 존재"),
            Err(e) => CheckResult::fail("clean_tree", &format!("상태 확인 실패: {e}")),
        }
    }

    /// scope glob 패턴에 매칭되는 파일이 존재하는지 확인
    pub fn check_scope_files_exist(scope: &[String], dir: &Path) -> CheckResult {
        let mut total_matches = 0;
        let mut empty_patterns = Vec::new();

        for pattern in scope {
            if let Err(message) = validate_scope_pattern(pattern) {
                return CheckResult::fail("scope_files", &message);
            }

            let full_pattern = dir.join(pattern).to_string_lossy().to_string();
            match glob::glob(&full_pattern) {
                Ok(paths) => {
                    let count = paths.filter_map(|r| r.ok()).count();
                    if count == 0 {
                        empty_patterns.push(pattern.clone());
                    }
                    total_matches += count;
                }
                Err(e) => {
                    return CheckResult::fail(
                        "scope_files",
                        &format!("glob 패턴 오류 '{}': {e}", pattern),
                    );
                }
            }
        }

        if empty_patterns.is_empty() {
            CheckResult::pass("scope_files", &format!("{}개 파일 매칭됨", total_matches))
        } else {
            CheckResult::fail(
                "scope_files",
                &format!(
                    "매칭 파일 없는 패턴: {} (총 {}개 매칭)",
                    empty_patterns.join(", "),
                    total_matches
                ),
            )
        }
    }

    /// 메트릭 명령이 baseline에서 실행 가능한지 확인
    pub fn check_metric_command(cmd: &str, timeout_seconds: u64) -> CheckResult {
        match run_command_with_timeout(cmd, timeout_seconds) {
            Ok(output) if !output.trim().is_empty() => CheckResult::pass(
                "metric_command",
                &format!("메트릭 명령 실행 성공 ({} bytes 출력)", output.len()),
            ),
            Ok(_) => CheckResult::fail("metric_command", "메트릭 명령 출력 없음"),
            Err(e) => CheckResult::fail("metric_command", &format!("메트릭 명령 실패: {e}")),
        }
    }

    /// 가드 명령이 baseline에서 실행 가능한지 확인
    pub fn check_guard_command(cmd: &str, timeout_seconds: u64) -> CheckResult {
        match run_command_with_timeout(cmd, timeout_seconds) {
            Ok(_) => CheckResult::pass("guard_command", "가드 명령 실행 성공"),
            Err(e) => CheckResult::fail("guard_command", &format!("가드 명령 실패: {e}")),
        }
    }

    /// 모든 전제조건 검사 실행
    pub fn run_all(config: &HarnessConfig, dir: &Path) -> PreconditionReport {
        let mut checks = vec![
            Self::check_git_repo(dir),
            Self::check_branch(dir),
            Self::check_clean_tree(dir),
            Self::check_scope_files_exist(&config.scope, dir),
            Self::check_metric_command(&config.metric.command, config.timeout_seconds),
        ];

        if let Some(ref guard) = config.guard {
            checks.push(Self::check_guard_command(
                &guard.command,
                config.timeout_seconds,
            ));
        }

        let blockers: Vec<String> = checks
            .iter()
            .filter(|c| !c.passed)
            .map(|c| format!("[{}] {}", c.name, c.message))
            .collect();

        PreconditionReport {
            passed: blockers.is_empty(),
            checks,
            blockers,
        }
    }
}

fn validate_scope_pattern(pattern: &str) -> Result<(), String> {
    let trimmed = pattern.trim();
    if trimmed.is_empty() {
        return Err("scope 패턴이 비어있음".to_string());
    }
    if trimmed.contains("..") {
        return Err(format!(
            "scope 패턴에 상위 디렉토리 참조 금지: '{}'",
            pattern
        ));
    }
    if trimmed.contains('\\') || Path::new(trimmed).is_absolute() {
        return Err(format!(
            "scope 패턴은 프로젝트 상대 경로여야 함: '{}'",
            pattern
        ));
    }
    Ok(())
}

fn run_command_with_timeout(cmd: &str, timeout_seconds: u64) -> Result<String, String> {
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    let timeout = Duration::from_secs(timeout_seconds.max(10));
    let cmd_owned = cmd.to_string();
    let cmd_display = cmd.chars().take(80).collect::<String>();

    let (tx, rx) = mpsc::channel();

    let child = Command::new("sh")
        .arg("-c")
        .arg(&cmd_owned)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("명령 실행 실패: {e}"))?;

    let pid = child.id();
    thread::spawn(move || {
        let output = child.wait_with_output();
        let _ = tx.send(output);
    });

    match rx.recv_timeout(timeout) {
        Ok(Ok(output)) => {
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(stderr.trim().to_string());
            }
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        }
        Ok(Err(e)) => Err(format!("명령 실행 실패: {e}")),
        Err(_) => {
            // 타임아웃: 자식 프로세스 강제 종료
            #[cfg(unix)]
            {
                unsafe {
                    libc::kill(pid as i32, libc::SIGTERM);
                }
            }
            #[cfg(not(unix))]
            {
                let _ = Command::new("kill").args([&pid.to_string()]).output();
            }
            Err(format!(
                "명령 타임아웃 ({}초): '{}'",
                timeout.as_secs(),
                cmd_display
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn init_temp_repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        git_ops::run_git_test(&["init"], p).unwrap();
        git_ops::run_git_test(&["config", "user.email", "test@test.com"], p).unwrap();
        git_ops::run_git_test(&["config", "user.name", "Test"], p).unwrap();
        fs::write(p.join("initial.txt"), "init").unwrap();
        git_ops::safe_add(&[std::path::PathBuf::from("initial.txt")], p).unwrap();
        git_ops::safe_commit("init", p).unwrap();
        dir
    }

    #[test]
    fn check_scope_files_exist_rejects_parent_patterns() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir_all(&project).unwrap();
        fs::write(root.path().join("outside.rs"), "fn outside() {}").unwrap();

        let result =
            PreconditionGate::check_scope_files_exist(&["../outside.rs".to_string()], &project);

        assert!(!result.passed);
        assert!(result.message.contains("상위 디렉토리"));
    }

    #[test]
    fn test_check_git_repo_valid() {
        let dir = init_temp_repo();
        let result = PreconditionGate::check_git_repo(dir.path());
        assert!(result.passed);
    }

    #[test]
    fn test_check_git_repo_invalid() {
        let dir = tempfile::tempdir().unwrap();
        let result = PreconditionGate::check_git_repo(dir.path());
        assert!(!result.passed);
    }

    #[test]
    fn test_check_clean_tree() {
        let dir = init_temp_repo();
        let result = PreconditionGate::check_clean_tree(dir.path());
        assert!(result.passed);

        fs::write(dir.path().join("dirty.txt"), "dirty").unwrap();
        let result = PreconditionGate::check_clean_tree(dir.path());
        assert!(!result.passed);
    }

    #[test]
    fn test_check_metric_command() {
        let result = PreconditionGate::check_metric_command("echo 42.5", 10);
        assert!(result.passed);

        let result = PreconditionGate::check_metric_command("echo", 10);
        assert!(!result.passed);
    }
}
