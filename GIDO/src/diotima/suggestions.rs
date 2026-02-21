//! DeficiencySuggestion generator
//!
//! Generates actionable suggestions from DiotimaAnalysis results.

use super::types::{
    DeficiencySeverity, DeficiencySuggestion, DeficiencySuggestionType, DiotimaAnalysis,
};

/// Generate suggestions from a completed Diotima analysis.
///
/// Rules:
/// - Must + Open → `AddRequirement` (priority 1)
/// - Locked layer with deficiencies → `FixLayer` (resolve lower layers first)
/// - Should/May → `BacklogDefer` (priority 3)
/// - Layer with few requirements (non-empty but < 3 matched) → `AddRequirement`
pub fn generate_suggestions(analysis: &DiotimaAnalysis) -> Vec<DeficiencySuggestion> {
    let mut suggestions = Vec::new();

    // 1. Process deficiencies by severity
    for def in &analysis.deficiencies {
        match def.severity {
            DeficiencySeverity::Must => {
                suggestions.push(DeficiencySuggestion {
                    suggestion_type: DeficiencySuggestionType::AddRequirement,
                    layer: def.layer,
                    category: def.category.clone(),
                    description: format!(
                        "MUST 요구사항 미해소: {} — 즉시 구현 필요",
                        def.description
                    ),
                    priority: 1,
                    related_deficiency_ids: vec![def.id.clone()],
                });
            }
            DeficiencySeverity::Should | DeficiencySeverity::May => {
                suggestions.push(DeficiencySuggestion {
                    suggestion_type: DeficiencySuggestionType::BacklogDefer,
                    layer: def.layer,
                    category: def.category.clone(),
                    description: format!(
                        "{} 요구사항 미해소: {} — 백로그 이관 권고",
                        if def.severity == DeficiencySeverity::Should {
                            "SHOULD"
                        } else {
                            "MAY"
                        },
                        def.description
                    ),
                    priority: 3,
                    related_deficiency_ids: vec![def.id.clone()],
                });
            }
        }
    }

    // 2. Check for locked layers with deficiencies
    for layer_result in &analysis.layers {
        if !layer_result.unlocked && layer_result.missing_count > 0 {
            // Find the first unlocked layer below that is not at 100%
            let blocking_layer = analysis
                .layers
                .iter()
                .filter(|lr| lr.layer.order() < layer_result.layer.order())
                .filter(|lr| !lr.is_empty && lr.match_rate < 70.0)
                .min_by(|a, b| a.layer.order().cmp(&b.layer.order()));

            let desc = if let Some(blocker) = blocking_layer {
                format!(
                    "{} 레이어 잠김 — 먼저 {} 레이어(매치율 {:.0}%)를 해결하세요",
                    layer_result.layer.label_kr(),
                    blocker.layer.label_kr(),
                    blocker.match_rate
                )
            } else {
                format!(
                    "{} 레이어 잠김 — 하위 레이어를 먼저 해결하세요",
                    layer_result.layer.label_kr()
                )
            };

            // Collect deficiency IDs in this locked layer
            let related_ids: Vec<String> = analysis
                .deficiencies
                .iter()
                .filter(|d| d.layer == layer_result.layer)
                .map(|d| d.id.clone())
                .collect();

            suggestions.push(DeficiencySuggestion {
                suggestion_type: DeficiencySuggestionType::FixLayer,
                layer: layer_result.layer,
                category: String::new(),
                description: desc,
                priority: 2,
                related_deficiency_ids: related_ids,
            });
        }
    }

    // 3. Check for layers with few requirements (non-empty, unlocked, < 3 matched)
    for layer_result in &analysis.layers {
        if layer_result.unlocked
            && !layer_result.is_empty
            && layer_result.matched_count < 3
            && layer_result.matched_count < layer_result.requirement_ids.len()
        {
            suggestions.push(DeficiencySuggestion {
                suggestion_type: DeficiencySuggestionType::AddRequirement,
                layer: layer_result.layer,
                category: String::new(),
                description: format!(
                    "{} 레이어 요구사항 부족 (구현 {}/전체 {}) — 카테고리 보강 권고",
                    layer_result.layer.label_kr(),
                    layer_result.matched_count,
                    layer_result.requirement_ids.len()
                ),
                priority: 2,
                related_deficiency_ids: vec![],
            });
        }
    }

    // Sort by priority (lower = higher priority)
    suggestions.sort_by_key(|s| s.priority);

    suggestions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diotima::types::{Deficiency, DeficiencyStatus, DiotimaLayer, LayerResult};
    use chrono::Utc;

    fn make_analysis(layers: Vec<LayerResult>, deficiencies: Vec<Deficiency>) -> DiotimaAnalysis {
        DiotimaAnalysis {
            spec_name: "test-spec".to_string(),
            current_layer: Some(DiotimaLayer::Functional),
            layers,
            deficiencies,
            timestamp: Utc::now(),
            excluded_requirements: vec![],
        }
    }

    fn make_deficiency(id: &str, layer: DiotimaLayer, severity: DeficiencySeverity) -> Deficiency {
        Deficiency {
            id: id.to_string(),
            layer,
            category: "G-SFR".to_string(),
            description: format!("Deficiency {}", id),
            severity,
            status: DeficiencyStatus::Open,
            discovered_at: Utc::now(),
            resolved_at: None,
        }
    }

    #[test]
    fn test_must_deficiency_generates_add_requirement() {
        let analysis = make_analysis(
            vec![LayerResult {
                layer: DiotimaLayer::Functional,
                match_rate: 50.0,
                unlocked: true,
                requirement_ids: vec!["G-SFR-001".into(), "G-SFR-002".into()],
                missing_count: 1,
                matched_count: 1,
                is_empty: false,
            }],
            vec![make_deficiency(
                "d-001",
                DiotimaLayer::Functional,
                DeficiencySeverity::Must,
            )],
        );

        let suggestions = generate_suggestions(&analysis);
        assert!(!suggestions.is_empty());

        let first = &suggestions[0];
        assert_eq!(
            first.suggestion_type,
            DeficiencySuggestionType::AddRequirement
        );
        assert_eq!(first.priority, 1);
    }

    #[test]
    fn test_should_deficiency_generates_backlog_defer() {
        let analysis = make_analysis(
            vec![LayerResult {
                layer: DiotimaLayer::Data,
                match_rate: 80.0,
                unlocked: true,
                requirement_ids: vec!["G-DAR-001".into()],
                missing_count: 0,
                matched_count: 1,
                is_empty: false,
            }],
            vec![make_deficiency(
                "d-002",
                DiotimaLayer::Data,
                DeficiencySeverity::Should,
            )],
        );

        let suggestions = generate_suggestions(&analysis);
        let backlog = suggestions
            .iter()
            .find(|s| s.suggestion_type == DeficiencySuggestionType::BacklogDefer);
        assert!(backlog.is_some());
        assert_eq!(backlog.unwrap().priority, 3);
    }

    #[test]
    fn test_locked_layer_generates_fix_layer() {
        let analysis = make_analysis(
            vec![
                LayerResult {
                    layer: DiotimaLayer::Functional,
                    match_rate: 50.0,
                    unlocked: true,
                    requirement_ids: vec!["G-SFR-001".into()],
                    missing_count: 1,
                    matched_count: 0,
                    is_empty: false,
                },
                LayerResult {
                    layer: DiotimaLayer::Data,
                    match_rate: 0.0,
                    unlocked: false,
                    requirement_ids: vec!["G-DAR-001".into()],
                    missing_count: 1,
                    matched_count: 0,
                    is_empty: false,
                },
            ],
            vec![make_deficiency(
                "d-003",
                DiotimaLayer::Data,
                DeficiencySeverity::Must,
            )],
        );

        let suggestions = generate_suggestions(&analysis);
        let fix = suggestions
            .iter()
            .find(|s| s.suggestion_type == DeficiencySuggestionType::FixLayer);
        assert!(fix.is_some());
        assert!(fix.unwrap().description.contains("잠김"));
    }

    #[test]
    fn test_empty_analysis_produces_no_suggestions() {
        let analysis = make_analysis(vec![], vec![]);
        let suggestions = generate_suggestions(&analysis);
        assert!(suggestions.is_empty());
    }

    #[test]
    fn test_suggestions_sorted_by_priority() {
        let analysis = make_analysis(
            vec![LayerResult {
                layer: DiotimaLayer::Functional,
                match_rate: 80.0,
                unlocked: true,
                requirement_ids: vec!["G-SFR-001".into()],
                missing_count: 1,
                matched_count: 1,
                is_empty: false,
            }],
            vec![
                make_deficiency("d-a", DiotimaLayer::Functional, DeficiencySeverity::May),
                make_deficiency("d-b", DiotimaLayer::Functional, DeficiencySeverity::Must),
            ],
        );

        let suggestions = generate_suggestions(&analysis);
        assert!(suggestions.len() >= 2);
        assert!(suggestions[0].priority <= suggestions[1].priority);
    }
}
