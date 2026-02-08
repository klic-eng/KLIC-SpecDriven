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

// tests는 tests/muse/types_test.rs에 있음
