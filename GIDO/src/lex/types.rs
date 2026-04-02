use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LexContract {
    pub meta: LexMeta,
    #[serde(default)]
    pub artifacts: Vec<LexArtifact>,
    #[serde(default)]
    pub tests: Vec<LexTest>,
    pub constraints: LexConstraints,
    pub whitelist: LexWhitelist,
    #[serde(default)]
    pub findings: Vec<LexFinding>,
    pub verification: LexVerificationReport,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LexMeta {
    pub spec_id: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LexArtifact {
    pub path: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LexTest {
    pub path: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct LexConstraints {
    #[serde(default)]
    pub forbidden_paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct LexWhitelist {
    #[serde(default)]
    pub extensions: Vec<String>,
    #[serde(default)]
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LexFindingKind {
    MissingArtifact,
    MissingTest,
    ConstraintViolation,
    MissingPublicFunction,
    PublicOvershoot,
    ParseError,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LexFinding {
    pub kind: LexFindingKind,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct LexVerificationReport {
    pub passed: bool,
    pub summary: String,
    #[serde(default)]
    pub findings: Vec<LexFinding>,
}
