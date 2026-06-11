use colored::Colorize;
use std::path::{Path, PathBuf};

use super::mem::{BeliefUpdate, Memory};
use super::memvid_beliefs::SponteStore;
use super::metric::MetricConfig;
use super::orchestrator;
use super::queue::{Queue, WorkerResult, WorkerTask};
use super::results;
use super::session::{ExperimentRecord, Session};
use super::veritas::Verdict;
use super::worktree::WorktreeManager;
use super::Track;

pub struct ParallelConfig {
    pub track: Track,
    pub project: String,
    pub num_workers: u32,
    pub max_rounds: u32,
    pub strategy: bool,
    pub timeout_secs: u64,
}

/// PID-file based process lock (flock unreliable on WSL 9P).
pub struct ProcessLock {
    path: PathBuf,
}

impl ProcessLock {
    pub fn acquire(lock_path: &Path) -> Result<Self, String> {
        if let Some(parent) = lock_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        match std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(lock_path)
        {
            Ok(mut f) => {
                use std::io::Write;
                write!(f, "{}", std::process::id()).ok();
                Ok(Self {
                    path: lock_path.to_path_buf(),
                })
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                // Check if stale
                if let Ok(content) = std::fs::read_to_string(lock_path) {
                    if let Ok(pid) = content.trim().parse::<u32>() {
                        let pid_exists = if Path::new("/proc").exists() {
                            Path::new(&format!("/proc/{pid}")).exists()
                        } else {
                            // macOS: use kill(pid, 0) to check if process exists
                            unsafe { libc::kill(pid as i32, 0) == 0 }
                        };
                        if pid_exists {
                            return Err(format!(
                                "이미 실행 중인 sponte 프로세스가 있습니다 (PID: {pid})"
                            ));
                        }
                    }
                }
                // Stale — remove and retry once
                std::fs::remove_file(lock_path).ok();
                let mut f = std::fs::OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(lock_path)
                    .map_err(|e| format!("Lock acquire after stale cleanup failed: {e}"))?;
                use std::io::Write;
                write!(f, "{}", std::process::id()).ok();
                Ok(Self {
                    path: lock_path.to_path_buf(),
                })
            }
            Err(e) => Err(format!("Lock acquire failed: {e}")),
        }
    }
}

impl Drop for ProcessLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Generate N distinct hypotheses by calling Ratio LLM once.
/// Parses output by splitting on `## Hypothesis {n}` markers.
fn generate_hypotheses(
    n: u32,
    mem: &Memory,
    program_md: &str,
    recent_results: &str,
    round: u32,
    project_root: &Path,
) -> Result<Vec<String>, String> {
    // Build a modified prompt requesting N hypotheses
    let base_prompt = super::dispatch::build_ratio_prompt(mem, program_md, recent_results, round);

    let parallel_addendum = format!(
        "\n\n---\n\
        **PARALLEL MODE**: Generate {n} distinct hypotheses.\n\
        Format each as:\n\
        ## Hypothesis 1\n\
        (content)\n\
        ## Hypothesis 2\n\
        (content)\n\
        ...\n\
        Make each hypothesis independent and try different approaches.\n"
    );

    let prompt = format!("{base_prompt}{parallel_addendum}");

    let output = orchestrator::agent_call_with_retry(&prompt, project_root, "claude-haiku-4-5", 3)?;

    // Parse hypotheses by splitting on ## Hypothesis {n} markers
    let mut hypotheses: Vec<String> = Vec::new();
    let mut current_hypothesis: Option<String> = None;
    let mut current_content = String::new();

    for line in output.lines() {
        let trimmed = line.trim();
        // Check if this is a hypothesis header
        let is_header = (1..=(n + 2)).any(|i| trimmed == format!("## Hypothesis {i}"));
        if is_header {
            if let Some(_h) = current_hypothesis.take() {
                let content = current_content.trim().to_string();
                if !content.is_empty() {
                    hypotheses.push(content);
                }
                current_content = String::new();
            }
            current_hypothesis = Some(trimmed.to_string());
        } else if current_hypothesis.is_some() {
            current_content.push_str(line);
            current_content.push('\n');
        }
    }
    // Push last hypothesis
    if current_hypothesis.is_some() {
        let content = current_content.trim().to_string();
        if !content.is_empty() {
            hypotheses.push(content);
        }
    }

    // If parsing failed or not enough hypotheses, fall back to single hypothesis repeated/truncated
    if hypotheses.is_empty() {
        // Use the full output as a single hypothesis, replicate for all workers
        let fallback = output.trim().to_string();
        for _ in 0..n {
            hypotheses.push(fallback.clone());
        }
    } else {
        // Pad with copies of last if fewer than N were parsed
        while hypotheses.len() < n as usize {
            let last = hypotheses.last().cloned().unwrap_or_default();
            hypotheses.push(last);
        }
        // Truncate if somehow more than N
        hypotheses.truncate(n as usize);
    }

    Ok(hypotheses)
}

