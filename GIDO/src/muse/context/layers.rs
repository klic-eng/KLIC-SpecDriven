//! 6-Layer Context Model
//!
//! Dash 영감의 6계층 컨텍스트 모델 구현

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 6계층 컨텍스트 모델 (Dash 영감)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, Copy)]
pub enum ContextLayer {
    /// Layer 1: 파일 구조, 모듈 관계
    FileStructure,
    /// Layer 2: 코드 패턴 (AST, Git history)
    CodePatterns,
    /// Layer 3: 프로젝트 규칙 (CLAUDE.md, constitution.toml)
    ProjectRules,
    /// Layer 4: 테스트 패턴
    TestPatterns,
    /// Layer 5: 에러 학습
    ErrorLearnings,
    /// Layer 6: 런타임 컨텍스트 (현재 세션)
    RuntimeContext,
}

impl ContextLayer {
    /// 모든 레이어 반환
    pub fn all() -> Vec<ContextLayer> {
        vec![
            ContextLayer::FileStructure,
            ContextLayer::CodePatterns,
            ContextLayer::ProjectRules,
            ContextLayer::TestPatterns,
            ContextLayer::ErrorLearnings,
            ContextLayer::RuntimeContext,
        ]
    }

    /// 문자열로 변환
    pub fn as_str(&self) -> &'static str {
        match self {
            ContextLayer::FileStructure => "file_structure",
            ContextLayer::CodePatterns => "code_patterns",
            ContextLayer::ProjectRules => "project_rules",
            ContextLayer::TestPatterns => "test_patterns",
            ContextLayer::ErrorLearnings => "error_learnings",
            ContextLayer::RuntimeContext => "runtime_context",
        }
    }

    /// 문자열에서 파싱
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "file_structure" => Some(ContextLayer::FileStructure),
            "code_patterns" => Some(ContextLayer::CodePatterns),
            "project_rules" => Some(ContextLayer::ProjectRules),
            "test_patterns" => Some(ContextLayer::TestPatterns),
            "error_learnings" => Some(ContextLayer::ErrorLearnings),
            "runtime_context" => Some(ContextLayer::RuntimeContext),
            _ => None,
        }
    }

    /// 레이어 우선순위 (낮을수록 중요)
    pub fn priority(&self) -> u8 {
        match self {
            ContextLayer::ProjectRules => 1,     // 가장 중요
            ContextLayer::FileStructure => 2,
            ContextLayer::CodePatterns => 3,
            ContextLayer::TestPatterns => 4,
            ContextLayer::ErrorLearnings => 5,
            ContextLayer::RuntimeContext => 6,    // 가장 덜 중요
        }
    }

    /// 레이어 한글 이름
    pub fn korean_name(&self) -> &'static str {
        match self {
            ContextLayer::FileStructure => "파일 구조",
            ContextLayer::CodePatterns => "코드 패턴",
            ContextLayer::ProjectRules => "프로젝트 규칙",
            ContextLayer::TestPatterns => "테스트 패턴",
            ContextLayer::ErrorLearnings => "에러 학습",
            ContextLayer::RuntimeContext => "런타임 컨텍스트",
        }
    }
}

