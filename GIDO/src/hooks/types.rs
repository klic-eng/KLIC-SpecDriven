//! Hook Infrastructure Types
//!
//! Claude Code 호환 이벤트 후킹 시스템의 핵심 타입

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 후킹 가능한 이벤트 타입 (Claude Code 호환)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event")]
pub enum HookEvent {
    UserPromptSubmit { timestamp: DateTime<Utc>, prompt: String },
    PreToolUse { timestamp: DateTime<Utc>, tool_name: String },
    PostToolUse { timestamp: DateTime<Utc>, tool_name: String, output: String },
    Stop { timestamp: DateTime<Utc> },
}

/// 단일 훅 정의
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hook {
    pub id: String,
    pub name: String,
    pub matcher: Matcher,
    pub script: String,
}

/// 훅 실행 조건 매처
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Matcher {
    Regex { pattern: String },
    EventEquals { event: String },
    Always,
}

impl Matcher {
    /// 입력 문자열이 매처 조건에 맞는지 확인
    pub fn matches(&self, input: &str) -> bool {
        match self {
            Matcher::Regex { pattern } => {
                // 정규식 라이브러리 사용
                regex::Regex::new(pattern)
                    .map(|re| re.is_match(input))
                    .unwrap_or(false)
            }
            Matcher::EventEquals { event } => input == event,
            Matcher::Always => true,
        }
    }

    /// Matcher 생성 헬퍼
    pub fn regex(pattern: &str) -> Result<Self, regex::Error> {
        // 패턴 유효성 검사
        regex::Regex::new(pattern)?;
        Ok(Matcher::Regex {
            pattern: pattern.to_string(),
        })
    }

    pub fn event_equals(event: &str) -> Self {
        Matcher::EventEquals {
            event: event.to_string(),
        }
    }

    pub fn always() -> Self {
        Matcher::Always
    }
}