/// Apply a belief update to Memory based on a WorkerResult.
fn apply_belief_from_result(mem: &mut Memory, result: &WorkerResult, round: u32) {
    match result.verdict.as_str() {
        "KEEP" => mem.apply_update(BeliefUpdate::Keep {
            round,
            description: format!(
                "Worker {} confirmed: metric={:.4}",
                result.worker_id, result.metric_value
            ),
            from_active: None,
        }),
        "DISCARD" => mem.apply_update(BeliefUpdate::Discard {
            round,
            description: format!(
                "Worker {} rejected: metric={:.4}",
                result.worker_id, result.metric_value
            ),
            from_active: None,
        }),
        _ => mem.apply_update(BeliefUpdate::Crash {
            round,
            pattern: result
                .error
                .clone()
                .unwrap_or_else(|| "unknown crash".to_string()),
        }),
    }
}

/// Cherry-pick changes from a worktree to the main project root.
/// Uses: `git -C {worktree_path} diff {pre_hash}..HEAD | git -C {project_root} apply`
fn cherry_pick_from_worktree(
    worktree_path: &Path,
    pre_hash: &str,
    project_root: &Path,
) -> Result<(), String> {
    use std::process::{Command, Stdio};

    // Get the diff from the worktree
    let wt_str = worktree_path
        .to_str()
        .ok_or_else(|| format!("Non-UTF-8 path: {:?}", worktree_path))?;
    let diff_output = Command::new("git")
        .args(["-C", wt_str, "diff", "--binary", pre_hash])
        .output()
        .map_err(|e| format!("git diff 실패: {e}"))?;

    if !diff_output.status.success() {
        return Err(format!(
            "git diff failed: {}",
            String::from_utf8_lossy(&diff_output.stderr)
        ));
    }

    if diff_output.stdout.is_empty() {
        return Ok(()); // Nothing to apply
    }

    // Apply the diff to the project root
    let pr_str = project_root
        .to_str()
        .ok_or_else(|| format!("Non-UTF-8 path: {:?}", project_root))?;
    let mut apply_proc = Command::new("git")
        .args(["-C", pr_str, "apply", "--whitespace=nowarn"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("git apply 스폰 실패: {e}"))?;

    if let Some(stdin) = apply_proc.stdin.take() {
        use std::io::Write;
        let mut stdin = stdin;
        stdin
            .write_all(&diff_output.stdout)
            .map_err(|e| format!("git apply stdin 쓰기 실패: {e}"))?;
    }

    let apply_out = apply_proc
        .wait_with_output()
        .map_err(|e| format!("git apply 대기 실패: {e}"))?;

    if !apply_out.status.success() {
        return Err(format!(
            "git apply 실패: {}",
            String::from_utf8_lossy(&apply_out.stderr)
        ));
    }

    Ok(())
}

/// Pick the best result from a set of results based on metric direction.
fn pick_best_result<'a>(results: &'a [WorkerResult], direction: &str) -> Option<&'a WorkerResult> {
    let keep_results: Vec<&WorkerResult> = results
        .iter()
        .filter(|r| r.verdict.as_str() == "KEEP")
        .collect();

    if keep_results.is_empty() {
        return None;
    }

    match direction {
        "higher_is_better" => keep_results
            .iter()
            .copied()
            .max_by(|a, b| a.metric_value.total_cmp(&b.metric_value)),
        _ => keep_results
            .iter()
            .copied()
            .min_by(|a, b| a.metric_value.total_cmp(&b.metric_value)),
    }
}

