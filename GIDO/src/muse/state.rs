//! Storage State Machine
//!
//! JSONL과 Markdown의 동기화 상태를 관리

use chrono::{DateTime, Utc, SecondsFormat};
use serde::{Deserialize, Serialize};

/// 저장소 상태 머신
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StorageState {
    /// 신규 관찰 - Hook에서 새로 관찰됨
    FreshObservation {
        timestamp: DateTime<Utc>,
        event_type: String,
    },

    /// 세션 요약 - 세션 종료 시 LLM 요약
    SessionSummary {
        date: String,
        observation_count: usize,
        key_patterns: Vec<String>,
    },

    /// 사람 편집 - 사용자가 Markdown 직접 수정
    HumanEdit {
        file: MarkdownFile,
        markdown_dirty: bool, // true = Markdown이 JSONL보다 새로움
    },

    /// 패턴 승격 - 패턴 수락 3회 → instincts/로 승격
    PatternPromotion {
        pattern_id: String,
        confidence: f64,
    },
}

/// Markdown 파일 타입
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MarkdownFile {
    Soul,
    Memory,
    Heartbeat,
}

impl MarkdownFile {
    pub fn path(&self, base_dir: &std::path::Path) -> std::path::PathBuf {
        match self {
            MarkdownFile::Soul => base_dir.join("soul.md"),
            MarkdownFile::Memory => base_dir.join("memory.md"),
            MarkdownFile::Heartbeat => base_dir.join("heartbeat.md"),
        }
    }
}
