//! MUSE Core Types
//!
//! MUSE 시스템에서 사용하는 핵심 데이터 구조

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 단일 관찰 이벤트
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub event_type: String,
    pub data: serde_json::Value,
}

/// 발견된 반복 패턴
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    pub id: String,
    pub confidence: f64,
    pub occurrences: usize,
}

/// 본능 도메인 (Homunculus 영감)
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum InstinctDomain {
    CodeStyle,
    Testing,
    Git,
    Debugging,
    FileOrg,
    Tooling,
    GidoRules,
}

use std::path::PathBuf;

/// TOML config file structure — maps 1:1 to config.toml sections
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainConfigFile {
    pub version: u32,
    pub domain: DomainInfo,
    pub thresholds: Thresholds,
    pub promotion: PromotionConfig,
}

/// [domain] section in config.toml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainInfo {
    pub name: String,
    pub description: String,
}

/// [thresholds] section in config.toml
/// NOTE: min_occurrences is usize to match Instinct.occurrences type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thresholds {
    pub min_occurrences: usize,
    pub min_confidence: f64,
}

/// [promotion] section in config.toml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromotionConfig {
    pub enabled: bool,
    pub target_key: String,
    pub sync_on_promote: bool,
}

/// Runtime memory domain (constructed from DomainConfigFile + path)
#[derive(Debug, Clone)]
pub struct MemoryDomain {
    pub name: String,
    pub description: String,
    pub path: PathBuf,
    pub thresholds: Thresholds,
    pub promotion: PromotionConfig,
}

// tests는 tests/muse/types_test.rs에 있음