fn cleanup_created_worktrees(wt_manager: &WorktreeManager, created_count: u32) -> Vec<String> {
    let mut cleanup_errors = Vec::new();

    for worker_id in 0..created_count {
        if let Err(error) = wt_manager.remove(worker_id) {
            cleanup_errors.push(format!("w{worker_id}: {error}"));
        }
    }

    cleanup_errors
}

fn format_worktree_creation_error(
    worker_id: u32,
    error: &str,
    cleanup_errors: &[String],
) -> String {
    let mut message = format!("워크트리 w{worker_id} 생성 실패: {error}");
    if !cleanup_errors.is_empty() {
        message.push_str(&format!(
            " (이미 생성된 worktree 정리 실패: {})",
            cleanup_errors.join("; ")
        ));
    }
    message
}

/// Spawn a worker process via background process (no pane spawner dependency).
fn spawn_worker_background(
    worker_id: u32,
    track: Track,
    project: &str,
) -> Result<std::process::Child, String> {
    std::process::Command::new("gido")
        .args([
            "sponte",
            "worker",
            "--id",
            &worker_id.to_string(),
            "--track",
            track.as_str(),
            "--project",
            project,
        ])
        .spawn()
        .map_err(|e| format!("워커 {worker_id} 스폰 실패: {e}"))
}

/// RAII guard that kills worker processes on drop (including panics).
struct WorkerGuard(Vec<std::process::Child>);

