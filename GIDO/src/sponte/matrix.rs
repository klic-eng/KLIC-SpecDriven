//! ASCII Matrix Renderer for Sponte experiment metrics.
//!
//! Converts numerical metric data into spatial ASCII representations
//! so LLMs can pattern-match instead of calculate raw numbers.
//! Based on the principle: "LLMs are pattern matchers, not calculators."

use super::results::ExperimentResult;
use super::veritas::Verdict;

/// ASCII density characters for sparklines, ordered low-to-high.
const SPARK_CHARS: &[char] = &['_', '.', ':', '-', '=', '+', '*', '#', '%', '@'];

/// Map a value into a SPARK_CHARS index, clamping to valid range.
fn normalize_to_index(value: f64, min: f64, max: f64) -> usize {
    if max <= min {
        return SPARK_CHARS.len() / 2;
    }
    let ratio = ((value - min) / (max - min)).clamp(0.0, 1.0);
    (ratio * (SPARK_CHARS.len() - 1) as f64).round() as usize
}

/// Render a horizontal bar: `[#####-----] 50.0%`
fn render_bar(value: f64, max: f64, width: usize) -> String {
    if max <= 0.0 || width == 0 {
        return String::new();
    }
    let filled = ((value / max).clamp(0.0, 1.0) * width as f64).round() as usize;
    let empty = width - filled;
    format!("[{}{}]", "#".repeat(filled), "-".repeat(empty))
}

/// Render a metric timeline as an ASCII sparkline.
///
/// Output example (8 experiments, higher_is_better):
/// ```text
/// trend: .:-=*#%@ (higher=better, 32.10..87.50)
/// K K D K K D K x
/// ```
pub fn render_metric_timeline(results: &[ExperimentResult], direction: &str) -> String {
    if results.is_empty() {
        return "(no data)".to_string();
    }

    let values: Vec<f64> = results.iter().map(|r| r.metric_value).collect();
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

    // Sparkline
    let spark: String = values
        .iter()
        .map(|&v| SPARK_CHARS[normalize_to_index(v, min, max)])
        .collect();

    // Verdict markers
    let markers: String = results
        .iter()
        .map(|r| match r.status {
            Verdict::Keep => 'K',
            Verdict::Discard => 'D',
            Verdict::Crash => 'x',
        })
        .collect::<Vec<_>>()
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            if i == 0 {
                c.to_string()
            } else {
                format!(" {c}")
            }
        })
        .collect();

    let dir_label = if direction == "lower_is_better" {
        "lower=better"
    } else {
        "higher=better"
    };

    format!("trend: {spark} ({dir_label}, {min:.2}..{max:.2})\n{markers}")
}

/// Render a before/after metric comparison as a visual bar.
///
/// Output example:
/// ```text
/// 38.2 [=====>     ] 42.5 (+4.3 ^) higher=better
/// ```
pub fn render_before_after(before: f64, after: f64, direction: &str) -> String {
    if !before.is_finite() || !after.is_finite() {
        return format!("{before} -> {after} (invalid metric data)");
    }
    let lo = before.min(after);
    let hi = before.max(after);
    let padding = (hi - lo).abs().max(1.0) * 0.2;
    let range_min = lo - padding;
    let range_max = hi + padding;
    let range = range_max - range_min;

    let width = 12;
    let before_pos = ((before - range_min) / range * width as f64).round() as usize;
    let after_pos = ((after - range_min) / range * width as f64).round() as usize;

    let mut bar: Vec<char> = vec![' '; width];
    let lo_idx = before_pos.min(after_pos);
    let hi_idx = before_pos.max(after_pos);
    for (i, c) in bar.iter_mut().enumerate() {
        if i >= lo_idx && i <= hi_idx {
            *c = '=';
        }
    }
    // Place markers
    if before_pos < width {
        bar[before_pos] = '|';
    }
    if after_pos < width {
        bar[after_pos] = if after > before { '>' } else { '<' };
    }

    let delta = after - before;
    let delta_str = if delta >= 0.0 {
        format!("+{delta:.1}")
    } else {
        format!("{delta:.1}")
    };

    let is_improvement = match direction {
        "lower_is_better" => after < before,
        _ => after > before,
    };
    let arrow = if is_improvement {
        "^"
    } else if (delta).abs() < 0.001 {
        "="
    } else {
        "v"
    };

    let dir_label = if direction == "lower_is_better" {
        "lower=better"
    } else {
        "higher=better"
    };

    let bar_str: String = bar.into_iter().collect();
    format!("{before:.1} [{bar_str}] {after:.1} ({delta_str} {arrow}) {dir_label}")
}

/// Render a dual-score gauge showing instrument readiness.
///
/// Output example:
/// ```text
/// test_reliability [########|---------] 87.5/80.0 OK
/// ```
pub fn render_dual_score(score: f64, threshold: f64, name: &str, ready: bool) -> String {
    let gauge_max = (threshold * 1.5).max(score * 1.2).max(threshold + 10.0);
    let width = 20;

    let filled = ((score / gauge_max).clamp(0.0, 1.0) * width as f64).round() as usize;
    let thresh_pos = ((threshold / gauge_max).clamp(0.0, 1.0) * width as f64).round() as usize;

    let mut bar: Vec<char> = vec!['-'; width];
    for item in bar.iter_mut().take(filled.min(width)) {
        *item = '#';
    }
    if thresh_pos < width {
        bar[thresh_pos] = '|';
    }

    let status = if ready { "OK" } else { "LOW" };
    let bar_str: String = bar.into_iter().collect();
    format!("{name} [{bar_str}] {score:.1}/{threshold:.1} {status}")
}

