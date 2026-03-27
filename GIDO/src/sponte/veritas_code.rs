use regex::Regex;
use std::path::Path;

use super::metric::GuardDef;
use super::orchestrator::run_metric_command;

pub fn extract_metric(log: &str, pattern: &str) -> Result<f64, String> {
    let re = Regex::new(pattern)
        .map_err(|e| format!("메트릭 추출 패턴 오류: {e}"))?;

    let captures = re.captures(log)
        .ok_or_else(|| "run.log에서 메트릭을 찾을 수 없음".to_string())?;

    let value_str = captures.get(1)
        .ok_or_else(|| "메트릭 값 캡처 그룹 없음".to_string())?
        .as_str();

    value_str.parse::<f64>()
        .map_err(|e| format!("메트릭 값 파싱 실패: {e}"))
}

pub fn check_crash(log: &str, crash_pattern: &str) -> bool {
    match Regex::new(crash_pattern) {
        Ok(re) => re.is_match(log),
        Err(_) => false,
    }
}

/// Guard 체크 결과.
pub struct GuardResult {
    pub name: String,
    pub value: f64,
    pub passed: bool,
    pub reason: String,
}

/// 모든 guard를 실행하고 결과를 반환.
/// guard 커맨드 → 메트릭 추출 → minimum/maximum 임계값 비교.
pub fn check_guards(
    guards: &[GuardDef],
    working_dir: &Path,
    timeout_seconds: u64,
) -> Vec<GuardResult> {
    guards
        .iter()
        .map(|guard| {
            let log = match run_metric_command(&guard.command, working_dir, timeout_seconds) {
                Ok(l) => l,
                Err(e) => {
                    return GuardResult {
                        name: guard.name.clone(),
                        value: 0.0,
                        passed: false,
                        reason: format!("guard '{}' 커맨드 실행 실패: {e}", guard.name),
                    }
                }
            };
            let value = match extract_metric(&log, &guard.extract_pattern) {
                Ok(v) => v,
                Err(e) => {
                    return GuardResult {
                        name: guard.name.clone(),
                        value: 0.0,
                        passed: false,
                        reason: format!("guard '{}' 메트릭 추출 실패: {e}", guard.name),
                    }
                }
            };
            let (passed, reason) = check_guard_threshold(guard, value);
            GuardResult {
                name: guard.name.clone(),
                value,
                passed,
                reason,
            }
        })
        .collect()
}

/// Post-KEEP verification: check that hypothesis-claimed changes actually exist in git diff.
/// Returns Ok(true) if changes verified, Ok(false) if no changes found.
pub fn verify_changes_exist(
    working_dir: &Path,
    pre_commit_hash: &str,
    hypothesis_text: &str,
) -> Result<bool, String> {
    // 0. Validate pre_commit_hash
    if pre_commit_hash.is_empty() {
        return Err("empty pre_commit_hash".to_string());
    }

    // 1. Get changed files via git diff (committed changes)
    let committed = std::process::Command::new("git")
        .args(["diff", "--name-only", pre_commit_hash, "HEAD"])
        .current_dir(working_dir)
        .output()
        .map_err(|e| format!("git diff failed: {e}"))?;

    // 1b. Also check uncommitted working tree changes
    let uncommitted = std::process::Command::new("git")
        .args(["diff", "--name-only"])
        .current_dir(working_dir)
        .output()
        .map_err(|e| format!("git diff (working tree) failed: {e}"))?;

    // 1c. And untracked new files
    let untracked = std::process::Command::new("git")
        .args(["ls-files", "--others", "--exclude-standard"])
        .current_dir(working_dir)
        .output()
        .map_err(|e| format!("git ls-files failed: {e}"))?;

    let changed_files = format!(
        "{}\n{}\n{}",
        String::from_utf8_lossy(&committed.stdout),
        String::from_utf8_lossy(&uncommitted.stdout),
        String::from_utf8_lossy(&untracked.stdout),
    );

    // 2. No files changed at all → false
    if changed_files.trim().is_empty() {
        return Ok(false);
    }

    // 3. Extract file paths from hypothesis text
    let mentioned_files: Vec<&str> = hypothesis_text
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            // Match paths with extensions like src/foo.rs, lib/bar.py
            if trimmed.contains('/')
                && (trimmed.contains(".rs")
                    || trimmed.contains(".py")
                    || trimmed.contains(".ts")
                    || trimmed.contains(".js")
                    || trimmed.contains(".toml"))
            {
                trimmed
                    .split_whitespace()
                    .find(|w| w.contains('/') && w.contains('.'))
            } else {
                None
            }
        })
        .collect();

    // If hypothesis doesn't mention specific files, just verify something changed
    if mentioned_files.is_empty() {
        return Ok(true);
    }

    // Check if at least one mentioned file appears in the diff
    let any_match = mentioned_files.iter().any(|mf| {
        changed_files.lines().any(|cf| {
            let cf = cf.trim();
            cf.ends_with(mf) || mf.ends_with(cf)
        })
    });

    Ok(any_match)
}