impl Drop for WorkerGuard {
    fn drop(&mut self) {
        for child in &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Run the parallel orchestrator: N workers, M rounds.
pub fn run_parallel(config: ParallelConfig) -> Result<(), String> {
    let sponte_root = crate::gido_paths::gido_dir().join("sponte");
    let project_root = crate::gido_paths::project_root();

    // Acquire process lock
    let lock_path = config.track.lock_path(&sponte_root, &config.project);
    let _lock = ProcessLock::acquire(&lock_path)?;

    println!(
        "\n{} sponte parallel --track {} --project {} --workers {}",
        "▶".cyan().bold(),
        config.track.as_str().green(),
        config.project.yellow(),
        config.num_workers.to_string().yellow()
    );

    // Load metric config
    let metric_path = config.track.metric_path(&sponte_root, &config.project);
    let metric_config = MetricConfig::load(&metric_path)?;

    println!(
        "  {} 메트릭: {}",
        "◆".blue(),
        metric_config.metric.name.yellow()
    );

    // Create worktrees
    let worktrees_dir = config.track.worktrees_dir(&sponte_root, &config.project);
    let wt_manager = WorktreeManager::new(&project_root, &worktrees_dir);

    let mut worktree_paths: Vec<PathBuf> = Vec::new();
    for id in 0..config.num_workers {
        match wt_manager.create(id) {
            Ok(info) => {
                println!("  {} 워크트리 w{id} 생성: {:?}", "⊕".green(), info.path);
                worktree_paths.push(info.path);
            }
            Err(e) => {
                eprintln!("  {} 워크트리 w{id} 생성 실패: {e}", "⚠".yellow());
                let cleanup_errors = cleanup_created_worktrees(&wt_manager, id);
                return Err(format_worktree_creation_error(id, &e, &cleanup_errors));
            }
        }
    }

    // Create queue
    let queue_dir = config.track.queue_dir(&sponte_root, &config.project);
    let queue = Queue::new(&queue_dir)?;

    // Spawn worker processes (WorkerGuard ensures cleanup on panic)
    let mut worker_guard = WorkerGuard(Vec::new());
    for id in 0..config.num_workers {
        match spawn_worker_background(id, config.track, &config.project) {
            Ok(child) => {
                println!("  {} 워커 {id} 시작 (PID: {})", "↑".cyan(), child.id());
                worker_guard.0.push(child);
            }
            Err(e) => {
                eprintln!("  {} 워커 {id} 시작 실패: {e}", "⚠".yellow());
            }
        }
    }

    // Optionally also log which pane spawner is available (informational)
    {
        let spawner = super::pane_spawn::detect_spawner();
        println!("  {} 패널 스포너: {}", "◈".blue(), spawner.name());
    }

    // Load or create Memory and Session
    let store_path = crate::gido_paths::sponte_memvid(config.track.as_str())
        .map_err(|e| format!("sponte_memvid path failed: {e}"))?;
    let store = SponteStore::open_or_create(store_path)?;
    let mut mem = store.load()?;

    let session_path = config.track.session_path(&sponte_root, &config.project);
    let mut session = if session_path.exists() {
        Session::load(&session_path)?
    } else {
        Session::new(&metric_config.metric.name, config.track.as_str())
    };

    let start_round = (session.experiments.len() as u32) + 1;
    let mut round = start_round;
    let mut best_value = session.best_score;

    // Load goal.md
    let goal_path = config.track.goal_path(&sponte_root, &config.project);
    let program_md = std::fs::read_to_string(&goal_path).unwrap_or_default();

    let worker_ids: Vec<u32> = (0..config.num_workers).collect();

    // Main loop
    loop {
        if round >= start_round + config.max_rounds {
            break;
        }

        println!(
            "\n{} Round {round} (parallel × {})",
            "━".repeat(40).dimmed(),
            config.num_workers
        );

        // Get current commit hash before any changes
        let pre_hash = orchestrator::get_current_commit_hash(&project_root)
            .unwrap_or_else(|_| "HEAD".to_string());

        // Build recent results summary
        let recent_results = orchestrator::build_recent_results_summary(
            &sponte_root,
            &config.track,
            &config.project,
            10,
            &metric_config.metric.direction,
        )
        .unwrap_or_else(|_| "(이전 실험 결과 없음)".to_string());

        // Generate N hypotheses
        let hypotheses = match generate_hypotheses(
            config.num_workers,
            &mem,
            &program_md,
            &recent_results,
            round,
            &project_root,
        ) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("  {} 가설 생성 실패: {e}", "⚠".yellow());
                break;
            }
        };

        // Submit tasks to queue
        for (idx, hypothesis) in hypotheses.iter().enumerate() {
            let worker_id = idx as u32;
            let wt_path = worktree_paths
                .get(idx)
                .cloned()
                .unwrap_or_else(|| worktrees_dir.join(format!("w{worker_id}")));

            let task = WorkerTask {
                worker_id,
                round,
                hypothesis: hypothesis.clone(),
                worktree_path: wt_path,
                metric_config_path: metric_path.clone(),
                goal_md: program_md.clone(),
                pre_commit_hash: pre_hash.clone(),
                best_value,
                previous_value: session.experiments.last().map(|e| e.score_after),
            };

            if let Err(e) = queue.submit_task(&task) {
                eprintln!("  {} 태스크 w{worker_id} 제출 실패: {e}", "⚠".yellow());
            }
        }

        println!(
            "  {} {} 워커에 태스크 제출됨, 결과 대기 중...",
            "⌛".yellow(),
            config.num_workers
        );

        // Collect results
        let worker_results = queue.collect_results(&worker_ids, config.timeout_secs)?;

        if worker_results.is_empty() {
            eprintln!("  {} 타임아웃: 결과 없음", "⚠".yellow());
            round += 1;
            continue;
        }

        println!("  {} {} 결과 수신됨", "✓".green(), worker_results.len());

        // Apply belief updates for all results
        for result in &worker_results {
            apply_belief_from_result(&mut mem, result, round);

            let verdict_icon = match result.verdict.as_str() {
                "KEEP" => "✓".green().to_string(),
                "DISCARD" => "✗".yellow().to_string(),
                _ => "✗".red().to_string(),
            };
            println!(
                "    w{}: {} (metric={:.4})",
                result.worker_id, verdict_icon, result.metric_value
            );
        }

        // Capture best_value before this round's updates for ExperimentRecord
        let best_value_before_round = best_value;

        // Pick best KEEP result and cherry-pick to main
        if let Some(best_result) =
            pick_best_result(&worker_results, &metric_config.metric.direction)
        {
            println!(
                "  {} 최선 결과 w{} 적용 중 (metric={:.4})",
                "◆".blue(),
                best_result.worker_id,
                best_result.metric_value
            );

            let wt_path = worktree_paths
                .get(best_result.worker_id as usize)
                .cloned()
                .unwrap_or_else(|| worktrees_dir.join(format!("w{}", best_result.worker_id)));

            match cherry_pick_from_worktree(&wt_path, &pre_hash, &project_root) {
                Ok(_) => {
                    println!("  {} 변경사항 적용 완료", "✓".green());
                    best_value = Some(best_result.metric_value);
                }
                Err(e) => {
                    eprintln!("  {} cherry-pick 실패: {e}", "⚠".yellow());
                }
            }
        }

        // Reset all worktrees to current HEAD
        let current_head = orchestrator::get_current_commit_hash(&project_root)
            .unwrap_or_else(|_| "HEAD".to_string());
        for (idx, wt_path) in worktree_paths.iter().enumerate() {
            if let Err(e) = orchestrator::git_reset_hard_to(wt_path, &current_head) {
                eprintln!("  {} 워크트리 w{idx} 리셋 실패: {e}", "⚠".yellow());
            }
        }

        // Build aggregate session records and save
        for result in &worker_results {
            let record = ExperimentRecord {
                id: format!("R{round}W{}", result.worker_id),
                score_before: best_value_before_round,
                score_after: result.metric_value,
                status: result.verdict.clone(),
                description: format!("Round {round} Worker {}", result.worker_id),
                retrieval_reasoning: result.hypothesis.clone(),
                belief_update: result.belief_update_text.clone(),
                research_bottleneck: None,
                research_sources: vec![],
                research_duration_ms: None,
                lines_added: 0,
                lines_removed: 0,
            };
            session.append_experiment(record);

            // Append to experiments.jsonl
            let verdict = match result.verdict.as_str() {
                "KEEP" => Verdict::Keep,
                "DISCARD" => Verdict::Discard,
                _ => Verdict::Crash,
            };
            let exp_result = results::ExperimentResult {
                experiment_id: format!("R{round}W{}", result.worker_id),
                track: config.track.as_str().to_string(),
                timestamp: chrono::Local::now().to_rfc3339(),
                description: format!("Round {round} Worker {}", result.worker_id),
                metric_value: result.metric_value,
                status: verdict,
                commit_hash: result.commit_hash.clone(),
                reasoning_quality: 0.0,
                wasted_attempts: 0,
                belief_changes: 0,
                changes: None,
                guard_results: None,
                checkpoint_results: None,
            };
            if let Err(e) = results::append_result(
                &config.track.experiments_path(&sponte_root, &config.project),
                &exp_result,
            ) {
                eprintln!("  {} 결과 저장 실패: {e}", "⚠".yellow());
            }
        }

        // Save memory and session
        if let Err(e) = store.save(&mem) {
            eprintln!("  {} memory 저장 실패: {e}", "⚠".yellow());
        }
        if let Err(e) = session.save(&session_path) {
            eprintln!("  {} session.md 저장 실패: {e}", "⚠".yellow());
        }

        // Cleanup queue files
        if let Err(e) = queue.cleanup() {
            eprintln!("  {} 큐 정리 실패: {e}", "⚠".yellow());
        }

        round += 1;
    }

