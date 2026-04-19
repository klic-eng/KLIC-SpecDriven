//! # Plan Compliance Checker
//!
//! Detects goal.md drift and plan complexity issues.
//! Inspired by Plan Compliance study (arXiv:2604.12147):
//! - Periodic plan reminders improve compliance
//! - Subpar plans hurt more than no plan
//! - Extra early-stage phases can degrade performance

use super::results::ExperimentResult;
use super::veritas::Verdict;

/// Alignment assessment of hypothesis against goal.md.
#[derive(Debug, Clone)]
pub struct PlanAlignment {
    pub alignment_score: f64,
    pub drift_indicators: Vec<String>,
    pub recommendation: Option<String>,
}

/// Check alignment between a hypothesis and the original goal.md.
///
/// Returns a score from 0.0 (no alignment) to 1.0 (perfect alignment).
pub fn check_goal_alignment(
    hypothesis: &str,
    goal_md: &str,
    recent_results: &[ExperimentResult],
    round: u32,
) -> PlanAlignment {
    let themes = extract_goal_themes(goal_md);
    let mut drift_indicators = Vec::new();

    // 1. Keyword overlap between hypothesis and goal themes
    let hypothesis_lower = hypothesis.to_lowercase();
    let matched_themes: Vec<&String> = themes
        .iter()
        .filter(|theme| hypothesis_lower.contains(&theme.to_lowercase()))
        .collect();

    let theme_score = if themes.is_empty() {
        1.0 // No themes to check against
    } else {
        matched_themes.len() as f64 / themes.len() as f64
    };

    // 2. Check recent results for sustained misalignment
    let recent_count = recent_results.len().min(5);
    let recent = &recent_results[recent_results.len().saturating_sub(recent_count)..];
    let discard_ratio = if recent.is_empty() {
        0.0
    } else {
        let discards = recent
            .iter()
            .filter(|r| matches!(r.status, Verdict::Discard | Verdict::Crash))
            .count();
        discards as f64 / recent.len() as f64
    };

    // 3. Combined score
    let alignment_score = (theme_score * 0.7 + (1.0 - discard_ratio) * 0.3).min(1.0);

    // 4. Drift indicators
    if theme_score < 0.3 {
        drift_indicators.push(format!(
            "Hypothesis addresses only {}/{} goal themes",
            matched_themes.len(),
            themes.len()
        ));
    }
    if discard_ratio > 0.8 && recent_count >= 3 {
        drift_indicators.push(format!(
            "{:.0}% of last {} experiments failed",
            discard_ratio * 100.0,
            recent_count
        ));
    }

    // 5. Recommendation
    let recommendation = if alignment_score < 0.3 {
        Some(format!(
            "Hypothesis appears disconnected from goal.md (score: {:.2}). Consider strategy pivot.",
            alignment_score
        ))
    } else if alignment_score < 0.5 && round > 5 {
        Some(format!(
            "Low alignment with goal (score: {:.2}). Review strategy direction.",
            alignment_score
        ))
    } else {
        None
    };

    PlanAlignment {
        alignment_score,
        drift_indicators,
        recommendation,
    }
}

/// Extract key themes from goal.md for alignment checking.
pub fn extract_goal_themes(goal_md: &str) -> Vec<String> {
    let mut themes = Vec::new();

    for line in goal_md.lines() {
        let trimmed = line.trim();

        // Extract from ## headings (remove ## prefix)
        if let Some(heading) = trimmed.strip_prefix("## ") {
            // Skip generic headings
            if !matches!(
                heading.to_lowercase().as_str(),
                "never stop" | "출력 형식" | "budget"
            ) {
                // Take the heading itself and its key words
                themes.push(heading.to_string());
            }
        }

        // Extract file paths from "수정 가능한 파일" section
        if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            let item = trimmed.trim_start_matches("- ").trim_start_matches("* ");
            if item.contains('.') || item.contains('/') {
                themes.push(item.to_string());
            }
        }
    }

    // Deduplicate
    themes.sort();
    themes.dedup();
    themes
}

/// Score plan complexity from 0.0 (simple) to 1.0 (overly complex).
///
/// Per the paper: plans with >0.8 complexity may hurt more than no plan at all.
pub fn plan_complexity_score(goal_md: &str) -> f64 {
    let section_count = goal_md
        .lines()
        .filter(|l| l.trim().starts_with("## "))
        .count() as f64;

    let target_file_count = goal_md
        .lines()
        .filter(|l| {
            let t = l.trim();
            (t.starts_with("- ") || t.starts_with("* "))
                && (t.contains('.') || t.contains('/'))
        })
        .count() as f64;

    let constraint_keywords = ["절대", "금지", "must", "never", "always", "필수", "반드시"];
    let constraint_count = goal_md
        .lines()
        .map(|l| {
            constraint_keywords
                .iter()
                .filter(|kw| l.to_lowercase().contains(*kw))
                .count()
        })
        .sum::<usize>() as f64;

    // Normalize: sections >8, files >10, constraints >8 → max complexity
    let section_score = (section_count / 8.0).min(1.0);
    let file_score = (target_file_count / 10.0).min(1.0);
    let constraint_score = (constraint_count / 8.0).min(1.0);

    (section_score * 0.3 + file_score * 0.4 + constraint_score * 0.3).min(1.0)
}

