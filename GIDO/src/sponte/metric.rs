use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct MetricConfig {
    pub metric: MetricDef,
    pub weights: Option<SpecWeights>,
    pub commands: Option<CommandsDef>,
    pub timeout: Option<TimeoutDef>,
}

#[derive(Debug, Deserialize)]
pub struct MetricDef {
    pub name: String,
    pub direction: String,
    #[serde(default)]
    pub extract_pattern: Option<String>,
    #[serde(default)]
    pub keep_threshold: f64,
    #[serde(default)]
    pub crash_pattern: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SpecWeights {
    pub trust_plus: f64,
    pub ears_compliance: f64,
    pub completeness: f64,
    pub constitution: f64,
}

#[derive(Debug, Deserialize)]
pub struct CommandsDef {
    pub metric: Option<String>,
    pub trust_plus: Option<String>,
    pub ears: Option<String>,
    pub gap: Option<String>,
    pub constitution: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TimeoutDef {
    pub experiment_seconds: u64,
}

impl MetricConfig {
    pub fn load(path: &Path) -> Result<Self, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("metric_definition.toml 읽기 실패: {e}"))?;
        toml::from_str(&content)
            .map_err(|e| format!("metric_definition.toml 파싱 실패: {e}"))
    }
}