/// Render a verdict distribution as a proportional bar chart.
///
/// Output example:
/// ```text
/// KEEP   [########        ] 8
/// DISCARD[####            ] 4
/// CRASH  [##              ] 2
/// ```
pub fn render_verdict_distribution(keeps: usize, discards: usize, crashes: usize) -> String {
    let total = keeps + discards + crashes;
    if total == 0 {
        return "(no experiments)".to_string();
    }

    let width = 16;
    let mut lines = Vec::new();

    for (label, count) in [("KEEP", keeps), ("DISCARD", discards), ("CRASH", crashes)] {
        let filled = (count as f64 / total as f64 * width as f64).round() as usize;
        let empty = width - filled;
        lines.push(format!(
            "{label:<7}[{}{}] {count}",
            "#".repeat(filled),
            " ".repeat(empty)
        ));
    }

    lines.join("\n")
}

/// Render efficiency metrics with a visual bar.
///
/// Output example:
/// ```text
/// rq [======----------] 0.65  waste:3  beliefs:1.2/round
/// ```
pub fn render_efficiency(avg_rq: f64, total_wasted: u32, avg_beliefs: f64) -> String {
    let bar = render_bar(avg_rq.clamp(0.0, 1.0), 1.0, 20);
    format!("rq {bar} {avg_rq:.2}  waste:{total_wasted}  beliefs:{avg_beliefs:.1}/round")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_result(id: &str, metric: f64, status: Verdict) -> ExperimentResult {
        ExperimentResult {
            experiment_id: id.to_string(),
            track: "code".to_string(),
            timestamp: "2026-01-01T00:00:00Z".to_string(),
            description: String::new(),
            metric_value: metric,
            status,
            commit_hash: String::new(),
            reasoning_quality: 0.5,
            wasted_attempts: 0,
            belief_changes: 0,
            changes: None,
            guard_results: None,
            checkpoint_results: None,
        }
    }

    #[test]
    fn test_sparkline_empty() {
        let out = render_metric_timeline(&[], "higher_is_better");
        assert_eq!(out, "(no data)");
    }

    #[test]
    fn test_sparkline_single_value() {
        let r = make_result("EXP-001", 50.0, Verdict::Keep);
        let out = render_metric_timeline(&[r], "higher_is_better");
        assert!(out.starts_with("trend:"));
        assert!(out.contains("50.00..50.00"));
    }

    #[test]
    fn test_sparkline_increasing() {
        let results: Vec<ExperimentResult> = (1..=10)
            .map(|i| make_result(&format!("EXP-{i:03}"), i as f64 * 10.0, Verdict::Keep))
            .collect();
        let out = render_metric_timeline(&results, "higher_is_better");
        // Extract sparkline: text between "trend: " and " ("
        let first_line = out.lines().next().unwrap();
        let spark_start = first_line.find("trend: ").unwrap() + 7;
        let spark_end = first_line.find(" (").unwrap();
        let sparkline = &first_line[spark_start..spark_end];
        // Should be monotonically increasing characters
        let chars: Vec<char> = sparkline.chars().collect();
        for window in chars.windows(2) {
            let i0 = SPARK_CHARS.iter().position(|&c| c == window[0]).unwrap();
            let i1 = SPARK_CHARS.iter().position(|&c| c == window[1]).unwrap();
            assert!(
                i1 >= i0,
                "Expected non-decreasing sparkline, got {:?} at pos {}",
                chars,
                i0
            );
        }
    }

    #[test]
    fn test_before_after_improvement_higher() {
        let out = render_before_after(38.2, 42.5, "higher_is_better");
        assert!(out.contains("38.2"));
        assert!(out.contains("42.5"));
        assert!(out.contains("+4.3"));
        assert!(out.contains("^"));
        assert!(out.contains("higher=better"));
    }

    #[test]
    fn test_before_after_improvement_lower() {
        let out = render_before_after(45.0, 38.2, "lower_is_better");
        assert!(out.contains("45.0"));
        assert!(out.contains("38.2"));
        assert!(out.contains("^")); // lower is improvement
        assert!(out.contains("lower=better"));
    }

    #[test]
    fn test_before_after_regression() {
        let out = render_before_after(42.5, 38.2, "higher_is_better");
        assert!(out.contains("v")); // regression marker
    }

    #[test]
    fn test_before_after_equal() {
        let out = render_before_after(42.5, 42.5, "higher_is_better");
        assert!(out.contains("="));
    }

    #[test]
    fn test_dual_score_ready() {
        let out = render_dual_score(87.5, 80.0, "test_reliability", true);
        assert!(out.contains("test_reliability"));
        assert!(out.contains("87.5"));
        assert!(out.contains("80.0"));
        assert!(out.contains("OK"));
    }

    #[test]
    fn test_dual_score_not_ready() {
        let out = render_dual_score(62.0, 80.0, "test_reliability", false);
        assert!(out.contains("LOW"));
    }

    #[test]
    fn test_verdict_distribution() {
        let out = render_verdict_distribution(8, 4, 2);
        assert!(out.contains("KEEP"));
        assert!(out.contains("DISCARD"));
        assert!(out.contains("CRASH"));
        assert!(out.contains("8"));
        assert!(out.contains("4"));
        assert!(out.contains("2"));
    }

    #[test]
    fn test_verdict_distribution_all_zero() {
        let out = render_verdict_distribution(0, 0, 0);
        assert_eq!(out, "(no experiments)");
    }

    #[test]
    fn test_efficiency_rendering() {
        let out = render_efficiency(0.65, 3, 1.2);
        assert!(out.contains("rq"));
        assert!(out.contains("0.65"));
        assert!(out.contains("waste:3"));
        assert!(out.contains("beliefs:1.2/round"));
    }
}
