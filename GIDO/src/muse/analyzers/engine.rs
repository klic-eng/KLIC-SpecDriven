//! Integrated Analysis Engine
//!
//! 여러 분석기를 조합하여 종합 패턴 분석 수행

use super::{Analyzer, AnalyzerResult};
use super::{JaccardAnalyzer, GspAnalyzer, ErrorAnalyzer};
use serde_json::Value;

/// 통합 분석 엔진
pub struct AnalysisEngine {
    /// Jaccard 분석기
    jaccard: JaccardAnalyzer,
    /// GSP 분석기
    gsp: GspAnalyzer,
    /// 에러 분석기
    error: ErrorAnalyzer,
    /// 최소 신뢰도
    min_confidence: f64,
}

impl AnalysisEngine {
    /// 새 엔진 생성 (기본 설정)
    pub fn new() -> Self {
        Self {
            jaccard: JaccardAnalyzer::default(),
            gsp: GspAnalyzer::default(),
            error: ErrorAnalyzer::default(),
            min_confidence: 0.5,
        }
    }

    /// 최소 신뢰도 설정
    pub fn with_min_confidence(mut self, min_confidence: f64) -> Self {
        self.min_confidence = min_confidence;
        self
    }

    /// Jaccard 임계값 설정
    pub fn with_jaccard_threshold(mut self, threshold: f64) -> Self {
        self.jaccard = JaccardAnalyzer::new(threshold);
        self
    }

    /// GSP 최소 지지도 설정
    pub fn with_gsp_support(mut self, min_support: usize) -> Self {
        self.gsp = GspAnalyzer::new(min_support);
        self
    }

    /// 모든 분석기 실행
    pub fn analyze_all(&self, data: &Value) -> Vec<AnalyzerResult> {
        let mut all_results = Vec::new();

        // Jaccard
        all_results.extend(self.jaccard.analyze(data));

        // GSP
        all_results.extend(self.gsp.analyze(data));

        // Error
        all_results.extend(self.error.analyze(data));

        // 신뢰도 필터링
        self.filter_by_confidence(&all_results)
    }

    /// 신뢰도 필터링
    pub fn filter_by_confidence(&self, results: &[AnalyzerResult]) -> Vec<AnalyzerResult> {
        results
            .iter()
            .filter(|r| r.confidence() >= self.min_confidence)
            .cloned()
            .collect()
    }

    /// 결과 중복 제거
    pub fn deduplicate(&self, results: Vec<AnalyzerResult>) -> Vec<AnalyzerResult> {
        let mut seen = std::collections::HashSet::new();
        results
            .into_iter()
            .filter(|r| seen.insert(r.id().to_string()))
            .collect()
    }
}

impl Default for AnalysisEngine {
    fn default() -> Self {
        Self::new()
    }
}
