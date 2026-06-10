use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use super::mem::Memory;
use super::research::BottleneckClassification;

const ROUND_TAG_PATTERN: &str = r"\[R(\d+)\]";

static ROUND_TAG_RE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| compile_efficiency_regex(ROUND_TAG_PATTERN));

fn compile_efficiency_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

fn round_tag_regex() -> Option<&'static Regex> {
    ROUND_TAG_RE.as_ref().ok()
}

/// Measures coverage of available knowledge: what fraction of mem.md [RN] tags
/// are referenced in hypothesis text. Penalizes for not citing available evidence.
/// Returns 1.0 if mem has no tags (can't penalize for empty memory).
pub fn reasoning_quality(hypothesis_text: &str, mem: &Memory) -> f64 {
    let available_tags = mem.all_round_tags();
    if available_tags.is_empty() {
        return 1.0;
    }

    let Some(re) = round_tag_regex() else {
        return 0.0;
    };
    let referenced: std::collections::HashSet<u32> = re
        .captures_iter(hypothesis_text)
        .filter_map(|cap| cap.get(1).and_then(|m| m.as_str().parse().ok()))
        .collect();

    if referenced.is_empty() {
        return 0.0;
    }

    let matched = referenced.intersection(&available_tags).count();
    matched as f64 / available_tags.len() as f64
}

/// Count recent experiment descriptions that contain substrings from bad_patterns.
/// Extracts keywords (4+ char words, skipping [RN] tags) and checks if any appear
/// in the description. Each description is counted at most once.
pub fn wasted_attempts(recent_descriptions: &[String], bad_patterns: &[String]) -> u32 {
    let mut count = 0u32;
    for desc in recent_descriptions {
        for pattern in bad_patterns {
            // Extract keywords (first 4+ char words) from bad pattern
            let keywords: Vec<&str> = pattern
                .split_whitespace()
                .filter(|w| w.len() >= 4)
                .filter(|w| !w.starts_with('[')) // skip [RN] tags
                .take(3)
                .collect();

            let matches = keywords.iter().any(|kw| desc.contains(kw));
            if matches {
                count += 1;
                break; // count each description once
            }
        }
    }
    count
}

/// Count entries in mem.md tagged with specific round number.
pub fn belief_changes(mem: &Memory, round: u32) -> u32 {
    mem.count_updates_in_round(round)
}

// ── Research Framework Metrics ─────────────────────────────────────────────

/// Accuracy of research bottleneck classification vs actual bottleneck.
/// Returns 1.0 for exact match, 0.0 for complete mismatch.
pub fn diagnosis_accuracy(
    predicted: &BottleneckClassification,
    actual: &BottleneckClassification,
) -> f64 {
    if predicted == actual {
        1.0
    } else if *predicted == BottleneckClassification::Unknown
        || *actual == BottleneckClassification::Unknown
    {
        0.5
    } else {
        0.0
    }
}

/// Change efficiency: improvement per line changed.
/// Higher is better — small changes with big improvements.
/// Returns 0.0 if no lines changed.
pub fn change_efficiency(
    lines_added: usize,
    lines_removed: usize,
    metric_before: f64,
    metric_after: f64,
) -> f64 {
    let total_lines = (lines_added + lines_removed) as f64;
    if total_lines == 0.0 {
        return 0.0;
    }
    let improvement = (metric_after - metric_before).abs();
    improvement / total_lines
}

/// Efficiency metrics for reaching the first valid (KEEP) hypothesis.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResearchEfficiency {
    /// Number of experiments until first KEEP.
    pub rounds_to_first_keep: Option<u32>,
    /// Total tokens consumed (approximated from rounds).
    pub total_rounds: u32,
    /// Wall-clock time estimate (ms per round * rounds).
    pub estimated_wall_time_ms: u64,
}

/// Compute research efficiency from experiment records.
/// Finds the first KEEP experiment and returns metrics about reaching it.
pub fn research_efficiency(experiments: &[super::session::ExperimentRecord]) -> ResearchEfficiency {
    let total_rounds = experiments.len() as u32;
    let mut rounds_to_first_keep = None;

    for (i, exp) in experiments.iter().enumerate() {
        if exp.status == "KEEP" {
            rounds_to_first_keep = Some(i as u32 + 1);
            break;
        }
    }

    ResearchEfficiency {
        rounds_to_first_keep,
        total_rounds,
        estimated_wall_time_ms: total_rounds as u64 * 120_000, // ~2min per round estimate
    }
}

