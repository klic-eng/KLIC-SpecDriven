//! CLI handler for `gido sponte compare` — 4-group comparison runner.

use colored::Colorize;
use gido::gido_paths;
use gido::sponte::comparison::{
    ComparisonConfig, ComparisonGroup, ComparisonReport, ComparisonResult, GroupRun,
};
use std::path::{Path, PathBuf};

fn safe_compare_target_file_name(target: &str) -> Result<String, String> {
    if target.is_empty()
        || target == "."
        || target == ".."
        || target.contains('/')
        || target.contains('\\')
        || target.contains("..")
        || target.chars().any(char::is_control)
    {
        return Err(format!("Unsafe comparison target: {}", target));
    }

    Ok(format!("compare-{}.json", target))
}

fn compare_report_path(output_dir: &Path, target: &str) -> Result<PathBuf, String> {
    Ok(output_dir.join(safe_compare_target_file_name(target)?))
}

/// Handle `gido sponte compare` command.
pub fn handle_compare(
    target: &str,
    groups_filter: Option<&str>,
    repetitions: usize,
) -> Result<(), String> {
    let sponte_root = gido_paths::gido_dir().join("sponte");
    let output_dir = sponte_root.join("comparison");

    // Parse group filter
    let all_groups = ComparisonGroup::predefined();
    let groups: Vec<ComparisonGroup> = match groups_filter {
        Some(filter) => {
            let names: Vec<&str> = filter.split(',').map(|s| s.trim()).collect();
            all_groups
                .into_iter()
                .filter(|g| names.contains(&g.name.as_str()))
                .collect()
        }
        None => all_groups,
    };

    if groups.is_empty() {
        return Err("No matching groups found".to_string());
    }

    println!("\n{} Sponte Comparison Runner", "◆".cyan().bold());
    println!("  Target: {}", target.yellow());
    println!(
        "  Groups: {}",
        groups
            .iter()
            .map(|g| g.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!("  Repetitions: {}\n", repetitions);

    let _config = ComparisonConfig {
        groups: groups.clone(),
        repetitions,
        output_dir: output_dir.clone(),
        target: target.to_string(),
        track: "code".to_string(),
    };

    // For now, produce a scaffold report showing the comparison structure
    // Full execution requires running actual sponte experiment cycles per group
    let results: Vec<ComparisonResult> = groups
        .iter()
        .map(|group| {
            let runs: Vec<GroupRun> = (0..repetitions)
                .map(|i| GroupRun {
                    run_index: i,
                    best_score: None,
                    total_rounds: 0,
                    final_score: 0.0,
                    experiments: vec![],
                })
                .collect();
            ComparisonResult::aggregate(&group.name, runs)
        })
        .collect();

    let report = ComparisonReport::from_results(target, "code", repetitions, results);

    // Save report
    let report_path = compare_report_path(&output_dir, target)?;
    report.save(&report_path)?;
    println!(
        "  {} Report saved: {}",
        "✓".green().bold(),
        report_path.display()
    );

    // Print summary
    println!("\n{}", report.to_markdown());

    // Print research config per group
    println!("## Group Research Configurations\n");
    for group in &groups {
        let rc = group.to_research_config();
        println!(
            "### {}\n\
             - research: {}\n\
             - memory: {}\n\
             - max_sources: {}\n\
             - max_tokens: {}\n",
            group.name, rc.enabled, rc.use_memory, rc.max_sources, rc.max_tokens,
        );
    }

    println!(
        "\n{} To execute: run `gido sponte run` for each group with the config above",
        "→".dimmed()
    );
    println!(
        "{} To view: `gido sponte compare-report --target {}`",
        "→".dimmed(),
        target
    );

    Ok(())
}

/// Handle `gido sponte compare-report` command.
pub fn handle_compare_report(target: &str) -> Result<(), String> {
    let sponte_root = gido_paths::gido_dir().join("sponte");
    let report_path = compare_report_path(&sponte_root.join("comparison"), target)?;

    if !report_path.exists() {
        return Err(format!(
            "No comparison report found for target '{}'. Run `gido sponte compare --target {}` first.",
            target, target
        ));
    }

    let report = ComparisonReport::load(&report_path)?;
    println!("{}", report.to_markdown());

    // Print detailed per-run results
    for result in &report.results {
        println!("\n### {} ({} runs)\n", result.group_name, result.runs.len());
        for run in &result.runs {
            println!(
                "  Run {}: best={}, rounds={}",
                run.run_index,
                run.best_score
                    .map(|s| format!("{:.2}", s))
                    .unwrap_or_else(|| "N/A".to_string()),
                run.total_rounds,
            );
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn compare_report_path_rejects_path_like_targets() {
        let dir = TempDir::new().expect("temp dir");

        for target in [
            "",
            ".",
            "..",
            "../outside",
            "nested/target",
            r"nested\target",
            "a..b",
        ] {
            assert!(compare_report_path(dir.path(), target).is_err());
        }
    }

    #[test]
    fn compare_report_path_keeps_target_under_output_dir() {
        let dir = TempDir::new().expect("temp dir");

        assert_eq!(
            compare_report_path(dir.path(), "agent-harness").expect("safe target"),
            dir.path().join("compare-agent-harness.json")
        );
    }
}
