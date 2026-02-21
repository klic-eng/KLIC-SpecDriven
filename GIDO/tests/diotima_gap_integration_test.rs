//! Integration tests for DiotimaAnalyzer in the context of gap analysis.
//!
//! Since `commands::gap` is not exposed via the library crate, these tests
//! exercise DiotimaAnalyzer directly with requirement tuples that mirror
//! what `analyze_spec()` would produce from a requirements.md file.

use gido::diotima::analyzer::DiotimaAnalyzer;

#[test]
fn test_diotima_analyze_with_gap_style_requirements() {
    // Simulate the (id, priority, is_matched) tuples that analyze_spec builds
    let reqs = vec![
        ("G-SFR-AUTH-001".to_string(), "MUST".to_string(), false),
        ("G-SER-AUTH-001".to_string(), "MUST".to_string(), false),
    ];

    let result = DiotimaAnalyzer::analyze("test-spec", "core", &reqs);

    assert_eq!(result.layers.len(), 6);
    // Layer 0 (Functional) should have G-SFR-AUTH-001
    assert!(
        !result.layers[0].requirement_ids.is_empty(),
        "Functional layer should contain G-SFR-AUTH-001"
    );
    assert!(
        result.layers[0]
            .requirement_ids
            .contains(&"G-SFR-AUTH-001".to_string()),
        "Functional layer should contain G-SFR-AUTH-001"
    );
    // Layer 3 (Security) should have G-SER-AUTH-001
    assert!(
        !result.layers[3].requirement_ids.is_empty(),
        "Security layer should contain G-SER-AUTH-001"
    );
    assert!(
        result.layers[3]
            .requirement_ids
            .contains(&"G-SER-AUTH-001".to_string()),
        "Security layer should contain G-SER-AUTH-001"
    );
}

#[test]
fn test_diotima_analyze_has_six_layers() {
    let reqs = vec![(
        "G-SFR-MIN-001".to_string(),
        "MUST".to_string(),
        true,
    )];

    let result = DiotimaAnalyzer::analyze("minimal-spec", "mvp", &reqs);

    assert_eq!(result.layers.len(), 6);
    assert_eq!(result.spec_name, "minimal-spec");
    // First layer should be unlocked
    assert!(result.layers[0].unlocked);
}

#[test]
fn test_diotima_analyze_unlocking_chain() {
    // All functional reqs matched => layer 0 unlocked with 100%
    // This should unlock layer 1
    let reqs = vec![
        ("G-SFR-FEAT-001".to_string(), "MUST".to_string(), true),
        ("G-SFR-FEAT-002".to_string(), "MUST".to_string(), true),
        ("G-DAR-USER-001".to_string(), "SHOULD".to_string(), false),
    ];

    let result = DiotimaAnalyzer::analyze("chain-spec", "core", &reqs);

    // Layer 0 (Functional) - 100% match, unlocked
    assert!(result.layers[0].unlocked);
    assert_eq!(result.layers[0].match_rate, 100.0);
    // Layer 1 (Data) - unlocked because layer 0 >= 70%
    assert!(result.layers[1].unlocked);
    assert_eq!(result.layers[1].match_rate, 0.0); // G-DAR not matched
    // Layer 2 (NonFunctional) - locked because layer 1 < 70%
    assert!(!result.layers[2].unlocked);
}

#[test]
fn test_diotima_analyze_deficiencies_for_unmatched() {
    let reqs = vec![
        ("G-SFR-AUTH-001".to_string(), "MUST".to_string(), false),
        ("G-SER-SEC-001".to_string(), "SHOULD".to_string(), false),
        ("G-SFR-AUTH-002".to_string(), "MUST".to_string(), true),
    ];

    let result = DiotimaAnalyzer::analyze("deficiency-test", "core", &reqs);

    // Should have 2 deficiencies (one for each unmatched req)
    assert_eq!(result.deficiencies.len(), 2);
    // Verify deficiency IDs
    let def_ids: Vec<&str> = result.deficiencies.iter().map(|d| d.id.as_str()).collect();
    assert!(def_ids.contains(&"DEF-G-SFR-AUTH-001"));
    assert!(def_ids.contains(&"DEF-G-SER-SEC-001"));
}

#[test]
fn test_diotima_analyze_empty_layers_treated_as_complete() {
    // Only functional reqs provided, other layers are empty
    let reqs = vec![(
        "G-SFR-ONLY-001".to_string(),
        "MUST".to_string(),
        true,
    )];

    let result = DiotimaAnalyzer::analyze("empty-layers", "mvp", &reqs);

    // Empty layers should have 100% match rate
    for layer_result in &result.layers {
        if layer_result.is_empty {
            assert_eq!(
                layer_result.match_rate, 100.0,
                "Empty layer {:?} should have 100% match rate",
                layer_result.layer
            );
        }
    }
}