/// Reproducibility: coefficient of variation across repeated runs.
/// Lower is better (< 0.1 = highly reproducible).
/// Returns f64::NAN if fewer than 2 scores or mean is 0.
pub fn reproducibility(scores: &[f64]) -> f64 {
    if scores.len() < 2 {
        return f64::NAN;
    }

    let mean: f64 = scores.iter().sum::<f64>() / scores.len() as f64;
    if mean == 0.0 {
        return f64::NAN;
    }

    let variance: f64 =
        scores.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / scores.len() as f64;
    let std_dev = variance.sqrt();

    std_dev / mean
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sponte::research::BottleneckClassification;

    #[test]
    fn compile_efficiency_regex_reports_invalid_patterns() {
        let err = compile_efficiency_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn reasoning_quality_counts_referenced_memory_rounds() {
        let memory = Memory {
            confirmed_facts: vec![
                "[R1] first fact".to_string(),
                "[R2] second fact".to_string(),
            ],
            ..Default::default()
        };

        let quality = reasoning_quality("Uses [R1] as evidence", &memory);

        assert!((quality - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn diagnosis_accuracy_exact_match() {
        assert_eq!(
            diagnosis_accuracy(
                &BottleneckClassification::ComputeBound,
                &BottleneckClassification::ComputeBound
            ),
            1.0
        );
    }

    #[test]
    fn diagnosis_accuracy_mismatch() {
        assert_eq!(
            diagnosis_accuracy(
                &BottleneckClassification::ComputeBound,
                &BottleneckClassification::IOBound
            ),
            0.0
        );
    }

    #[test]
    fn diagnosis_accuracy_unknown() {
        assert_eq!(
            diagnosis_accuracy(
                &BottleneckClassification::Unknown,
                &BottleneckClassification::ComputeBound
            ),
            0.5
        );
    }

    #[test]
    fn change_efficiency_basic() {
        // 10 lines changed, 5.0 improvement → 0.5 efficiency
        let eff = change_efficiency(5, 5, 40.0, 45.0);
        assert!((eff - 0.5).abs() < 0.01);
    }

    #[test]
    fn change_efficiency_no_changes() {
        let eff = change_efficiency(0, 0, 40.0, 45.0);
        assert_eq!(eff, 0.0);
    }

    #[test]
    fn change_efficiency_high_impact_small_change() {
        // 2 lines changed, 10.0 improvement → 5.0 efficiency
        let eff = change_efficiency(1, 1, 40.0, 50.0);
        assert!((eff - 5.0).abs() < 0.01);
    }

    #[test]
    fn research_efficiency_first_keep() {
        let experiments = vec![
            crate::sponte::session::ExperimentRecord {
                id: "R1".into(),
                score_before: None,
                score_after: 40.0,
                status: "DISCARD".into(),
                description: "fail".into(),
                retrieval_reasoning: String::new(),
                belief_update: String::new(),
                research_bottleneck: None,
                research_sources: vec![],
                research_duration_ms: None,
                lines_added: 0,
                lines_removed: 0,
            },
            crate::sponte::session::ExperimentRecord {
                id: "R2".into(),
                score_before: Some(40.0),
                score_after: 45.0,
                status: "KEEP".into(),
                description: "success".into(),
                retrieval_reasoning: String::new(),
                belief_update: String::new(),
                research_bottleneck: None,
                research_sources: vec![],
                research_duration_ms: None,
                lines_added: 0,
                lines_removed: 0,
            },
        ];
        let eff = research_efficiency(&experiments);
        assert_eq!(eff.rounds_to_first_keep, Some(2));
        assert_eq!(eff.total_rounds, 2);
    }

    #[test]
    fn research_efficiency_no_keep() {
        let experiments = vec![crate::sponte::session::ExperimentRecord {
            id: "R1".into(),
            score_before: None,
            score_after: 40.0,
            status: "DISCARD".into(),
            description: "fail".into(),
            retrieval_reasoning: String::new(),
            belief_update: String::new(),
            research_bottleneck: None,
            research_sources: vec![],
            research_duration_ms: None,
            lines_added: 0,
            lines_removed: 0,
        }];
        let eff = research_efficiency(&experiments);
        assert!(eff.rounds_to_first_keep.is_none());
    }

    #[test]
    fn reproducibility_identical_scores() {
        let cv = reproducibility(&[42.0, 42.0, 42.0]);
        assert_eq!(cv, 0.0);
    }

    #[test]
    fn reproducibility_some_variance() {
        let cv = reproducibility(&[40.0, 42.0, 44.0]);
        // mean=42, variance=((4+0+4)/3)=2.667, std=1.633, cv=0.0389
        assert!(cv > 0.0 && cv < 0.1);
    }

    #[test]
    fn reproducibility_high_variance() {
        let cv = reproducibility(&[10.0, 50.0, 90.0]);
        assert!(cv > 0.5);
    }

    #[test]
    fn reproducibility_single_score() {
        assert!(reproducibility(&[42.0]).is_nan());
    }
}
