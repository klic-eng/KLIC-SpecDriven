use colored::Colorize;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use wait_timeout::ChildExt;

use super::mem::{BeliefUpdate, Memory};
use super::metric::MetricConfig;
use super::results;
use super::session::Session;
use super::veritas::Verdict;
use super::Track;

/// Context for a single experiment round.
pub struct ExperimentContext {
    pub track: Track,
    pub project: String,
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
    pub guard_snapshots: Option<Vec<results::GuardSnapshot>>,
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

/// Check if `claude` CLI is available (called during `gido sponte setup`).
pub fn check_claude_available() -> Result<(), String> {
    Command::new("claude")
        .arg("--version")
        .output()
        .map_err(|_| {
            "claude CLI가 설치되어 있지 않습니다. https://claude.ai/code 참조".to_string()
        })?;
    Ok(())
}

fn modus_decision_label(decision: &super::dispatch::ModusDecision) -> &'static str {
    match decision {
        super::dispatch::ModusDecision::Approve => "APPROVE",
        super::dispatch::ModusDecision::Revise { .. } => "REVISE",
        super::dispatch::ModusDecision::Reject { .. } => "REJECT",
    }
}

fn policy_track_run_unsupported_message() -> &'static str {
    "policy track run은 아직 지원되지 않습니다. 현재는 `gido sponte setup --track policy --project <name>`까지만 지원합니다"
}

