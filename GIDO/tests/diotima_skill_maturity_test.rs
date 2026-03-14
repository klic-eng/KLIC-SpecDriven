//! Integration tests for SkillMaturity evaluation

use chrono::Utc;
use gido::diotima::skill_maturity::evaluate_skill_maturity;
use gido::diotima::types::SkillLayer;
use gido::muse::instincts::{Instinct, InstinctSource};

fn make_instinct(
    id: &str,
    domain: &str,
    confidence: f64,
    occurrences: usize,
    evidence: &str,
) -> Instinct {
    Instinct {
        id: id.to_string(),
        category: domain.to_string(),
        memory_domain: "skills".to_string(),
        trigger: "test-trigger".to_string(),
        action: "test-action".to_string(),
        confidence,
        occurrences,
        evidence: evidence.to_string(),
        source: InstinctSource::AutoDiscovered,
        created_at: Utc::now(),
        last_used: None,
    }
}

#[test]
fn test_no_instincts_all_zero() {
    let maturity = evaluate_skill_maturity("rust-error-handling", &[]);
    assert_eq!(maturity.skill_name, "rust-error-handling");
    assert_eq!(maturity.overall_score, 0.0);
    assert_eq!(maturity.layers.len(), 4);
    for layer in &maturity.layers {
        assert_eq!(layer.score, 0.0);
    }
    // Should have deficiencies for low scores
    assert!(!maturity.deficiencies.is_empty());
}

#[test]
fn test_high_maturity_skill() {
    let instincts = vec![
        make_instinct("i1", "error-handling", 0.95, 20, "src/lib.rs:42"),
        make_instinct("i2", "error-handling", 0.90, 15, "src/main.rs:10"),
        make_instinct("i3", "error-handling", 0.85, 12, "src/api.rs:30"),
    ];

    let maturity = evaluate_skill_maturity("error-handling", &instincts);
    assert!(
        maturity.overall_score > 50.0,
        "High maturity skill should score > 50"
    );

    // Trigger: all have occurrences > 0
    assert_eq!(maturity.layers[0].score, 100.0);
    // Accuracy: avg conf ~0.9 → 90%
    assert!(maturity.layers[1].score > 80.0);
}

#[test]
fn test_layer_order() {
    let instincts = vec![make_instinct("i1", "my-skill", 0.5, 1, "")];
    let maturity = evaluate_skill_maturity("my-skill", &instincts);

    assert_eq!(maturity.layers[0].layer, SkillLayer::Trigger);
    assert_eq!(maturity.layers[1].layer, SkillLayer::Accuracy);
    assert_eq!(maturity.layers[2].layer, SkillLayer::Coverage);
    assert_eq!(maturity.layers[3].layer, SkillLayer::Efficiency);
}

#[test]
fn test_low_trigger_generates_deficiency() {
    let instincts = vec![make_instinct("i1", "dormant-skill", 0.8, 0, "")];
    let maturity = evaluate_skill_maturity("dormant-skill", &instincts);

    assert_eq!(maturity.layers[0].score, 0.0); // No occurrences
    let trigger_def = maturity
        .deficiencies
        .iter()
        .find(|d| d.layer == SkillLayer::Trigger);
    assert!(trigger_def.is_some());
    assert!(trigger_def.unwrap().description.contains("트리거"));
}

#[test]
fn test_unrelated_instincts_filtered() {
    let instincts = vec![
        make_instinct("i1", "other-domain", 0.9, 10, "lots of evidence"),
        make_instinct("i2", "another-thing", 0.8, 5, "more evidence"),
    ];

    let maturity = evaluate_skill_maturity("target-skill", &instincts);
    assert_eq!(maturity.overall_score, 0.0);
}

#[test]
fn test_efficiency_scales_with_occurrences() {
    let low_occ = vec![make_instinct("i1", "eff-skill", 0.8, 1, "evidence")];
    let high_occ = vec![make_instinct("i1", "eff-skill", 0.8, 15, "evidence")];

    let low_maturity = evaluate_skill_maturity("eff-skill", &low_occ);
    let high_maturity = evaluate_skill_maturity("eff-skill", &high_occ);

    assert!(high_maturity.layers[3].score > low_maturity.layers[3].score);
}

#[test]
fn test_coverage_benefits_from_evidence() {
    let no_evidence = vec![make_instinct("i1", "cov-skill", 0.8, 5, "")];
    let with_evidence = vec![make_instinct("i1", "cov-skill", 0.8, 5, "src/lib.rs:42")];

    let no_ev_maturity = evaluate_skill_maturity("cov-skill", &no_evidence);
    let with_ev_maturity = evaluate_skill_maturity("cov-skill", &with_evidence);

    assert!(with_ev_maturity.layers[2].score > no_ev_maturity.layers[2].score);
}
