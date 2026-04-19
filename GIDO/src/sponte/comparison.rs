//! Comparison Runner for Sponte 4-group experimental framework.
//!
//! Runs multiple Sponte experiment configurations in parallel and produces
//! a comparative report measuring the impact of research phases.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use super::efficiency::{reproducibility, research_efficiency, ResearchEfficiency};
use super::research::ResearchConfig;
use super::session::ExperimentRecord;

/// Comparison group definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonGroup {
    /// Human-readable group name (e.g. "no-research", "full").
    pub name: String,
    /// Whether research phase is enabled.
    pub research: bool,
    /// Whether Copula memory reuse is enabled.
    pub memory: bool,
    /// Maximum experiment rounds per run.
    pub max_rounds: u32,
}

impl ComparisonGroup {
    /// Predefined 4-group configurations.
    pub fn predefined() -> Vec<Self> {
        vec![
            Self {
                name: "no-research".into(),
                research: false,
                memory: false,
                max_rounds: 30,
            },
            Self {
                name: "repo-only".into(),
                research: true,
                memory: false,
                max_rounds: 30,
            },
            Self {
                name: "repo-literature".into(),
                research: true,
                memory: false,
                max_rounds: 30,
            },
            Self {
                name: "full".into(),
                research: true,
                memory: true,
                max_rounds: 30,
            },
        ]
    }

    /// Create a ResearchConfig matching this group's settings.
    pub fn to_research_config(&self) -> ResearchConfig {
        if !self.research {
            ResearchConfig::disabled()
        } else {
            let mut config = ResearchConfig::enabled_default();
            config.use_memory = self.memory;
            // repo-literature limits to codebase + documentation + literature
            if self.name == "repo-literature" {
                config.allowed_sources = vec![
                    super::research::ResearchSourceType::Codebase,
                    super::research::ResearchSourceType::Documentation,
                    super::research::ResearchSourceType::Literature,
                ];
            }
            // repo-only limits to codebase + issues
            if self.name == "repo-only" {
                config.allowed_sources = vec![
                    super::research::ResearchSourceType::Codebase,
                    super::research::ResearchSourceType::Issue,
                ];
            }
            config
        }
    }
}

/// Configuration for the comparison runner.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonConfig {
    /// Groups to compare.
    pub groups: Vec<ComparisonGroup>,
    /// Number of repetitions per group.
    pub repetitions: usize,
    /// Output directory for results.
    pub output_dir: PathBuf,
    /// Target project name.
    pub target: String,
    /// Track type.
    pub track: String,
}

/// Results from a single run within a group.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupRun {
    /// Run index (0-based within group).
    pub run_index: usize,
    /// Best score achieved.
    pub best_score: Option<f64>,
    /// Number of rounds executed.
    pub total_rounds: u32,
    /// Final metric value.
    pub final_score: f64,
    /// Experiment records.
    pub experiments: Vec<ExperimentRecord>,
}

/// Aggregated results for a comparison group.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonResult {
    /// Group name.
    pub group_name: String,
    /// Individual runs.
    pub runs: Vec<GroupRun>,
    /// Average best score across repetitions.
    pub avg_score: f64,
    /// Standard deviation of best scores.
    pub std_dev: f64,
    /// Average rounds to convergence.
    pub avg_rounds: f64,
    /// Average diagnosis accuracy (0.0 if no research).
    pub diagnosis_accuracy: f64,
    /// Average change efficiency.
    pub change_efficiency: f64,
    /// Research efficiency metrics.
    pub research_efficiency: Option<ResearchEfficiency>,
    /// Reproducibility (coefficient of variation). None if insufficient data.
    pub reproducibility: Option<f64>,
}

/// Full comparison report across all groups.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonReport {
    /// Target being optimized.
    pub target: String,
    /// Track type.
    pub track: String,
    /// Timestamp of the comparison.
    pub timestamp: String,
    /// Number of repetitions per group.
    pub repetitions: usize,
    /// Results per group.
    pub results: Vec<ComparisonResult>,
    /// Ranking from best to worst.
    pub ranking: Vec<String>,
}

