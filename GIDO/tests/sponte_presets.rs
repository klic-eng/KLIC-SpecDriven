use gido::sponte::presets::get_preset;

#[test]
fn test_frontend_preset() {
    let preset = get_preset("frontend").unwrap();
    assert_eq!(preset.name, "frontend");
    assert!(
        preset.metric_command.contains("collect_metrics")
            || preset.metric_command.contains("node")
    );
    assert_eq!(preset.direction, "higher_is_better");
}

#[test]
fn test_sql_preset() {
    let preset = get_preset("sql").unwrap();
    assert_eq!(preset.direction, "lower_is_better");
    assert!(
        preset.extract_pattern.contains("time")
            || preset.extract_pattern.contains("ms")
    );
}

#[test]
fn test_skill_preset() {
    let preset = get_preset("skill").unwrap();
    assert_eq!(preset.direction, "higher_is_better");
    assert!(preset.constraints.iter().any(|c| c.contains("SKILL.md")));
}

#[test]
fn test_list_presets() {
    let all = gido::sponte::presets::list_presets();
    assert!(all.len() >= 5);
    assert!(all.iter().any(|p| p.name == "frontend"));
    assert!(all.iter().any(|p| p.name == "sql"));
    assert!(all.iter().any(|p| p.name == "skill"));
}

#[test]
fn test_unknown_preset_returns_none() {
    assert!(get_preset("nonexistent").is_none());
}
