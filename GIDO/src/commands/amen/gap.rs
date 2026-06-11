//! 갭 분석 연동

use std::fs;

use super::helpers::amen_spec_dir_path;
use super::types::{CodeType, GenerationItem, GenerationPlan};
use crate::utils::LanguageTier;

/// 갭 분석 결과
pub struct GapAnalysisResult {
    pub match_rate: f64,
    pub missing_requirements: Vec<String>,
}

/// 갭 분석 실행
pub fn run_gap_analysis(spec_name: &str) -> Result<GapAnalysisResult, String> {
    // Gap 분석 실행 (간소화 - 실제로는 gap.rs의 로직 재사용)
    let spec_dir = amen_spec_dir_path(spec_name)?;
    let req_path = spec_dir.join("requirements.md");

    if !req_path.exists() {
        return Err("requirements.md가 없습니다.".to_string());
    }

    // 간단한 매치율 계산 (실제 구현에서는 gap.rs의 analyze_spec 호출)
    let content = fs::read_to_string(&req_path).unwrap_or_default();
    let total_reqs = content.matches("###").count().max(1);
    let implemented = content.matches("- [x]").count();

    let match_rate = (implemented as f64 / total_reqs as f64) * 100.0;

    Ok(GapAnalysisResult {
        match_rate: match_rate.min(100.0),
        missing_requirements: vec![],
    })
}

/// 반복 계획 생성
pub fn create_iteration_plan(
    spec_name: &str,
    gap_result: &GapAnalysisResult,
    tier: LanguageTier,
) -> Result<GenerationPlan, String> {
    // 누락된 요구사항에 대한 추가 생성 계획
    let items = gap_result
        .missing_requirements
        .iter()
        .map(|req_id| GenerationItem {
            code_type: CodeType::Service,
            file_path: format!(
                "services/{}_{}.rs",
                spec_name.replace("-", "_"),
                req_id.to_lowercase()
            ),
            description: format!("{} 구현", req_id),
            requirement_ids: vec![req_id.clone()],
            priority: "MUST".to_string(),
        })
        .collect();

    Ok(GenerationPlan {
        spec_name: spec_name.to_string(),
        items,
        tier,
        tdd_mode: false,
    })
}