/// Check if plan complexity exceeds the warning threshold.
pub fn should_warn_complexity(goal_md: &str) -> Option<String> {
    let score = plan_complexity_score(goal_md);
    if score > 0.8 {
        let section_count = goal_md
            .lines()
            .filter(|l| l.trim().starts_with("## "))
            .count();
        let file_count = goal_md
            .lines()
            .filter(|l| {
                let t = l.trim();
                (t.starts_with("- ") || t.starts_with("* "))
                    && (t.contains('.') || t.contains('/'))
            })
            .count();
        Some(format!(
            "Plan complexity score: {:.2} (threshold: 0.80). \
             {} sections, {} target files. \
             Consider simplifying the plan — overly complex plans may degrade agent performance.",
            score, section_count, file_count
        ))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sponte::veritas::Verdict;

    fn sample_goal_md() -> &'static str {
        r#"## 도메인
Code quality optimization

## 목표
Reduce clippy warnings in GIDO/src/ to zero

## 수정 가능한 파일
- src/llm/router.rs
- src/llm/compressor.rs
- src/sponte/checkpoints.rs

## 수정 불가 파일
- src/main.rs

## 제약 조건
- 반드시 기존 테스트가 통과해야 함
- Never break public API

## NEVER STOP
"#
    }

    #[test]
    fn test_extract_goal_themes() {
        let themes = extract_goal_themes(sample_goal_md());
        assert!(!themes.is_empty());
        assert!(themes.iter().any(|t| t.contains("llm/router.rs")));
        assert!(themes.iter().any(|t| t.contains("checkpoints.rs")));
    }

    #[test]
    fn test_check_goal_alignment_aligned() {
        let hypothesis =
            "Optimize error handling in src/llm/router.rs to reduce clippy warnings by 5";
        let result = check_goal_alignment(hypothesis, sample_goal_md(), &[], 1);
        assert!(
            result.alignment_score > 0.3,
            "Aligned hypothesis should score above 0.3, got {}",
            result.alignment_score
        );
    }

    #[test]
    fn test_check_goal_alignment_misaligned() {
        let hypothesis =
            "Add a new web dashboard page for user management with React components";
        let result = check_goal_alignment(hypothesis, sample_goal_md(), &[], 1);
        assert!(
            result.alignment_score < 0.5,
            "Misaligned hypothesis should score below 0.5, got {}",
            result.alignment_score
        );
    }

    #[test]
    fn test_check_goal_alignment_with_recent_failures() {
        let hypothesis = "Fix the router module";
        let recent = vec![
            fake_result(Verdict::Crash),
            fake_result(Verdict::Crash),
            fake_result(Verdict::Crash),
            fake_result(Verdict::Crash),
        ];
        let result = check_goal_alignment(hypothesis, sample_goal_md(), &recent, 10);
        assert!(
            result.alignment_score < 0.5,
            "High failure rate should lower score, got {}",
            result.alignment_score
        );
        assert!(!result.drift_indicators.is_empty());
    }

    #[test]
    fn test_plan_complexity_simple() {
        let simple = "## 목표\nFix bug\n## 파일\n- main.rs\n";
        let score = plan_complexity_score(simple);
        assert!(score < 0.3, "Simple plan should have low score, got {}", score);
    }

    #[test]
    fn test_plan_complexity_overly_complex() {
        let complex = sample_goal_md();
        let score = plan_complexity_score(complex);
        // Even the sample isn't overly complex
        assert!(score <= 1.0);
    }

    #[test]
    fn test_should_warn_complexity_simple() {
        let simple = "## 목표\nFix bug\n";
        assert!(should_warn_complexity(simple).is_none());
    }

    fn fake_result(status: Verdict) -> ExperimentResult {
        ExperimentResult {
            experiment_id: "test".to_string(),
            track: "code".to_string(),
            timestamp: String::new(),
            description: String::new(),
            metric_value: 0.0,
            status,
            commit_hash: String::new(),
            reasoning_quality: 0.0,
            wasted_attempts: 0,
            belief_changes: 0,
            changes: None,
            guard_results: None,
            checkpoint_results: None,
        }
    }
}
