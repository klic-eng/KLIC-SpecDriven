//! Integration tests for DeficiencySuggestion generation

use chrono::Utc;
use gido::diotima::suggestions::generate_suggestions;
use gido::diotima::types::*;

fn make_layer(
    layer: DiotimaLayer,
    match_rate: f64,
    unlocked: bool,
    is_empty: bool,
    req_count: usize,
    missing: usize,
) -> LayerResult {
    let matched = req_count - missing;
    LayerResult {
        layer,
        match_rate,
        unlocked,
        requirement_ids: (0..req_count).map(|i| format!("REQ-{:03}", i)).collect(),
        missing_count: missing,
        matched_count: matched,
        is_empty,
    }
}

fn make_deficiency(
    id: &str,
    layer: DiotimaLayer,
    severity: DeficiencySeverity,
    desc: &str,
) -> Deficiency {
    Deficiency {
        id: id.to_string(),
        layer,
        category: "G-SFR".to_string(),
        description: desc.to_string(),
        severity,
        status: DeficiencyStatus::Open,
        discovered_at: Utc::now(),
        resolved_at: None,
    }
}

#[test]
fn test_must_deficiencies_have_priority_1() {
    let analysis = DiotimaAnalysis {
        spec_name: "auth".to_string(),
        current_layer: Some(DiotimaLayer::Functional),
        layers: vec![make_layer(
            DiotimaLayer::Functional,
            60.0,
            true,
            false,
            5,
            2,
        )],
        deficiencies: vec![
            make_deficiency(
                "d1",
                DiotimaLayer::Functional,
                DeficiencySeverity::Must,
                "Login",
            ),
            make_deficiency(
                "d2",
                DiotimaLayer::Functional,
                DeficiencySeverity::Must,
                "Signup",
            ),
        ],
        timestamp: Utc::now(),
        excluded_requirements: vec![],
    };

    let suggestions = generate_suggestions(&analysis);
    let must_suggestions: Vec<_> = suggestions
        .iter()
        .filter(|s| {
            s.suggestion_type == DeficiencySuggestionType::AddRequirement && s.priority == 1
        })
        .collect();
    assert_eq!(must_suggestions.len(), 2);
}

#[test]
fn test_should_may_deficiencies_are_backlog() {
    let analysis = DiotimaAnalysis {
        spec_name: "data".to_string(),
        current_layer: Some(DiotimaLayer::Data),
        layers: vec![make_layer(DiotimaLayer::Data, 80.0, true, false, 5, 1)],
        deficiencies: vec![
            make_deficiency(
                "d1",
                DiotimaLayer::Data,
                DeficiencySeverity::Should,
                "Optimize",
            ),
            make_deficiency(
                "d2",
                DiotimaLayer::Data,
                DeficiencySeverity::May,
                "Nice to have",
            ),
        ],
        timestamp: Utc::now(),
        excluded_requirements: vec![],
    };

    let suggestions = generate_suggestions(&analysis);
    let backlog: Vec<_> = suggestions
        .iter()
        .filter(|s| s.suggestion_type == DeficiencySuggestionType::BacklogDefer)
        .collect();
    assert_eq!(backlog.len(), 2);
    assert!(backlog.iter().all(|s| s.priority == 3));
}

#[test]
fn test_locked_layer_generates_fix_layer_suggestion() {
    let analysis = DiotimaAnalysis {
        spec_name: "sec".to_string(),
        current_layer: Some(DiotimaLayer::Functional),
        layers: vec![
            make_layer(DiotimaLayer::Functional, 50.0, true, false, 4, 2),
            make_layer(DiotimaLayer::Data, 0.0, false, false, 3, 3),
        ],
        deficiencies: vec![make_deficiency(
            "d1",
            DiotimaLayer::Data,
            DeficiencySeverity::Must,
            "Missing data req",
        )],
        timestamp: Utc::now(),
        excluded_requirements: vec![],
    };

    let suggestions = generate_suggestions(&analysis);
    let fix_layer: Vec<_> = suggestions
        .iter()
        .filter(|s| s.suggestion_type == DeficiencySuggestionType::FixLayer)
        .collect();
    assert!(!fix_layer.is_empty());
    assert!(fix_layer[0].description.contains("잠김"));
}

#[test]
fn test_no_deficiencies_no_suggestions() {
    let analysis = DiotimaAnalysis {
        spec_name: "clean".to_string(),
        current_layer: Some(DiotimaLayer::Compliance),
        layers: vec![
            make_layer(DiotimaLayer::Functional, 100.0, true, false, 5, 0),
            make_layer(DiotimaLayer::Data, 100.0, true, true, 0, 0),
        ],
        deficiencies: vec![],
        timestamp: Utc::now(),
        excluded_requirements: vec![],
    };

    let suggestions = generate_suggestions(&analysis);
    assert!(suggestions.is_empty());
}

#[test]
fn test_suggestions_sorted_by_priority_ascending() {
    let analysis = DiotimaAnalysis {
        spec_name: "mixed".to_string(),
        current_layer: Some(DiotimaLayer::Functional),
        layers: vec![make_layer(
            DiotimaLayer::Functional,
            60.0,
            true,
            false,
            4,
            2,
        )],
        deficiencies: vec![
            make_deficiency(
                "d-may",
                DiotimaLayer::Functional,
                DeficiencySeverity::May,
                "Optional",
            ),
            make_deficiency(
                "d-must",
                DiotimaLayer::Functional,
                DeficiencySeverity::Must,
                "Critical",
            ),
        ],
        timestamp: Utc::now(),
        excluded_requirements: vec![],
    };

    let suggestions = generate_suggestions(&analysis);
    assert!(suggestions.len() >= 2);
    // First suggestion should have lower or equal priority (higher importance)
    for i in 0..suggestions.len() - 1 {
        assert!(suggestions[i].priority <= suggestions[i + 1].priority);
    }
}
