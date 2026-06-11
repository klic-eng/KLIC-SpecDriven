use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarnessConfig {
    pub goal: String,
    pub scope: Vec<String>,
    pub metric: MetricConfig,
    pub guard: Option<GuardConfig>,
    pub harness: Option<HarnessSealConfig>,
    pub max_iterations: u32,
    #[serde(default = "default_plateau")]
    pub plateau_patience: u32,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricConfig {
    pub command: String,
    #[serde(default)]
    pub direction: MetricDirection,
    #[serde(default = "default_extract_pattern")]
    pub extract_pattern: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MetricDirection {
    #[default]
    LowerIsBetter,
    HigherIsBetter,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardConfig {
    pub command: String,
    #[serde(default = "default_guard_mode")]
    pub mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarnessSealConfig {
    pub sealed: Vec<String>,
}

fn default_plateau() -> u32 {
    15
}
fn default_timeout() -> u64 {
    600
}
fn default_extract_pattern() -> String {
    r"[\d.]+".to_string()
}
fn default_guard_mode() -> String {
    "block".to_string()
}

impl HarnessConfig {
    pub fn load(path: &Path) -> Result<Self, String> {
        let is_real_file = path
            .symlink_metadata()
            .map(|metadata| metadata.file_type().is_file())
            .unwrap_or(false);
        if !is_real_file {
            return Err(format!(
                "harness 설정 파일이 실제 파일이 아님: {}",
                path.display()
            ));
        }

        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("harness 설정 파일 읽기 실패: {e}"))?;
        let config: HarnessConfig =
            toml::from_str(&content).map_err(|e| format!("harness 설정 파싱 실패: {e}"))?;
        config.validate()?;
        Ok(config)
    }

    pub fn is_higher_better(&self) -> bool {
        self.metric.direction == MetricDirection::HigherIsBetter
    }

    fn validate(&self) -> Result<(), String> {
        if self.max_iterations == 0 {
            return Err("max_iterations는 1 이상이어야 함".to_string());
        }
        if self.scope.is_empty() {
            return Err("scope에 최소 1개 패턴 필요".to_string());
        }
        if self.plateau_patience == 0 {
            return Err("plateau_patience는 1 이상이어야 함".to_string());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_minimal_config() {
        let toml = r#"
goal = "Shrink bundle below 200KB"
scope = ["src/**/*.ts"]
max_iterations = 10

[metric]
command = "wc -c < dist/bundle.js"
"#;
        let config: HarnessConfig = toml::from_str(toml).unwrap();
        assert_eq!(config.goal, "Shrink bundle below 200KB");
        assert_eq!(config.scope, vec!["src/**/*.ts"]);
        assert_eq!(config.max_iterations, 10);
        assert_eq!(config.plateau_patience, 15);
        assert_eq!(config.timeout_seconds, 600);
        assert!(config.guard.is_none());
        assert!(config.harness.is_none());
        assert!(!config.is_higher_better());
    }

    #[test]
    fn test_parse_full_config() {
        let toml = r#"
goal = "Improve test coverage"
scope = ["src/**/*.rs", "tests/**/*.rs"]
max_iterations = 50
plateau_patience = 20
timeout_seconds = 1200

[metric]
command = "cargo tarpaulin --skip-clean"
direction = "higher_is_better"
extract_pattern = "\\d+\\.\\d+%"

[guard]
command = "cargo test"
mode = "block"

[harness]
sealed = ["Cargo.toml", "tests/**"]
"#;
        let config: HarnessConfig = toml::from_str(toml).unwrap();
        assert!(config.is_higher_better());
        assert!(config.guard.is_some());
        assert!(config.harness.is_some());
        assert_eq!(
            config.harness.unwrap().sealed,
            vec!["Cargo.toml", "tests/**"]
        );
    }

    #[test]
    fn test_validate_rejects_zero_iterations() {
        let toml = r#"
goal = "test"
scope = ["src/**/*.rs"]
max_iterations = 0

[metric]
command = "echo 1"
"#;
        let config: HarnessConfig = toml::from_str(toml).unwrap();
        assert!(
            config.validate().is_err(),
            "max_iterations=0 should fail validation"
        );
    }

    #[test]
    fn test_validate_rejects_empty_scope() {
        let toml = r#"
goal = "test"
scope = []
max_iterations = 10

[metric]
command = "echo 1"
"#;
        let config: HarnessConfig = toml::from_str(toml).unwrap();
        assert!(
            config.validate().is_err(),
            "empty scope should fail validation"
        );
    }

    #[cfg(unix)]
    #[test]
    fn load_rejects_symlinked_config_file() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(
            outside.path(),
            r#"
goal = "test"
scope = ["src/**/*.rs"]
max_iterations = 10

[metric]
command = "echo 1"
"#,
        )
        .unwrap();
        let config_path = dir.path().join("harness.toml");
        std::os::unix::fs::symlink(outside.path(), &config_path).unwrap();

        assert!(HarnessConfig::load(&config_path).is_err());
    }

    #[test]
    fn test_direction_enum() {
        // TOML value context에서 파싱
        let toml = r#"command = "echo" direction = "higher_is_better""#;
        // 실제 MetricConfig에서 테스트
        let toml_higher = r#"
command = "echo"
direction = "higher_is_better"
"#;
        let config: MetricConfig = toml::from_str(toml_higher).unwrap();
        assert_eq!(config.direction, MetricDirection::HigherIsBetter);

        let toml_lower = r#"
command = "echo"
direction = "lower_is_better"
"#;
        let config: MetricConfig = toml::from_str(toml_lower).unwrap();
        assert_eq!(config.direction, MetricDirection::LowerIsBetter);
    }
}
