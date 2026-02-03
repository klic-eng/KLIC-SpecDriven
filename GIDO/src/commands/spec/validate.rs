//! 스펙 검증 (EARS + RFC 2119)

use colored::Colorize;
use std::fs;
use super::helpers::get_specs_base_dir;

/// RFC 2119 키워드
const RFC_2119_KEYWORDS: &[&str] = &["MUST", "SHALL", "SHOULD", "MAY", "MUST NOT", "SHALL NOT", "SHOULD NOT"];

/// 모호한 표현
const AMBIGUOUS_TERMS: &[&str] = &[
    "빠르게", "적절히", "효율적으로", "사용자 친화적", "간단히",
    "필요에 따라", "가능하면", "적당히", "좋은", "나쁜",
    "quickly", "appropriately", "efficiently", "user-friendly", "simply",
];

/// 검증 결과
struct ValidationResult {
    score: usize,
    errors: Vec<String>,
    warnings: Vec<String>,
}

/// 스펙 검증
pub fn handle_validate(name: Option<&str>, strict: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🔍 스펙 검증 (EARS + RFC 2119)".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let specs_dir = get_specs_base_dir();
    if !specs_dir.exists() {
        return Err("스펙 디렉토리가 없습니다. 먼저 gido spec new를 실행하세요.".to_string());
    }

    let specs = if let Some(n) = name {
        vec![specs_dir.join(n)]
    } else {
        fs::read_dir(&specs_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .map(|e| e.path())
            .collect()
    };

    if specs.is_empty() {
        return Err("검증할 스펙이 없습니다.".to_string());
    }

    let mut total_score = 0;
    let mut total_specs = 0;
    let mut all_passed = true;

    for spec_dir in specs {
        let spec_name = spec_dir.file_name().and_then(|n| n.to_str()).unwrap_or("unknown");
        let req_path = spec_dir.join("requirements.md");

        if !req_path.exists() {
            println!("\n  {} {} - requirements.md 없음", "⚠".yellow(), spec_name);
            continue;
        }

        let content = fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;
        let result = validate_spec_content(&content, strict);
        total_score += result.score;
        total_specs += 1;

        println!("\n  {} {}", "📜".cyan(), spec_name.bold());
        println!("    점수: {}/100", colorize_score(result.score));

        if !result.errors.is_empty() {
            all_passed = false;
            println!("    {}", "오류:".red());
            for err in &result.errors {
                println!("      {} {}", "✗".red(), err);
            }
        }

        if !result.warnings.is_empty() {
            if strict { all_passed = false; }
            println!("    {}", "경고:".yellow());
            for warn in &result.warnings {
                println!("      {} {}", "⚠".yellow(), warn);
            }
        }

        if result.errors.is_empty() && result.warnings.is_empty() {
            println!("    {} 검증 통과", "✓".green());
        }
    }

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    if total_specs > 0 {
        let avg_score = total_score / total_specs;
        println!("  전체 점수: {}/100 ({} 스펙)", colorize_score(avg_score), total_specs);
    }

    if all_passed {
        println!("{}", "  ✅ 모든 스펙 검증 통과".green().bold());
    } else {
        println!("{}", "  ❌ 검증 실패 - 오류를 수정하세요".red().bold());
    }
    println!("{}", "═══════════════════════════════════════════════".cyan());

    if !all_passed {
        return Err("스펙 검증 실패".to_string());
    }

    Ok(())
}

fn validate_spec_content(content: &str, strict: bool) -> ValidationResult {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut score = 100;

    // EARS 형식 검증
    if !(content.contains("WHEN") && content.contains("THE SYSTEM")) {
        errors.push("EARS 형식이 없습니다 (WHEN ... THE SYSTEM SHALL ...)".to_string());
        score -= 20;
    }

    // RFC 2119 키워드 검증
    if !RFC_2119_KEYWORDS.iter().any(|kw| content.contains(kw)) {
        errors.push("RFC 2119 키워드가 없습니다 (MUST, SHALL, SHOULD, MAY)".to_string());
        score -= 20;
    }

    // 요구사항 ID 검증
    if !(content.contains("-001") || content.contains("-01") || content.lines().any(|l| l.contains("###") && l.contains(":"))) {
        warnings.push("요구사항 ID가 없습니다 (예: AUTH-001)".to_string());
        score -= 10;
    }

    // 모호한 표현 검증
    for term in AMBIGUOUS_TERMS {
        if content.to_lowercase().contains(&term.to_lowercase()) {
            warnings.push(format!("모호한 표현: '{}' → 구체적인 수치로 변경 권장", term));
            score -= 5;
        }
    }

    // 검증 기준 확인
    if !(content.contains("검증") || content.contains("테스트") || content.contains("- [ ]") || content.contains("criteria")) {
        warnings.push("검증 기준이 명시되지 않았습니다".to_string());
        score -= 10;
    }

    // GIVEN-WHEN-THEN 시나리오
    if !(content.contains("GIVEN") && content.contains("WHEN") && content.contains("THEN")) {
        warnings.push("GIVEN-WHEN-THEN 시나리오가 없습니다".to_string());
        score -= 5;
    }

    score = score.max(0).min(100);

    if strict && !warnings.is_empty() {
        errors.extend(warnings.clone());
        warnings.clear();
    }

    ValidationResult { score, errors, warnings }
}

fn colorize_score(score: usize) -> colored::ColoredString {
    let score_str = score.to_string();
    if score >= 80 { score_str.green() }
    else if score >= 60 { score_str.yellow() }
    else { score_str.red() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_ears_format_present() {
        let content = "WHEN user submits form, THE SYSTEM SHALL validate input";
        let result = validate_spec_content(content, false);
        // EARS 형식이 있으면 해당 오류가 없어야 함
        assert!(!result.errors.iter().any(|e| e.contains("EARS")));
    }

    #[test]
    fn test_validate_ears_format_missing() {
        let content = "사용자가 양식을 제출하면 시스템이 입력을 검증한다";
        let result = validate_spec_content(content, false);
        assert!(result.errors.iter().any(|e| e.contains("EARS")));
    }

    #[test]
    fn test_validate_rfc2119_keywords_present() {
        let content = "WHEN something happens, THE SYSTEM MUST respond";
        let result = validate_spec_content(content, false);
        assert!(!result.errors.iter().any(|e| e.contains("RFC 2119")));
    }

    #[test]
    fn test_validate_rfc2119_keywords_missing() {
        let content = "WHEN something happens, THE SYSTEM will respond";
        let result = validate_spec_content(content, false);
        assert!(result.errors.iter().any(|e| e.contains("RFC 2119")));
    }

    #[test]
    fn test_validate_ambiguous_terms_detected() {
        let content = "WHEN user acts, THE SYSTEM MUST respond 빠르게";
        let result = validate_spec_content(content, false);
        assert!(result.warnings.iter().any(|w| w.contains("빠르게")));
    }

    #[test]
    fn test_validate_strict_mode_converts_warnings_to_errors() {
        let content = "WHEN user acts, THE SYSTEM MUST respond 빠르게";
        let result = validate_spec_content(content, true);
        // strict 모드에서는 warnings가 errors로 변환됨
        assert!(result.errors.iter().any(|e| e.contains("빠르게")));
        assert!(result.warnings.is_empty());
    }

    #[test]
    fn test_validate_score_perfect_spec() {
        let content = "AUTH-001\nWHEN user submits, THE SYSTEM MUST validate\n검증 기준:\nGIVEN x WHEN y THEN z";
        let result = validate_spec_content(content, false);
        assert!(result.score >= 80);
    }

    #[test]
    fn test_validate_score_incomplete_spec() {
        let content = "시스템이 처리한다";
        let result = validate_spec_content(content, false);
        assert!(result.score < 80);
    }
}
