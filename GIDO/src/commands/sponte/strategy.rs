use colored::Colorize;
use gido::gido_paths;
use gido::sponte::dispatch;
use gido::sponte::memvid_beliefs::SponteStore;
use gido::sponte::orchestrator::agent_call_with_retry;
use gido::sponte::resilience::StrategyHealth;
use gido::sponte::results;
use gido::sponte::session::Session;
use gido::sponte::veritas::Verdict;
use gido::sponte::Track;
use std::path::Path;

pub fn handle_strategy(track: Track, project: &str) -> Result<(), String> {
    let sponte_root = gido_paths::gido_dir().join("sponte");
    let project_root = gido_paths::project_root();

    let store_path = gido_paths::sponte_memvid(track.as_str())
        .map_err(|e| format!("sponte_memvid path failed: {e}"))?;
    let store = SponteStore::open_or_create(store_path)?;
    let mem = store.load()?;
    let mut session = Session::load(&track.session_path(&sponte_root, project))?;

    let experiment_summary = build_experiment_summary(&sponte_root, &track, project)?;
    let mem_summary = format!(
        "Confirmed: {}, Rejected: {}, Bad: {}, Useful: {}",
        mem.confirmed_facts.len(),
        mem.rejected_hypotheses.len(),
        mem.bad_patterns.len(),
        mem.useful_patterns.len(),
    );
    let efficiency_summary = build_efficiency_summary(&sponte_root, &track, project)?;

    // Check lateral thinking trigger and hard cap
    let health = StrategyHealth {
        consecutive_no_improvement: count_consecutive_no_improvement(&sponte_root, &track, project),
        lateral_thinking_triggered: false,
        last_improvement_round: None,
        recent_alignment_scores: vec![],
    };

    let lateral_mode = health.should_lateral_think();
    if health.should_pause() {
        println!(
            "\n{} 전략 Hard Cap 도달 (10회 연속 미개선)",
            "■".red().bold()
        );
        println!("  최고 점수: {:?}", session.best_score);
        println!("  시도한 전략: {} 라운드", session.current_strategy_round);
        println!("\n  새 방향을 지시하거나, 현재 최고 상태로 종료하세요.");
        return Ok(());
    }

    println!(
        "\n{} Sponte Strategy -- {} 트랙, 라운드 {}",
        "▶".cyan().bold(),
        track.as_str().green(),
        session.current_strategy_round + 1,
    );

    if lateral_mode {
        println!("  {} Lateral Thinking 모드 활성", "⚡".yellow().bold());
    }

    // 1. Contra: strategy skepticism
    let contra_prompt = dispatch::build_contra_prompt(
        &experiment_summary,
        &mem_summary,
        &efficiency_summary,
        lateral_mode,
    );
    let contra_output = agent_call_with_retry(&contra_prompt, &project_root, "sonnet", 3)?;
    println!("\n{} Contra 분석 완료", "✓".green());

    // 2. Radix: strategy redesign
    let program_md = std::fs::read_to_string(track.goal_path(&sponte_root, project))
        .map_err(|e| format!("goal.md 읽기 실패: {e}"))?;
    let radix_prompt = dispatch::build_radix_prompt(&contra_output, &program_md, &mem_summary);
    let radix_output = agent_call_with_retry(&radix_prompt, &project_root, "sonnet", 3)?;
    println!("{} Radix 재설계 완료", "✓".green());

    // 3. Update session
    session.current_strategy_round += 1;
    session.current_strategy = extract_strategy_summary(&radix_output);
    session.save(&track.session_path(&sponte_root, project))?;

    // 4. Append to strategy_log.jsonl
    let log_entry = serde_json::json!({
        "round": session.current_strategy_round,
        "timestamp": chrono::Local::now().to_rfc3339(),
        "contra_summary": contra_output.lines().take(5).collect::<Vec<_>>().join("\n"),
        "radix_summary": session.current_strategy,
        "lateral_thinking": lateral_mode,
    });
    let log_path = track.strategy_log_path(&sponte_root, project);
    if let Some(parent) = log_path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let mut log_line = serde_json::to_string(&log_entry).unwrap_or_default();
    log_line.push('\n');
    use std::io::Write;
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
    {
        file.write_all(log_line.as_bytes()).ok();
    }

    // 5. Log
    println!(
        "\n{} 전략 변경: {}",
        "→".cyan(),
        session.current_strategy.yellow()
    );
    println!(
        "  다음: `gido sponte run --track {} --project {}`로 실험 사이클 재시작",
        track.as_str(),
        project
    );

    Ok(())
}

/// Build a summary of all experiment results for the strategy agent.
fn build_experiment_summary(
    sponte_root: &Path,
    track: &Track,
    project: &str,
) -> Result<String, String> {
    let all_results =
        results::load_results(&track.experiments_path(sponte_root, project)).unwrap_or_default();

    let total = all_results.len();
    let keeps = all_results
        .iter()
        .filter(|r| r.status == Verdict::Keep)
        .count();
    let discards = all_results
        .iter()
        .filter(|r| r.status == Verdict::Discard)
        .count();
    let crashes = all_results
        .iter()
        .filter(|r| r.status == Verdict::Crash)
        .count();

    let last_5: Vec<String> = all_results
        .iter()
        .rev()
        .take(5)
        .map(|r| {
            format!(
                "{}: {} ({})",
                r.experiment_id,
                r.status.as_str(),
                r.metric_value
            )
        })
        .collect();

    let distribution = gido::sponte::matrix::render_verdict_distribution(keeps, discards, crashes);

    Ok(format!(
        "{total} rounds: {keeps} KEEP, {discards} DISCARD, {crashes} CRASH\n{distribution}\nRecent: {}",
        last_5.join(", ")
    ))
}

/// Build an efficiency summary from experiment results.
fn build_efficiency_summary(
    sponte_root: &Path,
    track: &Track,
    project: &str,
) -> Result<String, String> {
    let all_results =
        results::load_results(&track.experiments_path(sponte_root, project)).unwrap_or_default();

    if all_results.is_empty() {
        return Ok("(데이터 없음)".to_string());
    }

    let len = all_results.len() as f64;
    let avg_rq: f64 = all_results.iter().map(|r| r.reasoning_quality).sum::<f64>() / len;
    let total_wasted: u32 = all_results.iter().map(|r| r.wasted_attempts).sum();
    let avg_bc: f64 = all_results
        .iter()
        .map(|r| r.belief_changes as f64)
        .sum::<f64>()
        / len;

    let efficiency_viz = gido::sponte::matrix::render_efficiency(avg_rq, total_wasted, avg_bc);

    Ok(efficiency_viz)
}

/// Count consecutive non-KEEP results from the end of experiment history.
fn count_consecutive_no_improvement(sponte_root: &Path, track: &Track, project: &str) -> u32 {
    let all_results =
        results::load_results(&track.experiments_path(sponte_root, project)).unwrap_or_default();

    let mut count = 0u32;
    for result in all_results.iter().rev() {
        if result.status == Verdict::Keep {
            break;
        }
        count += 1;
    }
    count
}

/// Extract strategy summary from Radix output ("### Selected:" line).
fn extract_strategy_summary(radix_output: &str) -> String {
    radix_output
        .lines()
        .find(|l| l.starts_with("### Selected:"))
        .map(|l| l["### Selected:".len()..].trim().to_string())
        .unwrap_or_else(|| "전략 변경됨".to_string())
}