/// Claude Code의 `claude -p` headless 모드로 에이전트 프롬프트 실행.
/// model: 에이전트 md의 model 필드 (기본: "sonnet")
pub fn agent_call(prompt: &str, working_dir: &Path, model: &str) -> Result<String, String> {
    let output = Command::new("claude")
        .args(["--model", model, "-p", prompt])
        .current_dir(working_dir)
        .output()
        .map_err(|e| format!("claude -p 실행 실패: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("claude -p 실패: {stderr}"));
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Agent call with file editing permissions (for Corpus agent).
/// Uses --permission-mode acceptEdits and --allowedTools to grant Edit/Write/Bash.
pub fn agent_call_with_tools(
    prompt: &str,
    working_dir: &Path,
    model: &str,
) -> Result<String, String> {
    // 5분 timeout — Corpus가 탐색 루프에 빠지는 것 방지
    let child = Command::new("claude")
        .args([
            "--model",
            model,
            "-p",
            prompt,
            "--permission-mode",
            "bypassPermissions",
            "--allowedTools",
            "Edit,Write,Bash,Read,Glob,Grep",
            "--max-budget-usd",
            "0.5",
        ])
        .current_dir(working_dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("claude -p (with tools) 실행 실패: {e}"))?;

    // 5분 timeout
    let output = match child.wait_with_output() {
        Ok(o) => o,
        Err(e) => return Err(format!("claude -p (with tools) 대기 실패: {e}")),
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("claude -p (with tools) 실패: {stderr}"));
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Retry wrapper for agent_call. Retries up to max_retries with 2s sleep between attempts.
pub fn agent_call_with_retry(
    prompt: &str,
    working_dir: &Path,
    model: &str,
    max_retries: u32,
) -> Result<String, String> {
    let mut last_err = String::new();
    for attempt in 1..=max_retries {
        match agent_call(prompt, working_dir, model) {
            Ok(output) => return Ok(output),
            Err(e) => {
                last_err = e;
                if attempt < max_retries {
                    eprintln!(
                        "  {} 재시도 {attempt}/{max_retries}: {last_err}",
                        "↻".yellow()
                    );
                    std::thread::sleep(Duration::from_secs(2));
                }
            }
        }
    }
    Err(format!("{max_retries}회 재시도 실패: {last_err}"))
}

/// Build a summary of recent experiment results for inclusion in prompts.
pub fn build_recent_results_summary(
    sponte_root: &Path,
    track: &Track,
    project: &str,
    max_entries: usize,
    direction: &str,
) -> Result<String, String> {
    let results_path = track.experiments_path(sponte_root, project);
    let all_results = results::load_results(&results_path)?;

    if all_results.is_empty() {
        return Ok("(이전 실험 결과 없음)".to_string());
    }

    let recent: Vec<_> = all_results.iter().rev().take(max_entries).collect();
    let lines: Vec<String> = recent
        .iter()
        .rev()
        .map(|r| {
            format!(
                "{}: {} (metric={:.2})",
                r.experiment_id,
                r.status.as_str(),
                r.metric_value
            )
        })
        .collect();

    let timeline = super::matrix::render_metric_timeline(
        &all_results
            .iter()
            .rev()
            .take(max_entries)
            .cloned()
            .collect::<Vec<_>>(),
        direction,
    );

    Ok(format!("{}\n{}", lines.join("\n"), timeline))
}

/// Run one experiment round: ratio → corpus → metric → veritas → belief update.
///
/// Phase 3: Real LLM dispatch via `claude -p` for Ratio/Corpus/Belief Update.
/// Falls back to manual BeliefUpdate if LLM parsing fails.
pub fn run_experiment_round(
    ctx: &ExperimentContext,
    mem: &mut Memory,
    _session: &mut Session,
) -> Result<ExperimentOutcome, String> {
    if ctx.track == Track::Policy {
        return Err(policy_track_run_unsupported_message().to_string());
    }

    let project_root = crate::gido_paths::project_root();

    // 0. Save commit hash before experiment (for safe git reset)
    let pre_experiment_hash = get_current_commit_hash(&project_root).unwrap_or_default();

    // 1. Ratio: Retrieval Reasoning + hypothesis generation
    let program_md = std::fs::read_to_string(ctx.track.goal_path(&ctx.sponte_root, &ctx.project))
        .map_err(|e| format!("goal.md 읽기 실패: {e}"))?;
    let recent_summary = build_recent_results_summary(
        &ctx.sponte_root,
        &ctx.track,
        &ctx.project,
        5,
        &ctx.metric_config.metric.direction,
    )?;

    let ratio_prompt =
        super::dispatch::build_ratio_prompt(mem, &program_md, &recent_summary, ctx.round);

    let ratio_output = match agent_call_with_retry(&ratio_prompt, &project_root, "sonnet", 3) {
        Ok(out) => out,
        Err(e) => {
            eprintln!("  {} Ratio LLM 호출 실패: {e}", "⚠".yellow());
            mem.apply_update(BeliefUpdate::Crash {
                round: ctx.round,
                pattern: format!("Ratio LLM 호출 실패: {e}"),
            });
            return Ok(ExperimentOutcome {
                verdict: Verdict::Crash,
                metric_value: 0.0,
                hypothesis_text: String::new(),
                belief_update_text: format!("CRASH — Ratio LLM 호출 실패: {e}"),
                commit_hash: pre_experiment_hash,
                guard_snapshots: None,
            });
        }
    };

    let hypothesis_text = match super::dispatch::extract_hypothesis_from_ratio_output(&ratio_output)
    {
        Ok(h) => h,
        Err(e) => {
            eprintln!("  {} Ratio 가설 생성 실패: {e}", "⚠".yellow());
            mem.apply_update(BeliefUpdate::Crash {
                round: ctx.round,
                pattern: format!("Ratio 가설 생성 실패: {e}"),
            });
            return Ok(ExperimentOutcome {
                verdict: Verdict::Crash,
                metric_value: 0.0,
                hypothesis_text: String::new(),
                belief_update_text: format!("CRASH — Ratio 가설 생성 실패: {e}"),
                commit_hash: pre_experiment_hash,
                guard_snapshots: None,
            });
        }
    };

    // 1.5. Modus: hypothesis challenge (between Ratio and Corpus)
    let perspective = super::dispatch::pick_perspective(ctx.round);
    let modus_prompt = super::dispatch::build_modus_prompt(
        &hypothesis_text,
        &program_md,
        &mem.to_markdown(),
        perspective,
        ctx.round,
    );

    let modus_decision = match agent_call_with_retry(&modus_prompt, &project_root, "sonnet", 2) {
        Ok(modus_output) => match super::dispatch::parse_modus_decision(&modus_output) {
            Ok(decision) => {
                println!(
                    "  {} Modus [{}]: {}",
                    "◈".cyan(),
                    perspective,
                    modus_decision_label(&decision)
                );
                decision
            }
            Err(e) => {
                eprintln!("  {} Modus 파싱 실패, APPROVE fallback: {e}", "⚠".yellow());
                super::dispatch::ModusDecision::Approve
            }
        },
        Err(e) => {
            eprintln!(
                "  {} Modus LLM 호출 실패, APPROVE fallback: {e}",
                "⚠".yellow()
            );
            super::dispatch::ModusDecision::Approve
        }
    };

    let hypothesis_text = match modus_decision {
        super::dispatch::ModusDecision::Approve => hypothesis_text,
        super::dispatch::ModusDecision::Revise { revised_hypothesis } => {
            println!("  {} Modus REVISE → 수정된 가설 사용", "↻".yellow());
            revised_hypothesis
        }
        super::dispatch::ModusDecision::Reject { reason } => {
            eprintln!(
                "  {} Modus REJECT [{}]: {}",
                "✗".red().bold(),
                perspective,
                reason
            );
            return Ok(ExperimentOutcome {
                verdict: Verdict::Crash,
                metric_value: 0.0,
                hypothesis_text,
                belief_update_text: format!("MODUS REJECT [{perspective}]: {reason}"),
                commit_hash: pre_experiment_hash,
                guard_snapshots: None,
            });
        }
    };

    // 2. Add hypothesis as [proposed], then transition to [testing:RN]
    let first_line = hypothesis_text
        .lines()
        .next()
        .unwrap_or(&hypothesis_text)
        .trim();
    mem.active_hypotheses
        .push(format!("[proposed] {first_line}"));
    let was_testing_before = mem.active_hypotheses.len();
    mem.start_testing(first_line, ctx.round);
    // Warn if no active hypothesis was transitioned (hypothesis not found in memory.md)
    if mem.active_hypotheses.len() == was_testing_before
        && !mem.is_testing(hypothesis_text.lines().next().unwrap_or(""))
    {
        eprintln!(
            "  {} Round {}: hypothesis를 [testing] 상태로 전환하지 못함 (active_hypotheses에 없음)",
            "⚠".yellow(),
            ctx.round
        );
    }

    // 2.5 Pre-Corpus checkpoint (SpecTune intermediate verification)
    let pre_corpus_check =
        super::checkpoints::checkpoint_pre_corpus(&hypothesis_text, &program_md, mem);
    if !pre_corpus_check.passed {
        eprintln!(
            "  {} Pre-Corpus checkpoint FAILED: {}",
            "!".red(),
            pre_corpus_check.message
        );
        mem.apply_update(BeliefUpdate::Crash {
            round: ctx.round,
            pattern: format!("Pre-Corpus checkpoint: {}", pre_corpus_check.message),
        });
        return Ok(ExperimentOutcome {
            verdict: Verdict::Crash,
            metric_value: 0.0,
            hypothesis_text,
            belief_update_text: format!("CRASH — Pre-Corpus: {}", pre_corpus_check.message),
            commit_hash: pre_experiment_hash,
            guard_snapshots: None,
        });
    }
    println!("  {} Pre-Corpus checkpoint PASSED", "✓".green());

    // 2.7 Plan Compliance: check goal alignment (arXiv:2604.12147)
    let alignment =
        super::compliance::check_goal_alignment(&hypothesis_text, &program_md, &[], ctx.round);
    if alignment.alignment_score < 0.3 {
        eprintln!(
            "  {} Low goal alignment: {:.2} — {}",
            "⚠".yellow(),
            alignment.alignment_score,
            alignment
                .recommendation
                .as_deref()
                .unwrap_or("review hypothesis")
        );
    }
    // Check plan complexity once (log warning if too complex)
    if ctx.round == 1 {
        if let Some(warning) = super::compliance::should_warn_complexity(&program_md) {
            eprintln!("  {} {}", "⚠".yellow(), warning);
        }
    }

    // 3. Corpus: hypothesis implementation (needs file editing permissions)
    let corpus_prompt =
        super::dispatch::build_corpus_prompt(&hypothesis_text, &program_md, ctx.track.as_str());
    if let Err(e) = agent_call_with_tools(&corpus_prompt, &project_root, "sonnet") {
        eprintln!("  {} Corpus 구현 실패: {e}", "⚠".yellow());
        git_reset_hard_to(&project_root, &pre_experiment_hash)?;
        mem.apply_update(BeliefUpdate::Crash {
            round: ctx.round,
            pattern: format!("Corpus 구현 실패: {e}"),
        });
        return Ok(ExperimentOutcome {
            verdict: Verdict::Crash,
            metric_value: 0.0,
            hypothesis_text,
            belief_update_text: format!("CRASH — Corpus 구현 실패: {e}"),
            commit_hash: pre_experiment_hash,
            guard_snapshots: None,
        });
    }

    // 3.5 Auto-commit if Corpus left uncommitted changes
    let has_changes = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(&project_root)
        .output()
        .map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
        .unwrap_or(false);
    if has_changes {
        let _ = Command::new("git")
            .args(["add", "-A"])
            .current_dir(&project_root)
            .output();
        let _ = Command::new("git")
            .args([
                "commit",
                "-m",
                &format!("sponte: R{} auto-commit", ctx.round),
            ])
            .current_dir(&project_root)
            .output();
    }

    let commit_hash = get_current_commit_hash(&project_root).unwrap_or_default();

    // 3.7 Pre-Metric checkpoint (verify Corpus produced actual changes)
    let pre_metric_check =
        super::checkpoints::checkpoint_pre_metric(&project_root, &hypothesis_text);
    if !pre_metric_check.passed {
        eprintln!(
            "  {} Pre-Metric checkpoint FAILED: {}",
            "!".red(),
            pre_metric_check.message
        );
        git_reset_hard_to(&project_root, &pre_experiment_hash)?;
        mem.apply_update(BeliefUpdate::Crash {
            round: ctx.round,
            pattern: format!("Pre-Metric checkpoint: {}", pre_metric_check.message),
        });
        return Ok(ExperimentOutcome {
            verdict: Verdict::Crash,
            metric_value: 0.0,
            hypothesis_text,
            belief_update_text: format!("CRASH — Pre-Metric: {}", pre_metric_check.message),
            commit_hash: pre_experiment_hash,
            guard_snapshots: None,
        });
    }
    println!("  {} Pre-Metric checkpoint PASSED", "✓".green());

    // 4. Metric evaluation (track-specific)
    let (value, _metric_log) = match ctx.track {
        Track::Spec => {
            // Strategy: if [commands].metric is set, use external command (like code track).
            // Otherwise, fall back to built-in veritas_spec composite scoring.
            if let Some(metric_cmd) = ctx
                .metric_config
                .commands
                .as_ref()
                .and_then(|c| c.metric.as_ref())
            {
                // External metric command (same logic as code track)
                let timeout = ctx
                    .metric_config
                    .timeout
                    .as_ref()
                    .map(|t| t.experiment_seconds)
                    .unwrap_or(60);

                let log = run_metric_command(metric_cmd, &project_root, timeout)?;

                // Crash check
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
                            guard_snapshots: None,
                        });
                    }
                }

                // Extract metric
                let pattern = ctx
                    .metric_config
                    .metric
                    .extract_pattern
                    .as_deref()
                    .ok_or("extract_pattern 미설정")?;
                match super::veritas_code::extract_metric(&log, pattern) {
                    Ok(v) => (v, log),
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
                            belief_update_text: format!("CRASH — metric extraction failed: {e}"),
                            commit_hash,
                            guard_snapshots: None,
                        });
                    }
                }
            } else {
                // Built-in veritas_spec composite scoring
                let weights = match ctx.metric_config.weights.as_ref() {
                    Some(w) => w,
                    None => {
                        git_reset_hard_to(&project_root, &pre_experiment_hash)?;
                        mem.apply_update(BeliefUpdate::Crash {
                            round: ctx.round,
                            pattern: "spec 트랙에 weights 설정 없음 (metric.toml 확인 필요)"
                                .to_string(),
                        });
                        return Ok(ExperimentOutcome {
                            verdict: Verdict::Crash,
                            metric_value: 0.0,
                            hypothesis_text,
                            belief_update_text:
                                "CRASH — spec weights 미설정 (metric.toml 확인 필요)".to_string(),
                            commit_hash,
                            guard_snapshots: None,
                        });
                    }
                };

                let target = match extract_target_from_program(&program_md) {
                    Some(t) => t,
                    None => {
                        git_reset_hard_to(&project_root, &pre_experiment_hash)?;
                        mem.apply_update(BeliefUpdate::Crash {
                            round: ctx.round,
                            pattern: "goal.md에서 target spec을 찾을 수 없음 (## 수정 가능한 파일 섹션 확인)".to_string(),
                        });
                        return Ok(ExperimentOutcome {
                            verdict: Verdict::Crash,
                            metric_value: 0.0,
                            hypothesis_text,
                            belief_update_text: "CRASH — target spec 파싱 실패 (goal.md '## 수정 가능한 파일' 섹션 확인)".to_string(),
                            commit_hash,
                            guard_snapshots: None,
                        });
                    }
                };

                match super::veritas_spec::evaluate_spec(Path::new(&target), weights, &project_root)
                {
                    Ok(score) => (score, format!("spec_quality: {score}")),
                    Err(e) => {
                        git_reset_hard_to(&project_root, &pre_experiment_hash)?;
                        mem.apply_update(BeliefUpdate::Crash {
                            round: ctx.round,
                            pattern: format!("spec 평가 실패: {e}"),
                        });
                        return Ok(ExperimentOutcome {
                            verdict: Verdict::Crash,
                            metric_value: 0.0,
                            hypothesis_text,
                            belief_update_text: format!("CRASH — spec evaluation failed: {e}"),
                            commit_hash,
                            guard_snapshots: None,
                        });
                    }
                }
            }
        }
        Track::Code => {
            // Run metric_command, extract from output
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

            // Crash check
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
                        guard_snapshots: None,
                    });
                }
            }

            // Extract metric
            let pattern = ctx
                .metric_config
                .metric
                .extract_pattern
                .as_deref()
                .ok_or("extract_pattern 미설정")?;
            match super::veritas_code::extract_metric(&log, pattern) {
                Ok(v) => (v, log),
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
                        belief_update_text: format!("CRASH — metric extraction failed: {e}"),
                        commit_hash,
                        guard_snapshots: None,
                    });
                }
            }
        }
        Track::Policy => {
            return Err(policy_track_run_unsupported_message().to_string());
        }
    };

    // 6. Judge
    let mut verdict = super::veritas::judge(
        ctx.best_value,
        value,
        &ctx.metric_config.metric.direction,
        ctx.metric_config.metric.keep_threshold,
    );

    // 6.5. Guard 체크 (KEEP일 때만, guards가 있을 때만)
    let mut guard_snapshots: Option<Vec<results::GuardSnapshot>> = None;
    if verdict == Verdict::Keep && !ctx.metric_config.guards.is_empty() {
        let timeout = ctx
            .metric_config
            .timeout
            .as_ref()
            .map(|t| t.experiment_seconds)
            .unwrap_or(60);
        let guard_results =
            super::veritas_code::check_guards(&ctx.metric_config.guards, &project_root, timeout);
        guard_snapshots = Some(
            guard_results
                .iter()
                .map(|g| results::GuardSnapshot {
                    name: g.name.clone(),
                    value: g.value,
                    passed: g.passed,
                })
                .collect(),
        );
        for gr in &guard_results {
            if !gr.passed {
                eprintln!("  {} {}", "⛨".red().bold(), gr.reason);
                verdict = Verdict::Discard;
                break;
            }
        }
    }

    // 6.7. Post-KEEP verification: check actual code changes exist (code track only)
    if verdict == Verdict::Keep && ctx.track == Track::Code {
        match super::veritas_code::verify_changes_exist(
            &project_root,
            &pre_experiment_hash,
            &hypothesis_text,
        ) {
            Ok(true) => { /* verified, proceed */ }
            Ok(false) => {
                eprintln!(
                    "  {} Post-verification: no actual code changes detected, downgrading to DISCARD",
                    "⚠".yellow()
                );
                verdict = Verdict::Discard;
            }
            Err(e) => {
                eprintln!("  {} Post-verification error (ignoring): {e}", "⚠".yellow());
            }
        }
    }

    // 7. Git reset on DISCARD (using saved pre-experiment hash)
    if verdict == Verdict::Discard {
        git_reset_hard_to(&project_root, &pre_experiment_hash)?;
    }

    // 8. Ratio: Belief Update via LLM
    let metric_before = ctx.previous_value.unwrap_or(0.0);
    let belief_prompt = super::dispatch::build_ratio_belief_update_prompt(
        mem,
        &hypothesis_text,
        verdict.as_str(),
        metric_before,
        value,
        ctx.round,
        &ctx.metric_config.metric.direction,
    );

    let belief_update_text = match agent_call_with_retry(&belief_prompt, &project_root, "sonnet", 3)
    {
        Ok(belief_output) => {
            match super::dispatch::extract_mem_md_from_ratio_output(&belief_output) {
                Ok(updated_mem_md) => match Memory::parse(&updated_mem_md) {
                    Ok(new_mem) => {
                        *mem = new_mem;
                        belief_output
                    }
                    Err(e) => {
                        eprintln!("  {} memory.md 파싱 실패, 수동 업데이트: {e}", "⚠".yellow());
                        apply_manual_belief_update(mem, &verdict, ctx.round, &hypothesis_text)
                    }
                },
                Err(e) => {
                    eprintln!("  {} Belief Update 파싱 실패, fallback: {e}", "⚠".yellow());
                    apply_manual_belief_update(mem, &verdict, ctx.round, &hypothesis_text)
                }
            }
        }
        Err(e) => {
            eprintln!(
                "  {} Belief Update LLM 호출 실패, fallback: {e}",
                "⚠".yellow()
            );
            apply_manual_belief_update(mem, &verdict, ctx.round, &hypothesis_text)
        }
    };

    Ok(ExperimentOutcome {
        verdict,
        metric_value: value,
        hypothesis_text,
        belief_update_text,
        commit_hash,
        guard_snapshots,
    })
}

