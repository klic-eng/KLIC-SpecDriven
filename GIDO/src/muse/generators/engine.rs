//! Integrated Generator Engine
//!
//! 여러 생성기를 조합하여 패턴에서 제안 생성

use super::{Generator, Suggestion, SuggestionType};
use super::{HookGenerator, RuleGenerator, SkillGenerator, SpecDeficiencyGenerator};
use crate::muse::analyzers::AnalyzerResult;
use crate::muse::feedback::{Feedback, FeedbackAction, FeedbackStore};
use crate::muse::memvid_store::MuseStore;
use serde_json::Value;
use std::sync::Arc;

/// 통합 생성기 엔진
pub struct GeneratorEngine {
    /// 스킬 생성기
    skill: SkillGenerator,
    /// 규칙 생성기
    rule: RuleGenerator,
    /// 훅 생성기
    hook: HookGenerator,
    /// 스펙 결핍 생성기
    spec_deficiency: SpecDeficiencyGenerator,
    /// memvid store
    store: Arc<MuseStore>,
}

impl GeneratorEngine {
    /// 새 엔진 생성
    pub fn new(store: Arc<MuseStore>) -> Self {
        Self {
            skill: SkillGenerator::new(),
            rule: RuleGenerator::default(),
            hook: HookGenerator::new(),
            spec_deficiency: SpecDeficiencyGenerator::new(),
            store,
        }
    }

    /// 공유 MUSE store로 엔진 생성
    pub fn from_shared_store() -> Result<Self, String> {
        crate::muse::shared_store::shared_muse_store().map(Self::new)
    }

    /// 모든 생성기 실행
    pub fn generate_all(&self, patterns: &[AnalyzerResult]) -> Vec<Suggestion> {
        let mut all_suggestions = Vec::new();

        for pattern in patterns {
            // 각 생성기에서 제안 생성
            all_suggestions.extend(self.skill.generate(pattern));
            all_suggestions.extend(self.rule.generate(pattern));
            all_suggestions.extend(self.hook.generate(pattern));
            all_suggestions.extend(self.spec_deficiency.generate(pattern));
        }

        all_suggestions
    }

    /// 타입별 필터링
    pub fn filter_by_type<'a>(
        &self,
        suggestions: &'a [Suggestion],
        s_type: SuggestionType,
    ) -> Vec<&'a Suggestion> {
        suggestions
            .iter()
            .filter(|s| s.suggestion_type == s_type)
            .collect()
    }

    /// suggestions.jsonl에 저장
    pub async fn save_suggestions(&self, suggestions: &[Suggestion]) -> Result<(), String> {
        for (i, suggestion) in suggestions.iter().enumerate() {
            // Convert Suggestion to serde_json::Value
            let json_value: Value = serde_json::to_value(suggestion)
                .map_err(|e| format!("Failed to serialize suggestion: {}", e))?;

            let uri = format!(
                "{}{}",
                crate::muse::scopes::ScopeRegistry::MUSE_SUGGESTION,
                i
            );
            let content = json_value.to_string();
            self.store
                .put_and_commit(&uri, &uri, content.as_bytes(), vec![])
                .await?;
        }

        Ok(())
    }

    /// suggestions.jsonl에서 로드
    pub async fn load_suggestions(&self) -> Result<Vec<Suggestion>, String> {
        let values = self
            .store
            .get_json_by_scope(crate::muse::scopes::ScopeRegistry::MUSE_SUGGESTION)
            .await?;

        // Convert serde_json::Value back to Suggestion
        let mut suggestions = Vec::new();
        for value in values {
            let suggestion: Suggestion = serde_json::from_value(value)
                .map_err(|e| format!("Failed to deserialize suggestion: {}", e))?;
            suggestions.push(suggestion);
        }

        Ok(suggestions)
    }

    /// 제안 수락
    pub async fn accept_suggestion(&self, id: &str) -> Result<(), String> {
        self.record_suggestion_feedback(id, FeedbackAction::Accept)
            .await
    }

    /// 제안 거부
    pub async fn reject_suggestion(&self, id: &str) -> Result<(), String> {
        self.record_suggestion_feedback(id, FeedbackAction::Reject)
            .await
    }

    async fn record_suggestion_feedback(
        &self,
        id: &str,
        action: FeedbackAction,
    ) -> Result<(), String> {
        let suggestion_exists = self
            .load_suggestions()
            .await?
            .into_iter()
            .any(|suggestion| suggestion.id == id);

        if !suggestion_exists {
            return Err(format!("Suggestion {id} not found"));
        }

        let feedback = Feedback::new(id.to_string(), action, None);
        FeedbackStore::from_arc(Arc::clone(&self.store))
            .save(&feedback)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn test_engine() -> (TempDir, GeneratorEngine) {
        let dir = TempDir::new().unwrap();
        let store = MuseStore::create(dir.path().join("muse.muse")).unwrap();
        (dir, GeneratorEngine::new(Arc::new(store)))
    }

    fn test_suggestion(id: &str) -> Suggestion {
        Suggestion {
            id: id.to_string(),
            suggestion_type: SuggestionType::Skill,
            title: "Test suggestion".to_string(),
            content: "Use this skill".to_string(),
            confidence: 0.8,
            source_pattern_id: None,
            created_at: chrono::Utc::now(),
        }
    }

    #[tokio::test]
    async fn accept_suggestion_records_feedback() {
        let (_dir, engine) = test_engine();
        let suggestion = test_suggestion("sug-accept");
        engine
            .save_suggestions(std::slice::from_ref(&suggestion))
            .await
            .unwrap();

        engine.accept_suggestion(&suggestion.id).await.unwrap();

        let feedback = FeedbackStore::from_arc(Arc::clone(&engine.store))
            .load_for_suggestion(&suggestion.id)
            .await
            .unwrap();
        assert_eq!(feedback.len(), 1);
        assert_eq!(feedback[0].action, FeedbackAction::Accept);
    }

    #[tokio::test]
    async fn reject_suggestion_records_feedback() {
        let (_dir, engine) = test_engine();
        let suggestion = test_suggestion("sug-reject");
        engine
            .save_suggestions(std::slice::from_ref(&suggestion))
            .await
            .unwrap();

        engine.reject_suggestion(&suggestion.id).await.unwrap();

        let feedback = FeedbackStore::from_arc(Arc::clone(&engine.store))
            .load_for_suggestion(&suggestion.id)
            .await
            .unwrap();
        assert_eq!(feedback.len(), 1);
        assert_eq!(feedback[0].action, FeedbackAction::Reject);
    }

    #[tokio::test]
    async fn accept_suggestion_rejects_unknown_id() {
        let (_dir, engine) = test_engine();

        let err = engine.accept_suggestion("missing").await.unwrap_err();

        assert_eq!(err, "Suggestion missing not found");
    }
}