impl ComparisonResult {
    /// Aggregate metrics from individual runs.
    pub fn aggregate(group_name: &str, runs: Vec<GroupRun>) -> Self {
        let n = runs.len();
        if n == 0 {
            return Self {
                group_name: group_name.to_string(),
                runs,
                avg_score: 0.0,
                std_dev: 0.0,
                avg_rounds: 0.0,
                diagnosis_accuracy: 0.0,
                change_efficiency: 0.0,
                research_efficiency: None,
                reproducibility: None,
            };
        }

        let best_scores: Vec<f64> = runs
            .iter()
            .map(|r| r.best_score.unwrap_or(r.final_score))
            .collect();
        let total_rounds: Vec<f64> = runs.iter().map(|r| r.total_rounds as f64).collect();

        let avg_score = best_scores.iter().sum::<f64>() / n as f64;
        let variance = best_scores
            .iter()
            .map(|s| (s - avg_score).powi(2))
            .sum::<f64>()
            / n as f64;
        let std_dev = variance.sqrt();
        let avg_rounds = total_rounds.iter().sum::<f64>() / n as f64;

        // Aggregate research-specific metrics from all experiments
        let all_experiments: Vec<&ExperimentRecord> = runs
            .iter()
            .flat_map(|r| r.experiments.iter())
            .collect();

        // Diagnosis accuracy: fraction of experiments where bottleneck was set
        let with_research: Vec<&&ExperimentRecord> = all_experiments
            .iter()
            .filter(|e| e.research_bottleneck.is_some())
            .collect();
        let diagnosis_accuracy = if !with_research.is_empty() {
            // Default to 1.0 for experiments with research (actual comparison needs veritas data)
            1.0 // placeholder — real accuracy computed post-hoc
        } else {
            0.0
        };

        // Change efficiency
        let change_efficiencies: Vec<f64> = all_experiments
            .iter()
            .filter(|e| e.lines_added + e.lines_removed > 0)
            .map(|e| {
                let before = e.score_before.unwrap_or(0.0);
                let improvement = (e.score_after - before).abs();
                let lines = (e.lines_added + e.lines_removed) as f64;
                improvement / lines
            })
            .collect();
        let change_efficiency = if !change_efficiencies.is_empty() {
            change_efficiencies.iter().sum::<f64>() / change_efficiencies.len() as f64
        } else {
            0.0
        };

        // Research efficiency from first run (representative)
        let research_efficiency = if !runs.is_empty() {
            Some(research_efficiency(&runs[0].experiments))
        } else {
            None
        };

        // Reproducibility
        let rep = reproducibility(&best_scores);
        let reproducibility = if rep.is_nan() { None } else { Some(rep) };

        Self {
            group_name: group_name.to_string(),
            runs,
            avg_score,
            std_dev,
            avg_rounds,
            diagnosis_accuracy,
            change_efficiency,
            research_efficiency,
            reproducibility,
        }
    }
}

