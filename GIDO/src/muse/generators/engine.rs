//! Integrated Generator Engine
//!
//! 여러 생성기를 조합하여 패턴에서 제안 생성

use super::{Generator, Suggestion, SuggestionType};
use super::{HookGenerator, RuleGenerator, SkillGenerator, SpecDeficiencyGenerator};
use crate::gido_paths;
use crate::muse::analyzers::AnalyzerResult;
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

            let uri = format!("{}{}", crate::muse::scopes::ScopeRegistry::MUSE_SUGGESTION, i);
            let content = json_value.to_string();
            self.store
                .put_and_commit(&uri, &uri, content.as_bytes(), vec![])
                .await?;
        }

        Ok(())
    }

    /// suggestions.jsonl에서 로드
    pub async fn load_suggestions(&self) -> Result<Vec<Suggestion>, String> {
        let values = self.store.get_json_by_scope(crate::muse::scopes::ScopeRegistry::MUSE_SUGGESTION).await?;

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
    pub async fn accept_suggestion(&self, _id: &str) -> Result<(), String> {
        // TODO: Phase 5 (Feedback)에서 구현
        Ok(())
    }

    /// 제안 거부
    pub async fn reject_suggestion(&self, _id: &str) -> Result<(), String> {
        // TODO: Phase 5 (Feedback)에서 구현
        Ok(())
    }
}

impl Default for GeneratorEngine {
    fn default() -> Self {
        // For backward compatibility, create store from default path
        let path = gido_paths::muse_memvid();
        let store = MuseStore::open_or_create(path).unwrap_or_else(|_| {
            // Fallback to creating in temp if default path fails
            let tmp = std::env::temp_dir().join("gido_muse_default.muse");
            MuseStore::create(tmp).unwrap()
        });
        Self::new(Arc::new(store))
    }
}
