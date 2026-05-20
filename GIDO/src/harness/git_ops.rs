use std::path::{Path, PathBuf};
use std::process::Command;

/// 테스트에서만 사용하는 내부 git 실행 함수
#[cfg(test)]
pub fn run_git_test(args: &[&str], dir: &Path) -> Result<String, String> {
    run_git(args, dir)
}

fn run_git(args: &[&str], dir: &Path) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("git 실행 실패: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git {} 실패: {}", args.join(" "), stderr.trim()));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// `git add <path1> <path2> ...` — 특정 경로만 스테이징. 절대 `-A`나 `.` 사용 안 함.
pub fn safe_add(paths: &[PathBuf], dir: &Path) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }

    let mut args: Vec<String> = vec!["add".to_string()];
    for p in paths {
        args.push(
            p.to_str()
                .ok_or_else(|| format!("경로 변환 실패: {}", p.display()))?
                .to_string(),
        );
    }

    let output = Command::new("git")
        .args(&args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("git add 실행 실패: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git add 실패: {}", stderr.trim()));
    }

    Ok(())
}

/// `git commit -m <message>` 후 커밋 SHA 반환
/// 빈 메시지는 거부
pub fn safe_commit(message: &str, dir: &Path) -> Result<String, String> {
    if message.trim().is_empty() {
        return Err("커밋 메시지가 비어있음".to_string());
    }
    run_git(&["commit", "-m", message], dir)?;
    get_current_commit(dir)
}

/// `git stash push` — `git reset --hard` 대신 복구 가능한 revert
/// clean tree면 아무 작업도 하지 않고 Ok 반환
pub fn stash_push(dir: &Path) -> Result<String, String> {
    if is_clean(dir)? {
        return Ok("(clean tree, nothing to stash)".to_string());
    }
    run_git(&["stash", "push", "-m", "harness-auto"], dir)
}

/// `git stash pop` — 스태시된 작업 복구
pub fn stash_pop(dir: &Path) -> Result<(), String> {
    run_git(&["stash", "pop"], dir)?;
    Ok(())
}

/// HEAD 커밋 SHA 조회
pub fn get_current_commit(dir: &Path) -> Result<String, String> {
    run_git(&["rev-parse", "HEAD"], dir)
}

/// 현재 브랜치명 조회
pub fn branch_name(dir: &Path) -> Result<String, String> {
    run_git(&["rev-parse", "--abbrev-ref", "HEAD"], dir)
}

/// 미커밋 변경사항 없으면 true
pub fn is_clean(dir: &Path) -> Result<bool, String> {
    let output = run_git(&["status", "--porcelain"], dir)?;
    Ok(output.is_empty())
}

/// 두 커밋 사이 변경 파일 목록
pub fn changed_files(from: &str, to: &str, dir: &Path) -> Result<Vec<PathBuf>, String> {
    let output = run_git(&["diff", "--name-only", from, to], dir)?;
    if output.is_empty() {
        return Ok(vec![]);
    }
    Ok(output.lines().map(PathBuf::from).collect())
}

/// 작업 트리의 변경 파일 (스테이징 + 미스테이징 + untracked)
pub fn working_changed_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let output = run_git(&["diff", "--name-only", "HEAD"], dir)?;
    let staged = run_git(&["diff", "--cached", "--name-only"], dir)?;
    let untracked = run_git(&["ls-files", "--others", "--exclude-standard"], dir)?;

    let mut seen = std::collections::HashSet::new();
    let mut files: Vec<PathBuf> = Vec::new();
    for line in output
        .lines()
        .chain(staged.lines())
        .chain(untracked.lines())
    {
        if line.is_empty() {
            continue;
        }
        let pb = PathBuf::from(line);
        if seen.insert(pb.clone()) {
            files.push(pb);
        }
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn init_temp_repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        run_git(&["init"], p).unwrap();
        run_git(&["config", "user.email", "test@test.com"], p).unwrap();
        run_git(&["config", "user.name", "Test"], p).unwrap();
        fs::write(p.join("initial.txt"), "init").unwrap();
        safe_add(&[PathBuf::from("initial.txt")], p).unwrap();
        safe_commit("init", p).unwrap();
        dir
    }

    #[test]
    fn test_get_current_commit() {
        let dir = init_temp_repo();
        let sha = get_current_commit(dir.path()).unwrap();
        assert_eq!(sha.len(), 40);
    }

    #[test]
    fn test_branch_name() {
        let dir = init_temp_repo();
        let name = branch_name(dir.path()).unwrap();
        // 초기 브랜치는 master 또는 main
        assert!(name == "master" || name == "main");
    }

    #[test]
    fn test_is_clean() {
        let dir = init_temp_repo();
        assert!(is_clean(dir.path()).unwrap());
        fs::write(dir.path().join("dirty.txt"), "dirty").unwrap();
        assert!(!is_clean(dir.path()).unwrap());
    }

    #[test]
    fn test_safe_add_and_commit() {
        let dir = init_temp_repo();
        fs::write(dir.path().join("new.txt"), "hello").unwrap();
        safe_add(&[PathBuf::from("new.txt")], dir.path()).unwrap();
        let sha = safe_commit("add new", dir.path()).unwrap();
        assert_eq!(sha.len(), 40);
        assert!(is_clean(dir.path()).unwrap());
    }

    #[test]
    fn test_stash_push_pop() {
        let dir = init_temp_repo();
        fs::write(dir.path().join("stash.txt"), "stash me").unwrap();
        safe_add(&[PathBuf::from("stash.txt")], dir.path()).unwrap();
        stash_push(dir.path()).unwrap();
        assert!(is_clean(dir.path()).unwrap());
        stash_pop(dir.path()).unwrap();
        assert!(
            !dir.path().join("stash.txt").exists()
                || fs::read_to_string(dir.path().join("stash.txt")).unwrap() == "stash me"
        );
    }

    #[test]
    fn test_changed_files() {
        let dir = init_temp_repo();
        let before = get_current_commit(dir.path()).unwrap();
        fs::write(dir.path().join("changed.txt"), "changed").unwrap();
        safe_add(&[PathBuf::from("changed.txt")], dir.path()).unwrap();
        safe_commit("add changed", dir.path()).unwrap();
        let after = get_current_commit(dir.path()).unwrap();
        let files = changed_files(&before, &after, dir.path()).unwrap();
        assert!(files.contains(&PathBuf::from("changed.txt")));
    }

    #[test]
    fn test_working_changed_files() {
        let dir = init_temp_repo();
        fs::write(dir.path().join("work.txt"), "working").unwrap();
        // git diff HEAD only shows tracked files; must stage first
        safe_add(&[PathBuf::from("work.txt")], dir.path()).unwrap();
        let files = working_changed_files(dir.path()).unwrap();
        assert!(files.contains(&PathBuf::from("work.txt")));
    }
}