/// 컨텍스트 항목
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextItem {
    pub id: String,
    pub layer: ContextLayer,
    pub content: String,
    pub source: PathBuf,
    pub metadata: ContextMetadata,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 컨텍스트 메타데이터
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextMetadata {
    /// 신뢰도 점수 (0.0 ~ 1.0)
    pub confidence: f64,
    /// 사용 횟수
    pub usage_count: u64,
    /// 마지막 사용 시간
    pub last_used_at: Option<chrono::DateTime<chrono::Utc>>,
    /// 태그
    pub tags: Vec<String>,
    /// 관련 파일 경로
    pub related_files: Vec<PathBuf>,
}

impl Default for ContextMetadata {
    fn default() -> Self {
        Self {
            confidence: 0.5,
            usage_count: 0,
            last_used_at: None,
            tags: Vec::new(),
            related_files: Vec::new(),
        }
    }
}

impl ContextItem {
    /// 새 컨텍스트 항목 생성
    pub fn new(
        id: String,
        layer: ContextLayer,
        content: String,
        source: PathBuf,
    ) -> Self {
        let now = chrono::Utc::now();
        Self {
            id,
            layer,
            content,
            source,
            metadata: ContextMetadata::default(),
            created_at: now,
            updated_at: now,
        }
    }

    /// 컨텐츠 길이 확인 (토큰 제한 고려)
    pub fn token_estimate(&self) -> usize {
        // 대략적인 토큰 추정 (1 토큰 ≈ 4 문자)
        self.content.len() / 4
    }

    /// 관련성 점수 계산
    pub fn relevance_score(&self, query: &str) -> f64 {
        let content_lower = self.content.to_lowercase();
        let query_lower = query.to_lowercase();

        let mut score = self.metadata.confidence;

        // 직접 매칭
        if content_lower.contains(&query_lower) {
            score += 0.3;
        }

        // 사용 빈도 보너스
        let usage_bonus = (self.metadata.usage_count as f64).min(10.0) / 100.0;
        score += usage_bonus;

        // 시간 감쇠 (최근 것일수록 높은 점수)
        if let Some(last_used) = self.metadata.last_used_at {
            let hours_since = (chrono::Utc::now() - last_used).num_hours().max(0) as f64;
            let time_decay = 1.0 / (1.0 + hours_since / 24.0); // 24시간마다 반감
            score *= time_decay;
        }

        score.min(1.0).max(0.0)
    }

    /// 사용 기록
    pub fn record_usage(&mut self) {
        self.metadata.usage_count += 1;
        self.metadata.last_used_at = Some(chrono::Utc::now());
        self.updated_at = chrono::Utc::now();
    }

    /// 신뢰도 업데이트
    pub fn update_confidence(&mut self, new_confidence: f64) {
        self.metadata.confidence = new_confidence.clamp(0.0, 1.0);
        self.updated_at = chrono::Utc::now();
    }
}

/// 컨텍스트 검색 쿼리
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextQuery {
    /// 검색 쿼리
    pub query: String,
    /// 대상 레이어 (비어있으면 모든 레이어)
    pub layers: Vec<ContextLayer>,
    /// 최대 결과 수
    pub max_results: usize,
    /// 최대 토큰 수
    pub max_tokens: usize,
    /// 최소 신뢰도
    pub min_confidence: f64,
}

impl Default for ContextQuery {
    fn default() -> Self {
        Self {
            query: String::new(),
            layers: ContextLayer::all(),
            max_results: 10,
            max_tokens: 8000,
            min_confidence: 0.3,
        }
    }
}

impl ContextQuery {
    /// 새 검색 쿼리 생성
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            ..Default::default()
        }
    }

    /// 특정 레이어로 제한
    pub fn with_layers(mut self, layers: Vec<ContextLayer>) -> Self {
        self.layers = layers;
        self
    }

    /// 최대 결과 수 설정
    pub fn with_max_results(mut self, max: usize) -> Self {
        self.max_results = max;
        self
    }

    /// 최대 토큰 수 설정
    pub fn with_max_tokens(mut self, max: usize) -> Self {
        self.max_tokens = max;
        self
    }

    /// 최소 신뢰도 설정
    pub fn with_min_confidence(mut self, min: f64) -> Self {
        self.min_confidence = min;
        self
    }
}

/// 컨텍스트 검색 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextResult {
    /// 검색된 항목들
    pub items: Vec<ContextItem>,
    /// 총 토큰 수 추정
    pub total_tokens: usize,
    /// 사용된 레이어
    pub layers_used: Vec<ContextLayer>,
    /// 잘린 항목들 (토큰 제한 초과)
    pub truncated: bool,
}

impl ContextResult {
    /// 빈 결과 생성
    pub fn empty() -> Self {
        Self {
            items: Vec::new(),
            total_tokens: 0,
            layers_used: Vec::new(),
            truncated: false,
        }
    }

