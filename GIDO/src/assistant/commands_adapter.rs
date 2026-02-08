//! commands/ 모듈 호출 래퍼
//!
//! CLI 기능을 웹 Assistant에서 사용할 수 있도록 래핑

use serde::{Deserialize, Serialize};

/// Gap 분석 결과
#[derive(Debug, Serialize)]
pub struct GapResult {
    pub spec_id: String,
    pub progress: f64,
    pub summary: String,
}

/// 검증 결과
#[derive(Debug, Serialize)]
pub struct ValidationResult {
    pub score: usize,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub details: String,
}

/// HADA Think 결과
#[derive(Debug, Serialize)]
pub struct HadaThinkResult {
    pub task: String,
    pub phases: Vec<PhaseResult>,
    pub summary: String,
}

#[derive(Debug, Serialize)]
pub struct PhaseResult {
    pub name: String,
    pub content: String,
}

/// Commands 어댑터
pub struct CommandsAdapter;

impl CommandsAdapter {
    /// Gap 분석 실행
    pub fn gap_analyze(spec_id: &str) -> Result<GapResult, String> {
        // TODO: commands::gap::analyze_gap 호출
        Ok(GapResult {
            spec_id: spec_id.to_string(),
            progress: 0.0,
            summary: "Gap 분석 준비중".to_string(),
        })
    }

    /// 스펙 검증 실행
    pub fn validate(spec_id: &str) -> Result<ValidationResult, String> {
        // TODO: commands::validate::run_validate 호출
        Ok(ValidationResult {
            score: 100,
            errors: vec![],
            warnings: vec![],
            details: "검증 준비중".to_string(),
        })
    }

    /// HADA Think 실행
    pub fn hada_think(spec_id: &str, task: &str) -> Result<HadaThinkResult, String> {
        // TODO: commands::hada::run_think_workflow 호출
        Ok(HadaThinkResult {
            task: task.to_string(),
            phases: vec![],
            summary: "HADA Think 준비중".to_string(),
        })
    }
}
