use colored::Colorize;
use gido::gido_paths;
use gido::sponte::results::load_results;
use gido::sponte::veritas::Verdict;
use gido::sponte::Track;

pub fn handle_status() -> Result<(), String> {
    let sponte_root = gido_paths::gido_dir().join("sponte");

    println!(
        "\n{} sponte status",
        "▶".cyan().bold()
    );
    println!("{}", "─".repeat(50).dimmed());

    let tracks = [Track::Spec, Track::Code];

    for track in &tracks {
        let session_path = track.session_path(&sponte_root);
        let results_path = track.experiment_results_path(&sponte_root);

        let has_session = session_path.exists();

        println!(
            "\n  {} [{}]",
            "트랙:".bold(),
            track.as_str().green()
        );

        if !has_session {
            println!("    {}", "세션 없음".dimmed());
            continue;
        }

        let results = load_results(&results_path)?;

        let keep_count = results.iter().filter(|r| r.status == Verdict::Keep).count();
        let discard_count = results
            .iter()
            .filter(|r| r.status == Verdict::Discard)
            .count();
        let crash_count = results
            .iter()
            .filter(|r| r.status == Verdict::Crash)
            .count();
        let total = results.len();

        println!(
            "    총 실험: {}  |  {} {}  |  {} {}  |  {} {}",
            total.to_string().cyan(),
            "KEEP:".green(),
            keep_count.to_string().green(),
            "DISCARD:".yellow(),
            discard_count.to_string().yellow(),
            "CRASH:".red(),
            crash_count.to_string().red(),
        );

        if let Some(last) = results.last() {
            println!(
                "    최근: {} (점수: {}, 판정: {})",
                last.experiment_id.dimmed(),
                format!("{}", last.metric_value).cyan(),
                match last.status {
                    Verdict::Keep => last.status.as_str().green(),
                    Verdict::Discard => last.status.as_str().yellow(),
                    Verdict::Crash => last.status.as_str().red(),
                }
            );
        }
    }

    println!("\n{}", "─".repeat(50).dimmed());

    Ok(())
}
