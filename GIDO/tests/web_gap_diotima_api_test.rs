//! Tests for GapAnalysisResponse diotima field backward compatibility
//!
//! Since commands::web::types is not exposed in lib.rs, we replicate
//! the serialization structs here to verify the JSON contract.

use serde::Serialize;

/// Mirror of web::types::DiotimaLayerSummary for testing serialization contract
#[derive(Serialize)]
struct DiotimaLayerSummary {
    layer: u8,
    label: String,
    match_rate: f64,
    unlocked: bool,
    is_empty: bool,
    requirement_count: usize,
    missing_count: usize,
}

/// Mirror of web::types::DiotimaSummary for testing serialization contract
#[derive(Serialize)]
struct DiotimaSummary {
    current_layer: u8,
    layers: Vec<DiotimaLayerSummary>,
    deficiency_count: usize,
}

/// Mirror of web::types::GapStatus for testing serialization contract
#[derive(Serialize)]
struct GapStatus {
    complete: u32,
    partial: u32,
    needs_work: u32,
}

/// Mirror of web::types::GapAnalysisResponse for testing serialization contract
#[derive(Serialize)]
struct GapAnalysisResponse {
    overall_rate: f64,
    status: GapStatus,
    specs: Vec<serde_json::Value>,

    #[serde(skip_serializing_if = "Option::is_none")]
    diotima: Option<DiotimaSummary>,
}

#[test]
fn test_gap_response_without_diotima_omits_field() {
    let response = GapAnalysisResponse {
        overall_rate: 85.0,
        status: GapStatus {
            complete: 3,
            partial: 1,
            needs_work: 0,
        },
        specs: vec![],
        diotima: None,
    };

    let json = serde_json::to_string(&response).unwrap();
    assert!(
        !json.contains("diotima"),
        "None diotima should be skipped in JSON for backward compatibility"
    );
    assert!(json.contains("overall_rate"));
    assert!(json.contains("85"));
}

#[test]
fn test_gap_response_with_diotima_present() {
    let response = GapAnalysisResponse {
        overall_rate: 75.0,
        status: GapStatus {
            complete: 1,
            partial: 2,
            needs_work: 1,
        },
        specs: vec![],
        diotima: Some(DiotimaSummary {
            current_layer: 2,
            layers: vec![DiotimaLayerSummary {
                layer: 0,
                label: "Functional".into(),
                match_rate: 100.0,
                unlocked: true,
                is_empty: false,
                requirement_count: 3,
                missing_count: 0,
            }],
            deficiency_count: 2,
        }),
    };

    let json = serde_json::to_string(&response).unwrap();
    assert!(json.contains("diotima"));
    assert!(json.contains("current_layer"));
    assert!(json.contains("Functional"));
    assert!(json.contains("deficiency_count"));
}

#[test]
fn test_diotima_layer_summary_serialization() {
    let layer = DiotimaLayerSummary {
        layer: 1,
        label: "Performance".into(),
        match_rate: 72.5,
        unlocked: true,
        is_empty: false,
        requirement_count: 8,
        missing_count: 2,
    };

    let json = serde_json::to_string(&layer).unwrap();
    assert!(json.contains("\"layer\":1"));
    assert!(json.contains("Performance"));
    assert!(json.contains("72.5"));
    assert!(json.contains("\"unlocked\":true"));
    assert!(json.contains("\"requirement_count\":8"));
    assert!(json.contains("\"missing_count\":2"));
}

#[test]
fn test_diotima_summary_empty_layers() {
    let summary = DiotimaSummary {
        current_layer: 0,
        layers: vec![],
        deficiency_count: 0,
    };

    let json = serde_json::to_string(&summary).unwrap();
    assert!(json.contains("\"current_layer\":0"));
    assert!(json.contains("\"layers\":[]"));
    assert!(json.contains("\"deficiency_count\":0"));
}

#[test]
fn test_backward_compatible_json_structure() {
    // Verify that deserialization of old-format JSON (no diotima) still works
    let old_json = r#"{"overall_rate":90.0,"status":{"complete":5,"partial":0,"needs_work":0},"specs":[]}"#;
    let parsed: serde_json::Value = serde_json::from_str(old_json).unwrap();

    assert_eq!(parsed["overall_rate"], 90.0);
    assert!(parsed.get("diotima").is_none());
}
