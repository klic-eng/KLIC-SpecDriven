//! 스펙 검증

use std::fs;
use std::path::Path;
use regex::Regex;

/// 검증 결과
pub struct ValidationResult {
    pub is_valid: bool,
    pub score: u32,
    pub errors: Vec<String>,
    #[allow(dead_code)]
    pub warnings: Vec<String>,
}

/// 스펙 검증
pub fn validate_spec_for_generation(req_path: &Path) -> Result<ValidationResult, String> {
    let content = fs::read_to_string(req_path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;

    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut score = 100u32;

    // EARS 형식 확인
    if !content.contains("WHEN") && !content.contains("THE SYSTEM") {
        errors.push("EARS 형식이 없습니다 (WHEN ... THE SYSTEM SHALL ...)".to_string());
        score = score.saturating_sub(30);
    }

    // RFC 2119 키워드 확인
    if !content.contains("MUST") && !content.contains("SHALL") &&
       !content.contains("SHOULD") && !content.contains("MAY") {
        errors.push("RFC 2119 키워드가 없습니다".to_string());
        score = score.saturating_sub(20);
    }

    // 요구사항 ID 확인
    let has_req_id = Regex::new(r"[A-Z]{2,4}-\d{3}")
        .map(|re| re.is_match(&content))
        .unwrap_or(false);
    if !has_req_id {
        warnings.push("요구사항 ID 형식을 권장합니다 (예: AUTH-001)".to_string());
        score = score.saturating_sub(10);
    }

    let is_valid = errors.is_empty();

    Ok(ValidationResult {
        is_valid,
        score,
        errors,
        warnings,
    })
}
