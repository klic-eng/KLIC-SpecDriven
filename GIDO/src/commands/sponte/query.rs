use colored::Colorize;
use gido::gido_paths;
use gido::sponte::mem::{HypothesisState, Memory};
use gido::sponte::memvid_beliefs::SponteStore;
use gido::sponte::results;
use gido::sponte::veritas::Verdict;
use gido::sponte::Track;

pub fn handle_query(
    track: Track,
    _project: &str,
    failures: bool,
    confirmed: bool,
    hypotheses: bool,
) -> Result<(), String> {
    let store_path = gido_paths::sponte_memvid(track.as_str())
        .map_err(|e| format!("sponte_memvid path failed: {e}"))?;
    let store = SponteStore::open_or_create(store_path)?;
    let mem = store.load()?;

    println!(
        "\n{} Sponte Query — {} 트랙",
        "▶".cyan().bold(),
        track.as_str().green()
    );
    println!("{}", "━".repeat(50).dimmed());

    if failures {
        println!("\n{} Failures (Bad Patterns + Rejected)", "✗".red().bold());

        if !mem.bad_patterns.is_empty() {
            println!("  {} Bad Patterns:", "■".red());
            for p in &mem.bad_patterns {
                println!("    - {p}");
            }
        }

        if !mem.rejected_hypotheses.is_empty() {
            println!("  {} Rejected Hypotheses:", "■".yellow());
            for r in &mem.rejected_hypotheses {
                println!("    - {r}");
            }
        }

        // DISCARD/CRASH from results
        let sponte_root = gido_paths::gido_dir().join("sponte");
        let results_path = track.experiments_path(&sponte_root, "");
        let all_results = results::load_results(&results_path).unwrap_or_default();
        let failed: Vec<_> = all_results
            .iter()
            .filter(|r| r.status == Verdict::Discard || r.status == Verdict::Crash)
            .collect();

        if !failed.is_empty() {
            println!(
                "  {} DISCARD/CRASH 실험 ({}):",
                "■".red(),
                failed.len()
            );
            for r in failed.iter().rev().take(10) {
                println!(
                    "    - {} [{}] {}",
                    r.experiment_id,
                    r.status.as_str(),
                    r.description
                );
            }
            if failed.len() > 10 {
                println!("    ... 외 {}개", failed.len() - 10);
            }
        }
    }

    if confirmed {
        println!(
            "\n{} Confirmed Facts ({})",
            "✓".green().bold(),
            mem.confirmed_facts.len()
        );
        for f in &mem.confirmed_facts {
            println!("    - {f}");
        }
    }

    if hypotheses {
        let states = mem.hypothesis_states();
        let proposed: Vec<_> = states
            .iter()
            .filter(|h| h.state == HypothesisState::Proposed)
            .collect();
        let testing: Vec<_> = states
            .iter()
            .filter(|h| matches!(h.state, HypothesisState::Testing(_)))
            .collect();

        println!(
            "\n{} Active Hypotheses ({})",
            "◆".blue().bold(),
            states.len()
        );

        if !proposed.is_empty() {
            println!(
                "  {} Proposed ({}):",
                "[proposed]".dimmed(),
                proposed.len()
            );
            for h in &proposed {
                println!("    - {}", h.text);
            }
        }

        if !testing.is_empty() {
            println!("  {} Testing ({}):", "[testing]".yellow(), testing.len());
            for h in &testing {
                if let HypothesisState::Testing(r) = h.state {
                    println!("    - [R{r}] {}", h.text);
                }
            }
        }
    }

    // Default: show usage if no flag specified
    if !failures && !confirmed && !hypotheses {
        println!("\n사용법:");
        println!("  --failures    Bad Patterns + DISCARD/CRASH");
        println!("  --confirmed   Confirmed Facts");
        println!("  --hypotheses  Active Hypotheses (proposed/testing)");
    }

    Ok(())
}