fn check_guard_threshold(guard: &GuardDef, value: f64) -> (bool, String) {
    if let Some(min) = guard.minimum {
        if value < min {
            return (
                false,
                format!(
                    "guard '{}' 위반: {:.2} < {:.2} (minimum)",
                    guard.name, value, min
                ),
            );
        }
    }
    if let Some(max) = guard.maximum {
        if value > max {
            return (
                false,
                format!(
                    "guard '{}' 위반: {:.2} > {:.2} (maximum)",
                    guard.name, value, max
                ),
            );
        }
    }
    (true, "통과".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper: extract mentioned file paths from hypothesis text (same logic as verify_changes_exist).
    fn extract_mentioned_files(hypothesis: &str) -> Vec<&str> {
        hypothesis
            .lines()
            .filter_map(|line| {
                let trimmed = line.trim();
                if trimmed.contains('/')
                    && (trimmed.contains(".rs")
                        || trimmed.contains(".py")
                        || trimmed.contains(".ts")
                        || trimmed.contains(".js")
                        || trimmed.contains(".toml"))
                {
                    trimmed
                        .split_whitespace()
                        .find(|w| w.contains('/') && w.contains('.'))
                } else {
                    None
                }
            })
            .collect()
    }

    #[test]
    fn test_verify_no_mentioned_files_but_changes_exist() {
        // If hypothesis doesn't mention specific files, extraction returns empty
        let hypothesis = "Improve performance by reducing allocations";
        let mentioned = extract_mentioned_files(hypothesis);
        assert!(mentioned.is_empty());
    }

    #[test]
    fn test_extract_files_from_hypothesis() {
        let hypothesis =
            "Modify src/sponte/mem.rs to add pruning\nAlso update src/commands/run.rs";
        let mentioned = extract_mentioned_files(hypothesis);
        assert_eq!(mentioned.len(), 2);
        assert!(mentioned.contains(&"src/sponte/mem.rs"));
        assert!(mentioned.contains(&"src/commands/run.rs"));
    }

    #[test]
    fn test_extract_files_various_extensions() {
        // Each line yields the first matching path token (split_whitespace + find)
        let hypothesis =
            "Edit src/lib.ts for types\nUpdate config/settings.toml\nFix src/app.js\nRun scripts/run.py";
        let mentioned = extract_mentioned_files(hypothesis);
        assert_eq!(mentioned.len(), 4);
        assert!(mentioned.contains(&"src/lib.ts"));
        assert!(mentioned.contains(&"config/settings.toml"));
        assert!(mentioned.contains(&"src/app.js"));
        assert!(mentioned.contains(&"scripts/run.py"));
    }

    #[test]
    fn test_extract_ignores_lines_without_paths() {
        let hypothesis = "This is a plain description.\nNo file paths here.\nJust text.";
        let mentioned = extract_mentioned_files(hypothesis);
        assert!(mentioned.is_empty());
    }
}
