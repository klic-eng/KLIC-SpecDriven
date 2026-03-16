use std::fs;
use tempfile::TempDir;

#[test]
fn test_parse_code_metric_definition() {
    let tmp = TempDir::new().unwrap();
    let toml_path = tmp.path().join("metric_definition.toml");
    fs::write(&toml_path, r#"
[metric]
name = "execution_time_ms"
direction = "lower_is_better"
extract_pattern = "execution_time_ms:\\s*(\\d+\\.?\\d*)"
keep_threshold = 0.05
crash_pattern = "ERROR|FATAL|panic"

[commands]
metric = "python eval/run_benchmark.py"

[timeout]
experiment_seconds = 30
"#).unwrap();

    let config = gido::sponte::metric::MetricConfig::load(&toml_path).unwrap();
    assert_eq!(config.metric.name, "execution_time_ms");
    assert_eq!(config.metric.direction, "lower_is_better");
    assert_eq!(config.metric.keep_threshold, 0.05);
    assert_eq!(config.timeout.as_ref().unwrap().experiment_seconds, 30);
}

#[test]
fn test_parse_spec_metric_definition() {
    let tmp = TempDir::new().unwrap();
    let toml_path = tmp.path().join("metric_definition.toml");
    fs::write(&toml_path, r#"
[metric]
name = "spec_quality"
direction = "higher_is_better"
keep_threshold = 0.0

[weights]
trust_plus = 0.40
ears_compliance = 0.30
completeness = 0.20
constitution = 0.10

[commands]
trust_plus = "gido spec validate --trust5 --json"
ears = "gido spec validate --ears --json"
gap = "gido analyze gap --json"
constitution = "gido check compliance --json"
"#).unwrap();

    let config = gido::sponte::metric::MetricConfig::load(&toml_path).unwrap();
    assert_eq!(config.metric.name, "spec_quality");
    assert_eq!(config.metric.direction, "higher_is_better");
    let weights = config.weights.unwrap();
    assert!((weights.trust_plus - 0.40).abs() < 0.001);
    assert!((weights.ears_compliance - 0.30).abs() < 0.001);
    assert!(config.commands.as_ref().unwrap().trust_plus.is_some());
}

#[test]
fn test_verdict_keep_lower_is_better() {
    use gido::sponte::veritas::{Verdict, judge};

    let result = judge(Some(10.0), 8.0, "lower_is_better", 0.0);
    assert_eq!(result, Verdict::Keep);
}

#[test]
fn test_verdict_discard_no_improvement() {
    use gido::sponte::veritas::{Verdict, judge};

    let result = judge(Some(10.0), 10.0, "lower_is_better", 0.0);
    assert_eq!(result, Verdict::Discard);
}

#[test]
fn test_verdict_discard_worse() {
    use gido::sponte::veritas::{Verdict, judge};

    let result = judge(Some(10.0), 12.0, "lower_is_better", 0.0);
    assert_eq!(result, Verdict::Discard);
}

#[test]
fn test_verdict_keep_higher_is_better() {
    use gido::sponte::veritas::{Verdict, judge};

    let result = judge(Some(0.7), 0.8, "higher_is_better", 0.0);
    assert_eq!(result, Verdict::Keep);
}

#[test]
fn test_verdict_keep_threshold() {
    use gido::sponte::veritas::{Verdict, judge};

    // 1% improvement, but threshold is 5%
    let result = judge(Some(100.0), 99.0, "lower_is_better", 0.05);
    assert_eq!(result, Verdict::Discard);

    // 6% improvement, threshold 5%
    let result = judge(Some(100.0), 94.0, "lower_is_better", 0.05);
    assert_eq!(result, Verdict::Keep);
}

#[test]
fn test_extract_metric_from_log() {
    use gido::sponte::veritas_code::extract_metric;

    let log = "Running benchmark...\nexecution_time_ms: 42.5\nDone.";
    let pattern = r"execution_time_ms:\s*(\d+\.?\d*)";
    let result = extract_metric(log, pattern).unwrap();
    assert!((result - 42.5).abs() < 0.001);
}

#[test]
fn test_extract_metric_crash_pattern() {
    use gido::sponte::veritas_code::check_crash;

    let log = "Running...\nERROR: segfault\n";
    assert!(check_crash(log, "ERROR|FATAL|panic"));

    let clean_log = "Running...\nexecution_time_ms: 42.5\nDone.";
    assert!(!check_crash(clean_log, "ERROR|FATAL|panic"));
}
