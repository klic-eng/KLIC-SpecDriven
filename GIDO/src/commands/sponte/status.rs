use colored::Colorize;
use gido::gido_paths;
use gido::sponte::results::load_results;
use gido::sponte::veritas::Verdict;
use gido::sponte::Track;

pub fn handle_status() -> Result<(), String> {
    let sponte_root = gido_paths::gido_dir().join("sponte");

    println!("\n{} sponte status", "▶".cyan().bold());
    println!("{}", "─".repeat(50).dimmed());

    // Scan for directories matching {track}-{project} pattern
    let read_dir = match std::fs::read_dir(&sponte_root) {
        Ok(rd) => rd,
        Err(_) => {
            println!(
                "  {}",
                "sponte 디렉토리 없음. `gido sponte setup`으로 시작하세요.".dimmed()
            );
            return Ok(());
        }
    };

    let mut entries: Vec<(Track, String)> = vec![];
    for entry in read_dir.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !entry.path().is_dir() {
            continue;
        }

        if let Some(proj) = name.strip_prefix("code-") {
            entries.push((Track::Code, proj.to_string()));
        } else if let Some(proj) = name.strip_prefix("spec-") {
            entries.push((Track::Spec, proj.to_string()));
        }
    }

    entries.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.as_str().cmp(b.0.as_str())));

    if entries.is_empty() {
        println!(
            "  {}",
            "프로젝트 없음. `gido sponte setup --track <track> --project <name>`으로 시작하세요."
                .dimmed()
        );
        return Ok(());
    }

    for (track, project) in &entries {
        let session_path = track.session_path(&sponte_root, project);
        let results_path = track.experiments_path(&sponte_root, project);

        let has_session = session_path.exists();

        println!(
            "\n  {} [{}-{}]",
            "프로젝트:".bold(),
            track.as_str().green(),
            project.cyan()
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
