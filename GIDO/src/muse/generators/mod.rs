//! MUSE Pattern Generators
//!
//! 감지된 패턴에서 스킬, 규칙, 훅을 자동 생성

pub mod skill;
pub mod rule;
pub mod hook;
pub mod engine;

pub use skill::SkillGenerator;
pub use rule::RuleGenerator;
pub use hook::HookGenerator;
pub use engine::GeneratorEngine;

/// 제안 타입
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SuggestionType {
    /// Claude Code 스킬
    Skill,
    /// CLAUDE.md 규칙
    Rule,
    /// PreToolUse 훅
    Hook,
}

/// 생성된 제안
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Suggestion {
    pub id: String,
    pub suggestion_type: SuggestionType,
    pub title: String,
    pub content: String,
    pub confidence: f64,
    pub source_pattern_id: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl Suggestion {
    /// 새 제안 생성
    pub fn new(
        suggestion_type: SuggestionType,
        title: String,
        content: String,
        confidence: f64,
        source_pattern_id: Option<String>,
    ) -> Self {
        Self {
            id: format!("sug-{}", uuid::Uuid::new_v4()),
            suggestion_type,
            title,
            content,
            confidence,
            source_pattern_id,
            created_at: chrono::Utc::now(),
        }
    }

    /// suggestions.jsonl에 저장 가능한 형식으로 변환
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self)
            .map_err(|e| format!("Failed to serialize suggestion: {}", e))
    }
}

/// 생성기 트레이트
pub trait Generator {
    /// 제안 생성
    fn generate(&self, pattern: &crate::muse::analyzers::AnalyzerResult) -> Vec<Suggestion>;

    /// 생성기 이름
    fn name(&self) -> &str {
        std::any::type_name::<Self>()
    }
}
