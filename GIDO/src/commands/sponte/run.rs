use colored::Colorize;
use gido::gido_paths;
use gido::sponte::efficiency;
use gido::sponte::mem::Memory;
use gido::sponte::metric::MetricConfig;
use gido::sponte::orchestrator::{self, ExperimentContext};
use gido::sponte::results;
use gido::sponte::session::{ExperimentRecord, Session};
use gido::sponte::veritas;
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

    // Load or create mem.md
    let mem_path = track.mem_path(&sponte_root);
    let mut mem = if mem_path.exists() {
        Memory::load(&mem_path)?
    } else {
        Memory::default()
    };

    // Load or create session.md
    let session_path = track.session_path(&sponte_root);
    let mut session = if session_path.exists() {
        Session::load(&session_path)?
    } else {
        Session::new(&config.metric.name, track.as_str())
    };

    // Determine starting round from session experiments
    let mut round = session.experiments.len() as u32 + 1;
    let mut best_value = session.best_score;
    let mut previous_value: Option<f64> = session
        .experiments
        .last()
        .map(|e| e.score_after);

    loop {
        if round > max_rounds + (session.experiments.len() as u32) {
            break;
        }

        println!("\n{} Round {round}", "━".repeat(40).dimmed());

        let ctx = ExperimentContext {
            track,
            sponte_root: sponte_root.clone(),
            round,
            best_value,
            previous_value,
            metric_config: MetricConfig::load(&track.metric_definition_path(&sponte_root))?,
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
        };
        results::append_result(&track.experiment_results_path(&sponte_root), &result)?;

        // Save mem.md after each round
        mem.save(&mem_path)?;

        // Save session.md after each round
        session.save(&session_path)?;

        // Update previous_value for next round
        previous_value = Some(outcome.metric_value);

        round += 1;
    }

    println!(
        "\n{} 완료. 최고 값: {:?}",
        "■".green().bold(),
        best_value
    );
    Ok(())
}
