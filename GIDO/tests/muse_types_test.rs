#[test]
fn test_domain_config_file_from_toml() {
    let toml_str = r#"
version = 1

[domain]
name = "skills"
description = "Code pattern learning"

[thresholds]
min_occurrences = 500
min_confidence = 0.95

[promotion]
enabled = true
target_key = "muse-skills"
sync_on_promote = true
"#;
    let config: gido::muse::types::DomainConfigFile = toml::from_str(toml_str).unwrap();
    assert_eq!(config.version, 1);
    assert_eq!(config.domain.name, "skills");
    assert_eq!(config.thresholds.min_occurrences, 500);
    assert_eq!(config.thresholds.min_confidence, 0.95);
    assert_eq!(config.promotion.target_key, "muse-skills");
    assert!(config.promotion.enabled);
    assert!(config.promotion.sync_on_promote);
}
