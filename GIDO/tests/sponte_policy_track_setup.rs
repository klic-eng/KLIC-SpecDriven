use gido::sponte::metric::{GuardDef, MetricConfig};
use gido::sponte::scaffold::{create_scaffold, PolicyTrackConfig, TrackConfig};
use tempfile::tempdir;

#[test]
fn create_scaffold_writes_policy_goal_and_metric_files() {
    let temp = tempdir().unwrap();

    let config = TrackConfig::Policy(PolicyTrackConfig {
        target_files: vec![
            ".gido/config/constitution.toml".to_string(),
            "GIDO/marketplace/plugins/gido/skills/init/SKILL.md".to_string(),
        ],
        metric_command: "cargo test --test sponte_policy_track_run".to_string(),
        extract_pattern: "(\\d+\\.?\\d*)".to_string(),
        direction: "higher_is_better".to_string(),
        keep_threshold: 0.0,
        strategy_interval: 10,
        frozen_files: vec![".gido/sponte/".to_string()],
        constraints: vec!["minimal diff only".to_string()],
        guards: Vec::<GuardDef>::new(),
    });

    create_scaffold(temp.path(), "ruleset", config).unwrap();

    let base = temp.path().join("policy-ruleset");
    let goal = std::fs::read_to_string(base.join("goal.md")).unwrap();
    let metric = std::fs::read_to_string(base.join("metric.toml")).unwrap();

    assert!(goal.contains("## 도메인\npolicy"));
    assert!(goal.contains("constitution.toml"));
    assert!(goal.contains("minimal diff only"));
    assert!(metric.contains("name = \"policy_quality\""));
    assert!(metric.contains("metric = \"cargo test --test sponte_policy_track_run\""));
}

#[test]
fn policy_track_bootstrap_metric_is_loadable_by_run_flow() {
    let temp = tempdir().unwrap();

    let config = TrackConfig::Policy(PolicyTrackConfig {
        target_files: vec![".gido/config/constitution.toml".to_string()],
        metric_command: "cargo test --test sponte_policy_track_run".to_string(),
        extract_pattern: "(\\d+\\.?\\d*)".to_string(),
        direction: "higher_is_better".to_string(),
        keep_threshold: 0.0,
        strategy_interval: 10,
        frozen_files: vec![],
        constraints: vec!["minimal diff only".to_string()],
        guards: vec![],
    });

    create_scaffold(temp.path(), "ruleset", config).unwrap();

    let metric_path = temp.path().join("policy-ruleset").join("metric.toml");
    let loaded = MetricConfig::load(&metric_path).unwrap();
    assert_eq!(loaded.metric.name, "policy_quality");
}

#[test]
fn policy_track_metric_toml_escapes_raw_user_strings() {
    let temp = tempdir().unwrap();
    let metric_command = "printf \"score: 1\"\n# second line".to_string();
    let extract_pattern = "(score: \"(\\d+)\")".to_string();
    let guard = GuardDef {
        name: "quote\ncheck".to_string(),
        command: "printf 'warn\"ing'\ntrue".to_string(),
        extract_pattern: "(warn\"ing)".to_string(),
        minimum: None,
        maximum: Some(1.0),
    };

    let config = TrackConfig::Policy(PolicyTrackConfig {
        target_files: vec![".gido/config/constitution.toml".to_string()],
        metric_command: metric_command.clone(),
        extract_pattern: extract_pattern.clone(),
        direction: "higher_is_better".to_string(),
        keep_threshold: 0.0,
        strategy_interval: 10,
        frozen_files: vec![],
        constraints: vec!["minimal diff only".to_string()],
        guards: vec![guard.clone()],
    });

    create_scaffold(temp.path(), "ruleset", config).unwrap();

    let metric_path = temp.path().join("policy-ruleset").join("metric.toml");
    let loaded = MetricConfig::load(&metric_path).unwrap();
    let commands = loaded.commands.unwrap();
    let loaded_metric = commands.metric.unwrap();

    assert_eq!(loaded_metric, metric_command);
    assert_eq!(loaded.metric.extract_pattern.unwrap(), extract_pattern);
    assert_eq!(loaded.guards.len(), 1);
    assert_eq!(loaded.guards[0].name, guard.name);
    assert_eq!(loaded.guards[0].command, guard.command);
    assert_eq!(loaded.guards[0].extract_pattern, guard.extract_pattern);
}