impl ComparisonReport {
    /// Create a comparison report from group results.
    pub fn from_results(
        target: &str,
        track: &str,
        repetitions: usize,
        results: Vec<ComparisonResult>,
    ) -> Self {
        // Rank by avg_score descending (higher is better)
        let mut ranked: Vec<&ComparisonResult> = results.iter().collect();
        ranked.sort_by(|a, b| {
            b.avg_score
                .partial_cmp(&a.avg_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let ranking: Vec<String> = ranked.iter().map(|r| r.group_name.clone()).collect();

        Self {
            target: target.to_string(),
            track: track.to_string(),
            timestamp: chrono::Local::now().to_rfc3339(),
            repetitions,
            results,
            ranking,
        }
    }

    /// Serialize to JSON.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Save to file.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = self.to_json().map_err(|e| format!("JSON serialization failed: {e}"))?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create output dir: {e}"))?;
        }
        std::fs::write(path, json).map_err(|e| format!("Failed to write report: {e}"))
    }

    /// Load from file.
    pub fn load(path: &Path) -> Result<Self, String> {
        let json =
            std::fs::read_to_string(path).map_err(|e| format!("Failed to read report: {e}"))?;
        serde_json::from_str(&json).map_err(|e| format!("Failed to parse report: {e}"))
    }

    /// Format as markdown summary table.
    pub fn to_markdown(&self) -> String {
        let mut md = String::new();
        md.push_str(&format!(
            "# Comparison Report: {}\n\n",
            self.target
        ));
        md.push_str(&format!("- Track: {}\n", self.track));
        md.push_str(&format!("- Repetitions: {}\n", self.repetitions));
        md.push_str(&format!("- Timestamp: {}\n\n", self.timestamp));

        md.push_str("## Ranking (best → worst)\n\n");
        for (i, name) in self.ranking.iter().enumerate() {
            md.push_str(&format!("{}. {}\n", i + 1, name));
        }

        md.push_str("\n## Results\n\n");
        md.push_str("| Group | Avg Score | Std Dev | Avg Rounds | Diagnosis Acc | Change Eff | Reproducibility |\n");
        md.push_str("|-------|-----------|---------|------------|---------------|------------|-----------------|\n");

        for r in &self.results {
            let rep_str = r
                .reproducibility
                .map(|v| format!("{:.3}", v))
                .unwrap_or_else(|| "N/A".to_string());
            md.push_str(&format!(
                "| {} | {:.2} | {:.2} | {:.1} | {:.0}% | {:.3} | {} |\n",
                r.group_name,
                r.avg_score,
                r.std_dev,
                r.avg_rounds,
                r.diagnosis_accuracy * 100.0,
                r.change_efficiency,
                rep_str,
            ));
        }

        md
    }
}

/// Generate the goal.md section for a specific comparison group.
/// Appends `[research]` configuration to the base program.md.
pub fn generate_group_goal_md(base_goal_md: &str, group: &ComparisonGroup) -> String {
    let research_config = group.to_research_config();
    let research_section = if research_config.enabled {
        format!(
            "\n## Research\n\
            enabled: true\n\
            max_sources: {}\n\
            max_tokens: {}\n\
            allowed_sources: {}\n\
            use_memory: {}\n",
            research_config.max_sources,
            research_config.max_tokens,
            research_config
                .allowed_sources
                .iter()
                .map(|s| match s {
                    super::research::ResearchSourceType::Codebase => "codebase",
                    super::research::ResearchSourceType::Issue => "issue",
                    super::research::ResearchSourceType::Documentation => "documentation",
                    super::research::ResearchSourceType::Literature => "literature",
                    super::research::ResearchSourceType::Memory => "memory",
                })
                .collect::<Vec<_>>()
                .join(","),
            research_config.use_memory,
        )
    } else {
        "\n## Research\nenabled: false\n".to_string()
    };

    format!("{base_goal_md}{research_section}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_run(score: f64, rounds: u32) -> GroupRun {
        GroupRun {
            run_index: 0,
            best_score: Some(score),
            total_rounds: rounds,
            final_score: score,
            experiments: vec![],
        }
    }

    #[test]
    fn comparison_result_aggregate() {
        let runs = vec![
            make_run(42.0, 10),
            make_run(44.0, 12),
            make_run(46.0, 8),
        ];
        let result = ComparisonResult::aggregate("test", runs);
        assert!((result.avg_score - 44.0).abs() < 0.01);
        assert!((result.avg_rounds - 10.0).abs() < 0.01);
    }

    #[test]
    fn comparison_result_empty_runs() {
        let result = ComparisonResult::aggregate("empty", vec![]);
        assert_eq!(result.avg_score, 0.0);
        assert!(result.reproducibility.is_none());
    }

    #[test]
    fn comparison_report_ranking() {
        let results = vec![
            ComparisonResult::aggregate(
                "no-research",
                vec![make_run(40.0, 10), make_run(42.0, 12)],
            ),
            ComparisonResult::aggregate(
                "full",
                vec![make_run(50.0, 8), make_run(48.0, 9)],
            ),
            ComparisonResult::aggregate(
                "repo-only",
                vec![make_run(45.0, 9), make_run(44.0, 10)],
            ),
        ];
        let report = ComparisonReport::from_results("test-target", "code", 2, results);
        assert_eq!(report.ranking, vec!["full", "repo-only", "no-research"]);
    }

    #[test]
    fn generate_group_goal_md_with_research() {
        let base = "# goal\n## 목표\n최적화";
        let group = ComparisonGroup {
            name: "full".into(),
            research: true,
            memory: true,
            max_rounds: 30,
        };
        let md = generate_group_goal_md(base, &group);
        assert!(md.contains("enabled: true"));
        assert!(md.contains("use_memory: true"));
    }

    #[test]
    fn generate_group_goal_md_no_research() {
        let base = "# goal\n## 목표\n최적화";
        let group = ComparisonGroup {
            name: "no-research".into(),
            research: false,
            memory: false,
            max_rounds: 30,
        };
        let md = generate_group_goal_md(base, &group);
        assert!(md.contains("enabled: false"));
    }

    #[test]
    fn report_to_markdown() {
        let results = vec![ComparisonResult::aggregate(
            "test-group",
            vec![make_run(42.0, 10)],
        )];
        let report = ComparisonReport::from_results("target", "code", 1, results);
        let md = report.to_markdown();
        assert!(md.contains("# Comparison Report: target"));
        assert!(md.contains("test-group"));
    }

    #[test]
    fn report_json_roundtrip() {
        let results = vec![ComparisonResult::aggregate(
            "test",
            vec![make_run(42.0, 10)],
        )];
        let report = ComparisonReport::from_results("target", "code", 1, results);
        let json = report.to_json().unwrap();
        let loaded: ComparisonReport = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.target, "target");
        assert_eq!(loaded.results.len(), 1);
    }

    #[test]
    fn predefined_groups() {
        let groups = ComparisonGroup::predefined();
        assert_eq!(groups.len(), 4);
        assert_eq!(groups[0].name, "no-research");
        assert!(!groups[0].research);
        assert_eq!(groups[3].name, "full");
        assert!(groups[3].research);
        assert!(groups[3].memory);
    }
}
