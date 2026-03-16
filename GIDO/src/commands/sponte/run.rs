use colored::Colorize;
use gido::gido_paths;
use gido::sponte::metric::MetricConfig;
use gido::sponte::orchestrator;
use gido::sponte::results;
use gido::sponte::veritas;
use gido::sponte::veritas_code;
use gido::sponte::Track;

pub fn handle_run(track: Track, rounds: Option<u32>, _strategy: bool) -> Result<(), String> {
    let sponte_root = gido_paths::gido_dir().join("sponte");
    let config = MetricConfig::load(&track.metric_definition_path(&sponte_root))?;

    println!(
        "\n{} sponte run --track {} (메트릭: {})",
        "▶".cyan().bold(),
        track.as_str().green(),
        config.metric.name.yellow()
    );

    let max_rounds = rounds.unwrap_or(u32::MAX);
    let mut best_value: Option<f64> = None;
    let mut round = 1u32;

    loop {
        if round > max_rounds {
            break;
        }

        println!("\n{} Round {round}", "━".repeat(40).dimmed());

        // 1. Run metric command
        let metric_cmd = config
            .commands
            .as_ref()
            .and_then(|c| c.metric.as_ref())
            .ok_or("metric 커맨드가 설정되지 않음")?;

        let timeout = config
            .timeout
            .as_ref()
            .map(|t| t.experiment_seconds)
            .unwrap_or(60);
        let project_root = gido_paths::project_root();
        let log = orchestrator::run_metric_command(metric_cmd, &project_root, timeout)?;

        // 2. Check crash
        if let Some(crash_pat) = &config.metric.crash_pattern {
            if veritas_code::check_crash(&log, crash_pat) {
                println!("  {} CRASH (패턴 매칭: {crash_pat})", "✗".red().bold());
                round += 1;
                continue;
            }
        }

        // 3. Extract metric
        let pattern = config
            .metric
            .extract_pattern
            .as_deref()
            .ok_or("extract_pattern이 설정되지 않음")?;
        let value = match veritas_code::extract_metric(&log, pattern) {
            Ok(v) => v,
            Err(e) => {
                println!("  {} CRASH ({e})", "✗".red().bold());
                round += 1;
                continue;
            }
        };

        // 4. Judge
        let verdict = match best_value {
            None => {
                best_value = Some(value);
                println!("  {} 베이스라인: {value}", "◆".blue().bold());
                veritas::Verdict::Keep
            }
            Some(best) => {
                let v = veritas::judge(
                    Some(best),
                    value,
                    &config.metric.direction,
                    config.metric.keep_threshold,
                );
                match v {
                    veritas::Verdict::Keep => {
                        println!("  {} KEEP ({best} → {value})", "✓".green().bold());
                        best_value = Some(value);
                    }
                    veritas::Verdict::Discard => {
                        println!("  {} DISCARD ({best} → {value})", "✗".yellow().bold());
                    }
                    veritas::Verdict::Crash => {
                        println!("  {} CRASH", "✗".red().bold());
                    }
                }
                v
            }
        };

        // 5. Git revert on DISCARD/CRASH
        // TODO(Phase 2): git reset --hard HEAD~1 when Corpus agent integration is added
        // Phase 1 MVP has no Corpus agent — metric-only loop, no code modification

        // 6. Record
        let result = results::ExperimentResult {
            experiment_id: format!("R{round}"),
            track: track.as_str().to_string(),
            timestamp: chrono::Local::now().to_rfc3339(),
            description: format!("Round {round}"),
            metric_value: value,
            status: verdict,
            commit_hash: String::new(),
            reasoning_quality: 0.0,
            wasted_attempts: 0,
            belief_changes: 0,
            changes: None,
        };
        results::append_result(&track.experiment_results_path(&sponte_root), &result)?;

        round += 1;
    }

    println!("\n{} 완료. 최고 값: {:?}", "■".green().bold(), best_value);
    Ok(())
}
