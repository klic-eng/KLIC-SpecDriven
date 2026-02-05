// tests/code_quality_metrics.rs
use gido::code_quality::{TRUSTScore, MetricValue};

#[test]
fn test_trust_score_calculation() {
    let test_score = MetricValue::Percentage(85.0);
    let refactor_score = MetricValue::Percentage(70.0);
    let usability_score = MetricValue::Percentage(90.0);
    let security_score = MetricValue::Percentage(95.0);
    let time_score = MetricValue::Score(4);

    let trust = TRUSTScore {
        test: test_score,
        refactor: refactor_score,
        usability: usability_score,
        security: security_score,
        time: time_score,
    };

    let overall = trust.calculate_overall();
    assert_eq!(overall, 85.0); // Weighted: (85*0.25 + 70*0.20 + 90*0.20 + 95*0.25 + 80*0.10)
}

#[test]
fn test_metric_value_to_percentage() {
    let percentage = MetricValue::Percentage(75.0);
    assert_eq!(percentage.to_percentage(), 75.0);

    let score = MetricValue::Score(4);
    assert_eq!(score.to_percentage(), 80.0); // 4/5 = 80%
}
