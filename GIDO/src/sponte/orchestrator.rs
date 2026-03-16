use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use wait_timeout::ChildExt;

use super::mem::{BeliefUpdate, Memory};
use super::metric::MetricConfig;
use super::session::Session;
use super::veritas::Verdict;
use super::Track;

/// Context for a single experiment round.
pub struct ExperimentContext {
    pub track: Track,
    pub sponte_root: PathBuf,
    pub round: u32,
    pub best_value: Option<f64>,
    pub previous_value: Option<f64>,
    pub metric_config: MetricConfig,
}

/// Outcome of a single experiment round.
pub struct ExperimentOutcome {
    pub verdict: Verdict,
    pub metric_value: f64,
    pub hypothesis_text: String,
    pub belief_update_text: String,
    pub commit_hash: String,
}

/// Get the current short commit hash for a directory.
pub fn get_current_commit_hash(dir: &Path) -> Result<String, String> {
    let output = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .current_dir(dir)
        .output()
        .map_err(|e| format!("git rev-parse 실패: {e}"))?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Reset working tree to a specific commit hash (saved before experiment).
pub fn git_reset_hard_to(dir: &Path, commit_hash: &str) -> Result<(), String> {
    if commit_hash.is_empty() {
        return Err("빈 commit hash로 reset 불가".to_string());
    }
    let output = Command::new("git")
        .args(["reset", "--hard", commit_hash])
        .current_dir(dir)
        .output()
        .map_err(|e| format!("git reset 실패: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "git reset --hard {commit_hash} 실패: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

/// Run one experiment round: metric → crash check → extract → judge → belief update.
///
/// Phase 2 MVP: hypothesis_text and belief_update_text are placeholders.
/// Phase 3 will add Ratio/Corpus agent dispatch.
#[allow(unused_variables)]
pub fn run_experiment_round(
    ctx: &ExperimentContext,
    mem: &mut Memory,
    session: &mut Session,
) -> Result<ExperimentOutcome, String> {
    let project_root = crate::gido_paths::project_root();

    // 0. Save commit hash before experiment (for safe git reset)
    let pre_experiment_hash = get_current_commit_hash(&project_root).unwrap_or_default();

    // 1. Ratio: Retrieval Reasoning + hypothesis generation
    // Phase 2 MVP: placeholder (agent dispatch is Phase 3)
    // TODO(Phase 3): Agent(subagent_type="sponte:ratio", prompt=...)
    let hypothesis_text = format!(
        "Round {} — manual hypothesis (에이전트 디스패치 미구현)",
        ctx.round
    );

    // 2. Corpus: code modification
    // Phase 2 MVP: user modifies code manually before running
    // TODO(Phase 3): Agent(subagent_type="sponte:corpus", prompt=...)
    let commit_hash = get_current_commit_hash(&project_root).unwrap_or_default();

    // 3. Metric command execution
    let metric_cmd = ctx
        .metric_config
        .commands
        .as_ref()
        .and_then(|c| c.metric.as_ref())
        .ok_or("metric 커맨드 미설정")?;
    let timeout = ctx
        .metric_config
        .timeout
        .as_ref()
        .map(|t| t.experiment_seconds)
        .unwrap_or(60);

    let log = run_metric_command(metric_cmd, &project_root, timeout)?;

    // 4. Crash check
    if let Some(crash_pat) = &ctx.metric_config.metric.crash_pattern {
        if super::veritas_code::check_crash(&log, crash_pat) {
            git_reset_hard_to(&project_root, &pre_experiment_hash)?;
            mem.apply_update(BeliefUpdate::Crash {
                round: ctx.round,
                pattern: format!("CRASH 패턴 매칭: {crash_pat}"),
            });
            return Ok(ExperimentOutcome {
                verdict: Verdict::Crash,
                metric_value: 0.0,
                hypothesis_text,
                belief_update_text: "CRASH".to_string(),
                commit_hash,
            });
        }
    }

    // 5. Extract metric
    let pattern = ctx
        .metric_config
        .metric
        .extract_pattern
        .as_deref()
        .ok_or("extract_pattern 미설정")?;
    let value = match super::veritas_code::extract_metric(&log, pattern) {
        Ok(v) => v,
        Err(e) => {
            git_reset_hard_to(&project_root, &pre_experiment_hash)?;
            mem.apply_update(BeliefUpdate::Crash {
                round: ctx.round,
                pattern: format!("메트릭 추출 실패: {e}"),
            });
            return Ok(ExperimentOutcome {
                verdict: Verdict::Crash,
                metric_value: 0.0,
                hypothesis_text,
                belief_update_text: "CRASH — metric extraction failed".to_string(),
                commit_hash,
            });
        }
    };

    // 6. Judge
    let verdict = super::veritas::judge(
        ctx.best_value,
        value,
        &ctx.metric_config.metric.direction,
        ctx.metric_config.metric.keep_threshold,
    );

    // 7. Git reset on DISCARD (using saved pre-experiment hash)
    if verdict == Verdict::Discard {
        git_reset_hard_to(&project_root, &pre_experiment_hash)?;
    }

    // 8. Belief Update
    let belief_update_text = match verdict {
        Verdict::Keep => {
            let text = format!("Confirmed: round {} 개선 확인", ctx.round);
            mem.apply_update(BeliefUpdate::Keep {
                round: ctx.round,
                description: text.clone(),
                from_active: None,
            });
            text
        }
        Verdict::Discard => {
            let text = format!("Rejected: round {} 개선 없음", ctx.round);
            mem.apply_update(BeliefUpdate::Discard {
                round: ctx.round,
                description: text.clone(),
                from_active: None,
            });
            text
        }
        Verdict::Crash => "CRASH".to_string(),
    };

    Ok(ExperimentOutcome {
        verdict,
        metric_value: value,
        hypothesis_text,
        belief_update_text,
        commit_hash,
    })
}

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