    // Shutdown: kill worker processes (WorkerGuard drop handles kill+wait)
    println!("\n{} 워커 종료 중...", "■".green().bold());
    drop(worker_guard);

    // Remove worktrees
    let wt_mgr = WorktreeManager::new(&project_root, &worktrees_dir);
    for id in 0..config.num_workers {
        if let Err(e) = wt_mgr.remove(id) {
            eprintln!("  {} 워크트리 w{id} 제거 실패: {e}", "⚠".yellow());
        }
    }

    println!(
        "{} parallel 완료. 최고 값: {:?}",
        "■".green().bold(),
        best_value
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::format_worktree_creation_error;

    #[test]
    fn worktree_creation_error_includes_cleanup_failures() {
        let message = format_worktree_creation_error(
            2,
            "git worktree add failed",
            &[
                "w0: remove failed".to_string(),
                "w1: branch busy".to_string(),
            ],
        );

        assert!(message.contains("워크트리 w2 생성 실패"));
        assert!(message.contains("git worktree add failed"));
        assert!(message.contains("w0: remove failed"));
        assert!(message.contains("w1: branch busy"));
    }

    #[test]
    fn worktree_creation_error_omits_cleanup_section_when_cleanup_succeeds() {
        let message = format_worktree_creation_error(1, "permission denied", &[]);

        assert_eq!(message, "워크트리 w1 생성 실패: permission denied");
    }
}
