//! SkillMaturity evaluation
//!
//! Evaluates skill maturity across 4 layers (Phase 1: 0-3)
//! based on instinct data.

use super::types::{
    DeficiencySeverity, SkillDeficiency, SkillLayer, SkillLayerResult, SkillMaturity,
};
use crate::muse::instincts::Instinct;

/// Evaluate skill maturity for a given skill by analysing its related instincts.
///
/// Layer scoring:
/// - Layer 0 (Trigger): Based on instinct count (occurrences > 0 means trigger works)
/// - Layer 1 (Accuracy): Based on average confidence across instincts
/// - Layer 2 (Coverage): Based on diversity of evidence / domains
/// - Layer 3 (Efficiency): Based on occurrence frequency (higher = more efficient)
pub fn evaluate_skill_maturity(skill_name: &str, instincts: &[Instinct]) -> SkillMaturity {
    // Filter instincts related to this skill (domain or action contains skill name)
    let related: Vec<&Instinct> = instincts
        .iter()
        .filter(|i| {
            i.category.contains(skill_name)
                || i.action.to_lowercase().contains(&skill_name.to_lowercase())
                || i.id.contains(skill_name)
        })
        .collect();

    let mut layers = Vec::new();
    let mut deficiencies = Vec::new();

    // Layer 0: Trigger — do instincts exist and fire?
    let trigger_score = if related.is_empty() {
        0.0
    } else {
        let firing = related.iter().filter(|i| i.occurrences > 0).count();
        (firing as f64 / related.len() as f64) * 100.0
    };
    layers.push(SkillLayerResult {
        layer: SkillLayer::Trigger,
        score: trigger_score,
        details: format!(
            "{}/{} instincts with occurrences > 0",
            related.iter().filter(|i| i.occurrences > 0).count(),
            related.len()
        ),
    });
    if trigger_score < 50.0 {
        deficiencies.push(SkillDeficiency {
            layer: SkillLayer::Trigger,
            description: format!(
                "트리거 매칭 정확도 낮음 ({:.0}%) — 인스팅트 부족 또는 미발동",
                trigger_score
            ),
            severity: if trigger_score < 20.0 {
                DeficiencySeverity::Must
            } else {
                DeficiencySeverity::Should
            },
        });
    }

    // Layer 1: Accuracy — average confidence
    let accuracy_score = if related.is_empty() {
        0.0
    } else {
        let avg_conf: f64 =
            related.iter().map(|i| i.confidence).sum::<f64>() / related.len() as f64;
        (avg_conf * 100.0).min(100.0)
    };
    layers.push(SkillLayerResult {
        layer: SkillLayer::Accuracy,
        score: accuracy_score,
        details: format!(
            "Average confidence: {:.2}",
            if related.is_empty() {
                0.0
            } else {
                related.iter().map(|i| i.confidence).sum::<f64>() / related.len() as f64
            }
        ),
    });
    if accuracy_score < 50.0 {
        deficiencies.push(SkillDeficiency {
            layer: SkillLayer::Accuracy,
            description: format!(
                "사용자 수락률/신뢰도 낮음 ({:.0}%) — 인스팅트 신뢰도 개선 필요",
                accuracy_score
            ),
            severity: DeficiencySeverity::Should,
        });
    }

    // Layer 2: Coverage — domain/evidence diversity
    let coverage_score = if related.is_empty() {
        0.0
    } else {
        let unique_domains: std::collections::HashSet<&str> =
            related.iter().map(|i| i.category.as_str()).collect();
        let domain_factor = (unique_domains.len() as f64).min(5.0) / 5.0;
        let evidence_factor =
            related.iter().filter(|i| !i.evidence.is_empty()).count() as f64 / related.len() as f64;
        ((domain_factor * 0.5 + evidence_factor * 0.5) * 100.0).min(100.0)
    };
    layers.push(SkillLayerResult {
        layer: SkillLayer::Coverage,
        score: coverage_score,
        details: format!(
            "Domain diversity + evidence coverage: {:.0}%",
            coverage_score
        ),
    });
    if coverage_score < 30.0 {
        deficiencies.push(SkillDeficiency {
            layer: SkillLayer::Coverage,
            description: format!(
                "엣지케이스 대응 부족 ({:.0}%) — 도메인 다양성 또는 증거 부족",
                coverage_score
            ),
            severity: DeficiencySeverity::May,
        });
    }

    // Layer 3: Efficiency — occurrence frequency
    let efficiency_score = if related.is_empty() {
        0.0
    } else {
        let total_occ: usize = related.iter().map(|i| i.occurrences).sum();
        let avg_occ = total_occ as f64 / related.len() as f64;
        // Normalize: 10+ occurrences avg = 100%
        (avg_occ / 10.0 * 100.0).min(100.0)
    };
    layers.push(SkillLayerResult {
        layer: SkillLayer::Efficiency,
        score: efficiency_score,
        details: format!(
            "Average occurrences: {:.1}",
            if related.is_empty() {
                0.0
            } else {
                related.iter().map(|i| i.occurrences).sum::<usize>() as f64 / related.len() as f64
            }
        ),
    });
    if efficiency_score < 30.0 {
        deficiencies.push(SkillDeficiency {
            layer: SkillLayer::Efficiency,
            description: format!(
                "실행 빈도 낮음 ({:.0}%) — 스킬 사용 빈도 증가 필요",
                efficiency_score
            ),
            severity: DeficiencySeverity::May,
        });
    }

    // Overall score = weighted average
    let overall_score = layers.iter().map(|l| l.score).sum::<f64>() / layers.len() as f64;

    SkillMaturity {
        skill_name: skill_name.to_string(),
        overall_score,
        layers,
        deficiencies,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::instincts::{Instinct, InstinctSource};
    use chrono::Utc;

    fn make_instinct(id: &str, domain: &str, confidence: f64, occurrences: usize) -> Instinct {
        Instinct {
            id: id.to_string(),
            category: domain.to_string(),
            memory_domain: "skills".to_string(),
            trigger: "test-trigger".to_string(),
            action: "test-action".to_string(),
            confidence,
            occurrences,
            evidence: "some evidence".to_string(),
            source: InstinctSource::AutoDiscovered,
            created_at: Utc::now(),
            last_used: None,
        }
    }

    #[test]
    fn test_empty_instincts_returns_zero_scores() {
        let maturity = evaluate_skill_maturity("test-skill", &[]);
        assert_eq!(maturity.overall_score, 0.0);
        assert_eq!(maturity.layers.len(), 4);
        for layer in &maturity.layers {
            assert_eq!(layer.score, 0.0);
        }
    }

    #[test]
    fn test_high_confidence_instincts() {
        let instincts = vec![
            make_instinct("i-1", "test-skill", 0.95, 15),
            make_instinct("i-2", "test-skill", 0.90, 12),
        ];

        let maturity = evaluate_skill_maturity("test-skill", &instincts);
        assert!(maturity.overall_score > 50.0);
        assert!(maturity.layers[1].score > 80.0); // Accuracy should be high
    }

    #[test]
    fn test_no_occurrences_low_trigger() {
        let instincts = vec![make_instinct("i-1", "test-skill", 0.8, 0)];

        let maturity = evaluate_skill_maturity("test-skill", &instincts);
        assert_eq!(maturity.layers[0].score, 0.0); // Trigger = 0
        assert!(maturity
            .deficiencies
            .iter()
            .any(|d| d.layer == SkillLayer::Trigger));
    }

    #[test]
    fn test_unrelated_instincts_ignored() {
        let instincts = vec![make_instinct("i-1", "other-domain", 0.9, 10)];

        let maturity = evaluate_skill_maturity("test-skill", &instincts);
        assert_eq!(maturity.overall_score, 0.0);
    }

    #[test]
    fn test_four_layers_present() {
        let instincts = vec![make_instinct("i-1", "my-skill", 0.7, 5)];
        let maturity = evaluate_skill_maturity("my-skill", &instincts);
        assert_eq!(maturity.layers.len(), 4);
        assert_eq!(maturity.layers[0].layer, SkillLayer::Trigger);
        assert_eq!(maturity.layers[1].layer, SkillLayer::Accuracy);
        assert_eq!(maturity.layers[2].layer, SkillLayer::Coverage);
        assert_eq!(maturity.layers[3].layer, SkillLayer::Efficiency);
    }
}
