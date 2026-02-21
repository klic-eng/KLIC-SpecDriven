use gido::diotima::types::{classify_requirement, CycleThreshold, DiotimaLayer};

#[test]
fn test_classify_g_sfr_to_functional() {
    let result = classify_requirement("G-SFR-AUTH-001");
    assert_eq!(result, Some(DiotimaLayer::Functional));
}

#[test]
fn test_classify_g_cor_const_to_compliance_not_security() {
    // C1 critical fix: G-COR-CONST must map to Compliance, not Security
    let result = classify_requirement("G-COR-CONST-001");
    assert_eq!(result, Some(DiotimaLayer::Compliance));
}

#[test]
fn test_classify_g_cor_to_security() {
    let result = classify_requirement("G-COR-LIC-001");
    assert_eq!(result, Some(DiotimaLayer::Security));
}

#[test]
fn test_classify_g_bir_api_to_data() {
    let result = classify_requirement("G-BIR-API-001");
    assert_eq!(result, Some(DiotimaLayer::Data));
}

#[test]
fn test_classify_g_snr_perf_to_nonfunctional() {
    let result = classify_requirement("G-SNR-PERF-001");
    assert_eq!(result, Some(DiotimaLayer::NonFunctional));
}

#[test]
fn test_classify_g_snr_sec_to_security() {
    let result = classify_requirement("G-SNR-SEC-001");
    assert_eq!(result, Some(DiotimaLayer::Security));
}

#[test]
fn test_excluded_prefixes_return_none() {
    assert_eq!(classify_requirement("G-PMR-SCHED-001"), None);
    assert_eq!(classify_requirement("G-PSR-EDU-001"), None);
}

#[test]
fn test_unknown_prefix_returns_none() {
    assert_eq!(classify_requirement("G-XYZ-001"), None);
    assert_eq!(classify_requirement("UNKNOWN"), None);
}

#[test]
fn test_layer_order() {
    assert_eq!(DiotimaLayer::Functional.order(), 0);
    assert_eq!(DiotimaLayer::Data.order(), 1);
    assert_eq!(DiotimaLayer::NonFunctional.order(), 2);
    assert_eq!(DiotimaLayer::Security.order(), 3);
    assert_eq!(DiotimaLayer::Verification.order(), 4);
    assert_eq!(DiotimaLayer::Compliance.order(), 5);
}

#[test]
fn test_threshold_from_tier_mvp() {
    let threshold = CycleThreshold::from_tier("mvp");
    assert_eq!(threshold.minimum_match_rate, 1.0);
    assert_eq!(threshold.layers_required, vec![
        DiotimaLayer::Functional,
        DiotimaLayer::Security,
        DiotimaLayer::Verification,
        DiotimaLayer::Compliance,
    ]);
}

#[test]
fn test_threshold_from_tier_rfp() {
    let threshold = CycleThreshold::from_tier("rfp");
    assert_eq!(threshold.minimum_match_rate, 0.5);
    assert_eq!(threshold.layers_required, vec![
        DiotimaLayer::Functional,
    ]);
}
