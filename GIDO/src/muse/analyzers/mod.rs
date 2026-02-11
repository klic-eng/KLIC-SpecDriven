//! MUSE Pattern Analyzers
//!
//! 관찰 데이터에서 반복 패턴을 감지하는 분석 엔진

pub mod jaccard;
pub mod gsp;
pub mod error_;
pub mod engine;

pub use jaccard::JaccardAnalyzer;
pub use gsp::GspAnalyzer;
pub use error_::ErrorAnalyzer;
pub use engine::AnalysisEngine;

/// 분析 결과
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum AnalyzerResult {
    /// 패턴 감지
    PatternDetected {
        pattern_id: String,
        confidence: f64,
        description: String,
    },

    /// 시퀀스 패턴
    SequencePattern {
        sequence_id: String,
        steps: Vec<String>,
        frequency: usize,
    },

    /// 에러 패턴
    ErrorPattern {
        error_id: String,
        error_type: String,
        pattern: String,
        solution: Option<String>,
    },
}

impl AnalyzerResult {
    /// 신뢰도 반환
    pub fn confidence(&self) -> f64 {
        match self {
            AnalyzerResult::PatternDetected { confidence, .. } => *confidence,
            AnalyzerResult::SequencePattern { frequency, .. } => {
                // 빈도를 신뢰도로 변환 (최대 100회 = 1.0)
                (*frequency as f64 / 100.0).min(1.0)
            }
            AnalyzerResult::ErrorPattern { .. } => 0.5, // 기본값
        }
    }

    /// 패턴 ID 반환
    pub fn id(&self) -> &str {
        match self {
            AnalyzerResult::PatternDetected { pattern_id, .. } => pattern_id,
            AnalyzerResult::SequencePattern { sequence_id, .. } => sequence_id,
            AnalyzerResult::ErrorPattern { error_id, .. } => error_id,
        }
    }
}

/// 분석기 트레이트
pub trait Analyzer {
    /// 분석 실행
    fn analyze(&self, data: &serde_json::Value) -> Vec<AnalyzerResult>;

    /// 분석기 이름
    fn name(&self) -> &str {
        std::any::type_name::<Self>()
    }
}