    /// 결과가 비어있는지 확인
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// 항목 수 반환
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// 포맷된 컨텍스트 생성 (Claude Code용)
    pub fn format_for_claude(&self) -> String {
        if self.is_empty() {
            return String::new();
        }

        let mut output = String::from("## Context\n\n");

        for item in &self.items {
            output.push_str(&format!("### {} ({})\n", item.layer.korean_name(), item.layer.as_str()));
            output.push_str(&format!("**Source:** `{}`\n\n", item.source.display()));
            output.push_str(&format!("{}\n\n", item.content));
        }

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_layer_all() {
        let layers = ContextLayer::all();
        assert_eq!(layers.len(), 6);
    }

    #[test]
    fn test_context_layer_as_str() {
        assert_eq!(ContextLayer::FileStructure.as_str(), "file_structure");
        assert_eq!(ContextLayer::CodePatterns.as_str(), "code_patterns");
    }

    #[test]
    fn test_context_layer_from_str() {
        assert_eq!(ContextLayer::from_str("file_structure"), Some(ContextLayer::FileStructure));
        assert_eq!(ContextLayer::from_str("invalid"), None);
    }

    #[test]
    fn test_context_layer_priority() {
        assert_eq!(ContextLayer::ProjectRules.priority(), 1);
        assert_eq!(ContextLayer::FileStructure.priority(), 2);
        assert_eq!(ContextLayer::RuntimeContext.priority(), 6);
    }

    #[test]
    fn test_context_item_creation() {
        let item = ContextItem::new(
            "test-001".to_string(),
            ContextLayer::ProjectRules,
            "Test content".to_string(),
            PathBuf::from("/path/to/file"),
        );

        assert_eq!(item.id, "test-001");
        assert_eq!(item.layer, ContextLayer::ProjectRules);
        assert_eq!(item.content, "Test content");
    }

    #[test]
    fn test_context_item_token_estimate() {
        let item = ContextItem::new(
            "test".to_string(),
            ContextLayer::FileStructure,
            "A".repeat(100), // 100 문자
            PathBuf::new(),
        );

        // 100 / 4 = 25 토큰 추정
        assert_eq!(item.token_estimate(), 25);
    }

    #[test]
    fn test_context_item_relevance_score() {
        let mut item = ContextItem::new(
            "test".to_string(),
            ContextLayer::ProjectRules,
            "This is about Rust programming".to_string(),
            PathBuf::new(),
        );

        // 직접 매칭
        let score = item.relevance_score("Rust");
        assert!(score > 0.3); // 기본 confidence + 매칭 보너스

        // 사용 기록
        item.record_usage();
        let score2 = item.relevance_score("Rust");
        assert!(score2 > score); // 사용 횟수 증가로 점수 상승
    }

    #[test]
    fn test_context_query_default() {
        let query = ContextQuery::new("test");
        assert_eq!(query.query, "test");
        assert_eq!(query.layers.len(), 6); // 모든 레이어
        assert_eq!(query.max_results, 10);
    }

    #[test]
    fn test_context_query_builder() {
        let query = ContextQuery::new("test")
            .with_layers(vec![ContextLayer::ProjectRules])
            .with_max_results(5)
            .with_max_tokens(4000)
            .with_min_confidence(0.7);

        assert_eq!(query.layers.len(), 1);
        assert_eq!(query.max_results, 5);
        assert_eq!(query.max_tokens, 4000);
        assert_eq!(query.min_confidence, 0.7);
    }

    #[test]
    fn test_context_result_empty() {
        let result = ContextResult::empty();
        assert!(result.is_empty());
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_context_result_format() {
        let mut result = ContextResult::empty();
        result.items.push(ContextItem::new(
            "test".to_string(),
            ContextLayer::ProjectRules,
            "Content here".to_string(),
            PathBuf::from("/path"),
        ));

        let formatted = result.format_for_claude();
        assert!(formatted.contains("## Context"));
        assert!(formatted.contains("프로젝트 규칙"));
        assert!(formatted.contains("Content here"));
    }
}