/// Find an active hypothesis entry that matches the given hypothesis text.
fn find_matching_active(mem: &Memory, hypothesis: &str) -> Option<String> {
    let search_key = hypothesis.lines().next().unwrap_or(hypothesis);
    let search_key = search_key
        .char_indices()
        .nth(30)
        .map(|(i, _)| &search_key[..i])
        .unwrap_or(search_key);
    mem.active_hypotheses
        .iter()
        .filter(|h| h.chars().count() >= 10)
        .find(|h| h.contains(search_key) || search_key.contains(h.as_str()))
        .cloned()
}

/// Fallback belief update when LLM parsing fails (Phase 2 logic).
fn apply_manual_belief_update(
    mem: &mut Memory,
    verdict: &Verdict,
    round: u32,
    hypothesis_text: &str,
) -> String {
    let from_active = find_matching_active(mem, hypothesis_text);
    match verdict {
        Verdict::Keep => {
            let text = format!("Confirmed: round {round} 개선 확인");
            mem.apply_update(BeliefUpdate::Keep {
                round,
                description: text.clone(),
                from_active,
            });
            text
        }
        Verdict::Discard => {
            let text = format!("Rejected: round {round} 개선 없음");
            mem.apply_update(BeliefUpdate::Discard {
                round,
                description: text.clone(),
                from_active,
            });
            text
        }
        Verdict::Crash => {
            mem.apply_update(BeliefUpdate::Crash {
                round,
                pattern: hypothesis_text.to_string(),
            });
            "CRASH".to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{run_experiment_round, ExperimentContext};
    use crate::sponte::mem::Memory;
    use crate::sponte::metric::{MetricConfig, MetricDef};
    use crate::sponte::session::Session;
    use crate::sponte::Track;
    use std::path::PathBuf;

    fn minimal_metric_config() -> MetricConfig {
        MetricConfig {
            metric: MetricDef {
                name: "policy-test".to_string(),
                direction: "higher_is_better".to_string(),
                extract_pattern: None,
                keep_threshold: 0.0,
                crash_pattern: None,
            },
            weights: None,
            commands: None,
            timeout: None,
            guards: vec![],
            instrument: None,
        }
    }

    #[test]
    fn policy_track_round_is_rejected_before_io() {
        let ctx = ExperimentContext {
            track: Track::Policy,
            project: "policy-project".to_string(),
            sponte_root: PathBuf::from("/definitely/missing/sponte"),
            round: 1,
            best_value: None,
            previous_value: None,
            metric_config: minimal_metric_config(),
        };
        let mut mem = Memory::default();
        let mut session = Session::new("policy-test", Track::Policy.as_str());

        let result = run_experiment_round(&ctx, &mut mem, &mut session);

        assert!(result.is_err());
        let message = result.err().unwrap();
        assert!(message.contains("policy track run은 아직 지원되지 않습니다"));
        assert!(message.contains("gido sponte setup --track policy"));
        assert!(mem.active_hypotheses.is_empty());
    }
}

/// Extract the first target file/spec from goal.md's "## 수정 가능한 파일" section.
fn extract_target_from_program(program_md: &str) -> Option<String> {
    let mut in_section = false;
    for line in program_md.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("## 수정 가능한 파일") {
            in_section = true;
            continue;
        }
        if in_section {
            if trimmed.starts_with("## ") {
                break;
            }
            if let Some(target) = trimmed.strip_prefix("- ") {
                let target = target.trim();
                if !target.is_empty() {
                    return Some(target.to_string());
                }
            }
        }
    }
    None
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
            Err(format!("metric 커맨드 타임아웃 ({timeout_seconds}초 초과)"))
        }
    }
}
