//! Security Filter tests

use gido::muse::security::{SecurityFilter, PII_PATTERN};

#[test]
fn test_pii_pattern_detection() {
    let filter = SecurityFilter::new();

    // 이메일 주소
    assert!(filter.contains_pii("user@example.com"));

    // IP 주소
    assert!(filter.contains_pii("192.168.1.1"));

    // API 키 (with colon/equals as per pattern)
    assert!(filter.contains_pii("api_key: sk-proj-12345"));

    // 일반 텍스트
    assert!(!filter.contains_pii("Hello world"));
}

#[test]
fn test_redact_pii() {
    let filter = SecurityFilter::new();

    let text = "Contact user@example.com for api_key: sk-proj-12345";
    let redacted = filter.redact_pii(text);

    assert!(!redacted.contains("user@example.com"));
    assert!(!redacted.contains("sk-proj-12345"));
    assert!(redacted.contains("[REDACTED]"));
}

#[test]
fn test_filter_instinct() {
    let filter = SecurityFilter::new();

    let instinct_text = "My email is admin@test.com and password is secret123";
    let is_safe = filter.is_safe_to_export(instinct_text);

    assert!(!is_safe); // PII 포함
}
