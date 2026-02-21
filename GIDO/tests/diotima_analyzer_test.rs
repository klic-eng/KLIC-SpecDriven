use gido::diotima::analyzer::DiotimaAnalyzer;
use gido::diotima::types::DiotimaLayer;

fn mock_requirements() -> Vec<(String, String, bool)> {
    vec![
        ("G-SFR-AUTH-001".into(), "MUST".into(), true),
        ("G-SFR-AUTH-002".into(), "MUST".into(), true),
        ("G-SFR-AUTH-003".into(), "SHOULD".into(), false),
        ("G-DAR-USER-001".into(), "MUST".into(), true),
        ("G-SER-AUTH-001".into(), "MUST".into(), false),
        ("G-SER-AUTH-002".into(), "SHOULD".into(), false),
    ]
}

#[test]
fn test_layer0_functional_analysis() {
    let reqs = mock_requirements();
    let analysis = DiotimaAnalyzer::analyze("test-spec", "core", &reqs);
    let layer0 = &analysis.layers[0];
    assert_eq!(layer0.layer, DiotimaLayer::Functional);
    assert_eq!(layer0.matched_count, 2);
    assert_eq!(layer0.missing_count, 1);
}

#[test]
fn test_empty_layer_auto_unlocks() {
    let reqs = vec![
        ("G-SFR-001".into(), "MUST".into(), true),
        ("G-DAR-001".into(), "MUST".into(), true),
        ("G-SER-001".into(), "MUST".into(), true),
    ];
    let analysis = DiotimaAnalyzer::analyze("test-spec", "rfp", &reqs);
    let layer2 = &analysis.layers[2]; // NonFunctional
    assert!(layer2.is_empty);
    assert_eq!(layer2.match_rate, 100.0);
    assert!(layer2.unlocked);
}

#[test]
fn test_excluded_requirements_tracked() {
    let reqs = vec![
        ("G-SFR-001".into(), "MUST".into(), true),
        ("G-PMR-SCHED-001".into(), "SHOULD".into(), false),
    ];
    let analysis = DiotimaAnalyzer::analyze("test-spec", "mvp", &reqs);
    assert!(analysis
        .excluded_requirements
        .contains(&"G-PMR-SCHED-001".to_string()));
}

#[test]
fn test_current_layer_reflects_highest_unlocked() {
    // All functional + data matched => layers 0-1 complete, empty layers auto-pass,
    // so current_layer should be high (all unlocked).
    let reqs = vec![
        ("G-SFR-001".into(), "MUST".into(), true),
        ("G-SFR-002".into(), "MUST".into(), true),
        ("G-SFR-003".into(), "MUST".into(), true),
        ("G-DAR-001".into(), "MUST".into(), true),
    ];
    let analysis = DiotimaAnalyzer::analyze("test-spec", "rfp", &reqs);
    // All layers should be unlocked (populated ones are 100%, empty ones auto-pass)
    // current_layer should be at least NonFunctional (order 2)
    assert!(
        analysis
            .current_layer
            .map(|l| l.order())
            .unwrap_or(0)
            >= 2
    );
}

#[test]
fn test_tier_limits_analysis_scope() {
    let reqs = vec![
        ("G-SFR-001".into(), "MUST".into(), true),
        ("G-TER-001".into(), "MUST".into(), false),
    ];
    let analysis = DiotimaAnalyzer::analyze("test-spec", "mvp", &reqs);
    // Verify that Verification layer (order 4) exists in analysis
    let ver_layer = analysis
        .layers
        .iter()
        .find(|l| l.layer == DiotimaLayer::Verification);
    assert!(ver_layer.is_some());
    // The CycleThreshold for MVP requires Verification
    let threshold = gido::diotima::types::CycleThreshold::from_tier("mvp");
    assert!(threshold
        .layers_required
        .contains(&DiotimaLayer::Verification));
}

#[test]
fn test_unlock_blocks_on_low_match_rate() {
    // Functional layer: 1 matched out of 3 => 33% < 70% threshold
    // So Data layer (and beyond) should NOT be unlocked
    let reqs = vec![
        ("G-SFR-001".into(), "MUST".into(), true),
        ("G-SFR-002".into(), "MUST".into(), false),
        ("G-SFR-003".into(), "MUST".into(), false),
        ("G-DAR-001".into(), "MUST".into(), true),
    ];
    let analysis = DiotimaAnalyzer::analyze("test-spec", "core", &reqs);
    let layer0 = &analysis.layers[0];
    assert!(layer0.unlocked);
    assert!(layer0.match_rate < 70.0);

    let layer1 = &analysis.layers[1]; // Data
    assert!(!layer1.unlocked);
}

#[test]
fn test_deficiencies_generated_for_unmatched() {
    let reqs = mock_requirements();
    let analysis = DiotimaAnalyzer::analyze("test-spec", "core", &reqs);
    // 3 unmatched: G-SFR-AUTH-003, G-SER-AUTH-001, G-SER-AUTH-002
    assert_eq!(analysis.deficiencies.len(), 3);

    let sfr_def = analysis
        .deficiencies
        .iter()
        .find(|d| d.id == "DEF-G-SFR-AUTH-003");
    assert!(sfr_def.is_some());
    let sfr_def = sfr_def.unwrap();
    assert_eq!(sfr_def.layer, DiotimaLayer::Functional);
    assert_eq!(
        sfr_def.severity,
        gido::diotima::types::DeficiencySeverity::Should
    );
}

#[test]
fn test_all_matched_current_layer_is_compliance() {
    let reqs = vec![
        ("G-SFR-001".into(), "MUST".into(), true),
        ("G-DAR-001".into(), "MUST".into(), true),
        ("G-SER-001".into(), "MUST".into(), true),
        ("G-TER-001".into(), "MUST".into(), true),
        ("G-STR-001".into(), "MUST".into(), true),
    ];
    let analysis = DiotimaAnalyzer::analyze("test-spec", "product", &reqs);
    // All matched + empty layers auto-pass => all unlocked
    // current_layer should be the highest: Compliance
    assert_eq!(analysis.current_layer, Some(DiotimaLayer::Compliance));
}
