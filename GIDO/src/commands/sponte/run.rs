use colored::Colorize;
use gido::gido_paths;
use gido::sponte::dispatch;
use gido::sponte::efficiency;
use gido::sponte::memvid_beliefs::SponteStore;
use gido::sponte::metric::MetricConfig;
use gido::sponte::orchestrator::{self, ExperimentContext};
use gido::sponte::parallel::ParallelConfig;
use gido::sponte::results;
use gido::sponte::session::{ExperimentRecord, Session};
use gido::sponte::veritas;
use gido::sponte::Track;

/// Quick start 인라인 인자.
pub struct QuickStartArgs {
    pub goal: Option<String>,
    pub command: Option<String>,
    pub pattern: Option<String>,
    pub direction: Option<String>,
    pub targets: Option<String>,
}

pub fn handle_run(
    track: Track,
    project: &str,
    rounds: Option<u32>,
    strategy: bool,
    workers: u32,
    quick: QuickStartArgs,
) -> Result<(), String> {
    if track == Track::Policy {
        return Err(
            "policy track run은 아직 지원되지 않습니다. 현재는 `gido sponte setup --track policy --project <name>`까지만 지원합니다"
                .to_string(),
        );
    }

    let sponte_root = gido_paths::gido_dir().join("sponte");
    let metric_path = track.metric_path(&sponte_root, project);

    // Dispatch to parallel orchestrator when workers > 1
    if workers > 1 {
        return gido::sponte::parallel::run_parallel(ParallelConfig {
            track,
            project: project.to_string(),
            num_workers: workers,
            max_rounds: rounds.unwrap_or(u32::MAX),
            strategy,
            timeout_secs: 120,
        });
    }

    // Quick start: setup 파일 없으면 인라인 인자로 자동 생성
    if !metric_path.exists() {
        let cmd = quick.command.ok_or(
            "setup이 필요합니다. `gido sponte setup --track code --project <name>`를 실행하거나 --command 플래그를 지정하세요",
        )?;
        let pat = quick.pattern.unwrap_or_else(|| r"(\d+\.?\d*)".to_string());
        let dir = quick.direction.unwrap_or_else(|| "higher_is_better".to_string());
        let tgt: Vec<String> = quick
            .targets
            .map(|t| {
                t.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_else(|| vec!["src/".to_string()]);

        println!(
            "  {} Quick Start: setup 자동 생성",
            "⚡".yellow().bold()
        );
        gido::sponte::scaffold::quick_scaffold(
            &sponte_root,
            project,
            &cmd,
            &pat,
            &dir,
            &tgt,
        )?;
    }

    let config = MetricConfig::load(&track.metric_path(&sponte_root, project))?;

    println!(
        "\n{} sponte run --track {} --project {} (메트릭: {})",
        "▶".cyan().bold(),
        track.as_str().green(),
        project.yellow(),
        config.metric.name.yellow()
    );

    let max_rounds = rounds.unwrap_or(u32::MAX);

    // Parse strategy_interval from program.md (default 30)
    let strategy_interval = parse_strategy_interval(&sponte_root, &track, project);

    // Load or create mem.md via SponteStore
    let sponte_store_path = gido_paths::sponte_memvid(track.as_str())
        .map_err(|e| e.to_string())?;
    let sponte_store = SponteStore::open_or_create(sponte_store_path)?;
    let mut mem = sponte_store.load().unwrap_or_default();

    // Load or create session.md
    let session_path = track.session_path(&sponte_root, project);
    let mut session = if session_path.exists() {
        Session::load(&session_path)?
    } else {
        Session::new(&config.metric.name, track.as_str())
    };

    // Determine starting round from session experiments
    let start_round = (session.experiments.len() as u32) + 1;
    let mut round = start_round;
    let mut best_value = session.best_score;
    let mut previous_value: Option<f64> = session.experiments.last().map(|e| e.score_after);

    loop {
        if round >= start_round + max_rounds {
            if max_rounds < u32::MAX {
                // Force conclusion step
                println!(
                    "\n{} Round limit reached. Running force conclusion...",
                    "◆".blue().bold()
                );
                let program_md = std::fs::read_to_string(
                    track.goal_path(&sponte_root, project),
                )
                .unwrap_or_default();
                let prompt =
                    dispatch::build_force_output_prompt(&mem, &program_md, max_rounds);
                let project_root = gido_paths::project_root();
                match orchestrator::agent_call_with_retry(&prompt, &project_root, "sonnet", 2)
                {
                    Ok(conclusion) => {
                        println!("\n{conclusion}");
                        // Append conclusion to session log
                        let record = ExperimentRecord {
                            id: "FORCE_CONCLUSION".to_string(),
                            score_before: previous_value.or(best_value),
                            score_after: best_value.unwrap_or(0.0),
                            status: "force_conclusion".to_string(),
                            description: format!(
                                "Force conclusion after {} rounds",
                                max_rounds
                            ),
                            retrieval_reasoning: String::new(),
                            belief_update: conclusion,
                            research_bottleneck: None,
                            research_sources: vec![],
                            research_duration_ms: None,
                            lines_added: 0,
                            lines_removed: 0,
                        };
                        session.append_experiment(record);
                        session.save(&session_path).ok();
                    }
                    Err(e) => {
                        eprintln!("  {} Force conclusion failed: {e}", "⚠".yellow());
                    }
                }
            }
            break;
        }

        println!("\n{} Round {round}", "━".repeat(40).dimmed());

        let ctx = ExperimentContext {
            track,
            project: project.to_string(),
            sponte_root: sponte_root.clone(),
            round,
            best_value,
            previous_value,
            metric_config: MetricConfig::load(&track.metric_path(&sponte_root, project))?,
        };

        let outcome = orchestrator::run_experiment_round(&ctx, &mut mem, &mut session)?;

        // Print verdict
        match outcome.verdict {
            veritas::Verdict::Keep => {
                println!(
                    "  {} KEEP ({} → {})",
                    "✓".green().bold(),
                    best_value
                        .map(|v| format!("{v}"))
                        .unwrap_or_else(|| "baseline".to_string()),
                    outcome.metric_value
                );
                best_value = Some(outcome.metric_value);
            }
            veritas::Verdict::Discard => {
                println!(
                    "  {} DISCARD ({} → {})",
                    "✗".yellow().bold(),
                    best_value
                        .map(|v| format!("{v}"))
                        .unwrap_or_else(|| "-".to_string()),
                    outcome.metric_value
                );
            }
            veritas::Verdict::Crash => {
                println!("  {} CRASH", "✗".red().bold());
            }
        }

        // Compute efficiency metrics
        let rq = efficiency::reasoning_quality(&outcome.hypothesis_text, &mem);
        let recent_descriptions: Vec<String> = session
            .experiments
            .iter()
            .rev()
            .take(5)
            .map(|e| e.description.clone())
            .collect();
        let wa = efficiency::wasted_attempts(&recent_descriptions, &mem.bad_patterns);
        let bc = efficiency::belief_changes(&mem, round);

        // Append experiment record to session
        let record = ExperimentRecord {
            id: format!("R{round}"),
            score_before: previous_value.or(best_value),
            score_after: outcome.metric_value,
            status: outcome.verdict.as_str().to_string(),
            description: format!("Round {round}"),
            retrieval_reasoning: outcome.hypothesis_text.clone(),
            belief_update: outcome.belief_update_text.clone(),
            research_bottleneck: None,
            research_sources: vec![],
            research_duration_ms: None,
            lines_added: 0,
            lines_removed: 0,
        };
        session.append_experiment(record);

        // Record to experiment_results.jsonl
        let result = results::ExperimentResult {
            experiment_id: format!("R{round}"),
            track: track.as_str().to_string(),
            timestamp: chrono::Local::now().to_rfc3339(),
            description: format!("Round {round}"),
            metric_value: outcome.metric_value,
            status: outcome.verdict,
            commit_hash: outcome.commit_hash,
            reasoning_quality: rq,
            wasted_attempts: wa,
            belief_changes: bc,
            changes: None,
            guard_results: outcome.guard_snapshots.clone(),
            checkpoint_results: None,
        };
        results::append_result(&track.experiments_path(&sponte_root, project), &result)?;

        // Auto-prune mem.md if it exceeds thresholds, then save once
        let prune_config = gido::sponte::mem::PruneConfig::default();
        let (pruned, warning) = mem.prune_if_needed(&prune_config);
        if let Some(msg) = warning {
            if pruned {
                eprintln!("  🔧 {msg}");
            } else {
                eprintln!("  ⚠ {msg}");
            }
        }
        sponte_store.save(&mem)?;

        // Save session.md after each round
        session.save(&session_path)?;

        // Detect guard regression: warn if 3+ consecutive rounds had failing guards
        if let Some(ref gs) = outcome.guard_snapshots {
            let any_failed = gs.iter().any(|g| !g.passed);
            if any_failed {
                // Check recent results for consecutive guard failures
                let results_path = track.experiments_path(&sponte_root, project);
                if let Ok(all_results) = results::load_results(&results_path) {
                    let recent_failures: usize = all_results
                        .iter()
                        .rev()
                        .take(3)
                        .filter(|r| {
                            r.guard_results
                                .as_ref()
                                .map(|gs| gs.iter().any(|g| !g.passed))
                                .unwrap_or(false)
                        })
                        .count();
                    if recent_failures >= 3 {
                        eprintln!(
                            "  {} Guard regression: 최근 3회 연속 guard 실패 감지. goal.md 또는 guard 설정 검토 필요",
                            "⚠".yellow()
                        );
                    }
                }
            }
        }

        // Update previous_value for next round
        previous_value = Some(outcome.metric_value);

        // Strategy auto-switch at interval
        if strategy && round > start_round && strategy_interval > 0 && round.is_multiple_of(strategy_interval) {
            println!(
                "\n{} 전략 사이클 자동 전환 ({}회 실험 완료)",
                "◆".blue().bold(),
                strategy_interval
            );
            if let Err(e) = super::strategy::handle_strategy(track, project) {
                eprintln!("  {} 전략 사이클 실패: {e}", "⚠".yellow());
            } else {
                // Reload mem and session after strategy changes
                mem = sponte_store.load().unwrap_or(mem);
                session = Session::load(&session_path).unwrap_or(session);
            }
        }

        round += 1;
    }

    println!("\n{} 완료. 최고 값: {:?}", "■".green().bold(), best_value);
    Ok(())
}

/// Parse strategy_interval from program.md's "## 전략 사이클 간격" section.
/// Format: "실험 N회마다 전략 사이클 실행" — extract N. Default: 30.
fn parse_strategy_interval(sponte_root: &std::path::Path, track: &Track, project: &str) -> u32 {
    let program_path = track.goal_path(sponte_root, project);
    let content = match std::fs::read_to_string(&program_path) {
        Ok(c) => c,
        Err(_) => return 30,
    };

    let mut in_section = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("## 전략 사이클 간격") {
            in_section = true;
            continue;
        }
        if in_section {
            if trimmed.starts_with("## ") {
                break;
            }
            // Parse "실험 N회마다 ..."
            if let Some(rest) = trimmed.strip_prefix("실험 ") {
                if let Some(num_str) = rest.split('회').next() {
                    if let Ok(n) = num_str.trim().parse::<u32>() {
                        return n;
                    }
                }
            }
        }
    }
    30
}
