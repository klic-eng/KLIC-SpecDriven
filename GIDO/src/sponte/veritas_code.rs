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
