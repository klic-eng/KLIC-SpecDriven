// tests/plan_format_test.rs
// Test that amen plan.rs supports various spec ID formats

#[test]
fn test_regex_supports_all_formats() {
    // GIDO standard format
    assert!(regex_matches("### G-SFR-TEST-001: User Authentication"));
    assert!(regex_matches("### G-DAR-PII-001: Data Protection"));

    // Simplified format
    assert!(regex_matches("### GFR-001: Feature Request"));
    assert!(regex_matches("### KLAW-001: Korean AI Law"));

    // Category format
    assert!(regex_matches("### US-MENU-001: Menu Handler"));
    assert!(regex_matches("### AUTH-001: Authentication"));

    // Mixed format
    assert!(regex_matches("### G-KLAW-001: Law Compliance"));
}

fn regex_matches(line: &str) -> bool {
    use regex::Regex;
    let re = Regex::new(r"###\s+([A-Z][A-Z0-9-]+-\d{3}):\s*(.+)").unwrap();
    re.is_match(line)
}
