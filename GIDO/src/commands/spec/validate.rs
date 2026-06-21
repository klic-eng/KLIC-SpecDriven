//! 스펙 검증 (EARS + RFC 2119)

use super::helpers::{get_specs_base_dir, safe_spec_dir_path};
use crate::lex::adapters::spec::build_contract_from_requirements_md;
use crate::lex::contract::{serialize_contract, write_serialized_contract};
use colored::Colorize;
use std::fs;

struct ValidatedSpec {
    spec_name: String,
    requirements_md: String,
}

struct StagedContract {
    spec_name: String,
    serialized: String,
}

/// RFC 2119 키워드
const RFC_2119_KEYWORDS: &[&str] = &[
    "MUST",
    "SHALL",
    "SHOULD",
    "MAY",
    "MUST NOT",
    "SHALL NOT",
    "SHOULD NOT",
];

const GENERATED_INSIGHTS_PRIMARY_KEYWORDS: &[&str] = &[
    "privacy policy",
    "terms of service",
    "개인정보처리방침",
    "이용약관",
    "cookie policy",
    "privacy notice",
];

const GENERATED_INSIGHTS_GENERATION_KEYWORDS: &[&str] = &[
    "generator",
    "generate",
    "generation",
    "draft",
    "template",
    "생성",
    "초안",
    "템플릿",
];

/// 모호한 표현
const AMBIGUOUS_TERMS: &[&str] = &[
    "빠르게",
    "적절히",
    "효율적으로",
    "사용자 친화적",
    "간단히",
    "필요에 따라",
    "가능하면",
    "적당히",
    "좋은",
    "나쁜",
    "quickly",
    "appropriately",
    "efficiently",
    "user-friendly",
    "simply",
];

/// 검증 결과
struct ValidationResult {
    score: usize,
    errors: Vec<String>,
    warnings: Vec<String>,
}

/// 스펙 검증
pub fn handle_validate(name: Option<&str>, strict: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔍 스펙 검증 (EARS + RFC 2119)".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let specs_dir = get_specs_base_dir();
    if !specs_dir.exists() {
        return Err("스펙 디렉토리가 없습니다. 먼저 gido spec new를 실행하세요.".to_string());
    }

    let specs = if let Some(n) = name {
        vec![safe_spec_dir_path(&specs_dir, n)?]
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
    let mut validated_specs = Vec::new();

    for spec_dir in specs {
        let spec_name = spec_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");
        let req_path = spec_dir.join("requirements.md");

        if !req_path.exists() {
            all_passed = false;
            println!("\n  {} {} - requirements.md 없음", "⚠".yellow(), spec_name);
            continue;
        }

        let content =
            fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;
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
            if strict {
                all_passed = false;
            }
            println!("    {}", "경고:".yellow());
            for warn in &result.warnings {
                println!("      {} {}", "⚠".yellow(), warn);
            }
        }

        if result.errors.is_empty() && result.warnings.is_empty() {
            println!("    {} 검증 통과", "✓".green());
        }

        if result.errors.is_empty() && (!strict || result.warnings.is_empty()) {
            validated_specs.push(ValidatedSpec {
                spec_name: spec_name.to_string(),
                requirements_md: content,
            });
        }
    }

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    if total_specs > 0 {
        let avg_score = total_score.checked_div(total_specs).unwrap_or(0);
        println!(
            "  전체 점수: {}/100 ({} 스펙)",
            colorize_score(avg_score),
            total_specs
        );
    }

    if all_passed {
        println!("{}", "  ✅ 모든 스펙 검증 통과".green().bold());
    } else {
        println!("{}", "  ❌ 검증 실패 - 오류를 수정하세요".red().bold());
    }
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    if !all_passed {
        return Err("스펙 검증 실패".to_string());
    }

    let staged_contracts = validated_specs
        .into_iter()
        .map(|spec| {
            let contract =
                build_contract_from_requirements_md(&spec.spec_name, &spec.requirements_md)?;
            let serialized =
                serialize_contract(&contract).map_err(|e| format!("계약 직렬화 실패: {}", e))?;
            Ok(StagedContract {
                spec_name: contract.meta.spec_id,
                serialized,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;

    let mut written_specs = Vec::new();
    for staged in staged_contracts {
        let contract = crate::lex::contract::parse_contract(&staged.serialized)
            .map_err(|e| format!("계약 역직렬화 실패: {}", e))?;
        if contract.meta.spec_id != staged.spec_name {
            rollback_written_contracts(&written_specs);
            return Err("스테이징된 계약 spec_id 불일치".to_string());
        }
        if let Err(error) = write_serialized_contract(&staged.spec_name, &staged.serialized) {
            rollback_written_contracts(&written_specs);
            return Err(error);
        }
        written_specs.push(staged.spec_name);
    }

    Ok(())
}

fn rollback_written_contracts(spec_ids: &[String]) {
    for spec_id in spec_ids {
        let _ = fs::remove_file(crate::gido_paths::contract_file(spec_id));
    }
}

fn validate_spec_content(content: &str, strict: bool) -> ValidationResult {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut score = 100;
    let normalized = content.to_lowercase();

    // EARS 형식 검증 (영어 대문자, 영어 소문자, 한글 혼용 모두 허용)
    let has_ears_uppercase = content.contains("WHEN") && content.contains("THE SYSTEM");
    let has_ears_lowercase = content.contains("When") || content.contains("when");
    let has_ears_korean =
        content.contains("시스템은") || content.contains("시스템이") || content.contains("시스템");
    let has_trigger = has_ears_uppercase || has_ears_lowercase || has_ears_korean;

    if !has_trigger {
        errors.push(
            "EARS 형식이 없습니다 (WHEN ... THE SYSTEM SHALL ... 또는 When ... 시스템은 ...)"
                .to_string(),
        );
        score -= 20;
    }

    // RFC 2119 키워드 검증
    if !RFC_2119_KEYWORDS.iter().any(|kw| content.contains(kw)) {
        errors.push("RFC 2119 키워드가 없습니다 (MUST, SHALL, SHOULD, MAY)".to_string());
        score -= 20;
    }

    // 요구사항 ID 검증
    if !(content.contains("-001")
        || content.contains("-01")
        || content
            .lines()
            .any(|l| l.contains("###") && l.contains(":")))
    {
        warnings.push("요구사항 ID가 없습니다 (예: AUTH-001)".to_string());
        score -= 10;
    }

    // 모호한 표현 검증
    for term in AMBIGUOUS_TERMS {
        if content.to_lowercase().contains(&term.to_lowercase()) {
            warnings.push(format!(
                "모호한 표현: '{}' → 구체적인 수치로 변경 권장",
                term
            ));
            score -= 5;
        }
    }

    // 검증 기준 확인
    if !(content.contains("검증")
        || content.contains("테스트")
        || content.contains("- [ ]")
        || content.contains("criteria"))
    {
        warnings.push("검증 기준이 명시되지 않았습니다".to_string());
        score -= 10;
    }

    // Context 섹션 검증 (권장)
    if !content.contains("## Context") && !content.contains("## 컨텍스트") {
        warnings.push(
            "Context 섹션이 없습니다 (Current State, Dependencies, Related Files 포함 권장)"
                .to_string(),
        );
        score -= 5;
    }

    // GIVEN-WHEN-THEN 시나리오 (필수)
    let has_gwt = content.contains("GIVEN") && content.contains("THEN");
    let has_korean_scenario = content.contains("조건") && content.contains("결과");
    if !has_gwt && !has_korean_scenario {
        errors.push("GIVEN-WHEN-THEN 시나리오가 없습니다 (필수)".to_string());
        score -= 15;
    }

    // 보안 요구사항 검증 (권장)
    if !content.contains("G-SER")
        && !content.contains("## Security")
        && !content.contains("## 보안")
    {
        warnings.push("보안 요구사항(G-SER) 섹션이 없습니다".to_string());
        score -= 5;
    }

    // 추적가능성(RTM) 검증 - 요구사항 ID가 코드 파일 경로와 매핑되었는지
    // Related Files 섹션이나 Implementation Context에서 매핑 확인
    let has_related_files =
        content.contains("### Related Files") || content.contains("### 관련 파일");
    let has_impl_context =
        content.contains("Implementation Context") || content.contains("구현 컨텍스트");
    if !has_related_files && !has_impl_context {
        warnings.push(
            "추적가능성(RTM) 정보가 없습니다 - Related Files 또는 Implementation Context 추가 권장"
                .to_string(),
        );
        score -= 5;
    }

    if requires_generated_insights(&normalized) {
        let has_generated_insights_section =
            content.contains("## Generated Insights") || content.contains("## 생성 인사이트");
        if !has_generated_insights_section {
            errors.push("Generated Insights 섹션이 없습니다 (privacy/terms 스펙 필수)".to_string());
            score -= 15;
        } else {
            let has_public_taxonomy_source = content
                .contains("github.com/kimlawtech/korean-privacy-terms")
                || content.contains("https://github.com/")
                || content.contains("http://github.com/");
            if !has_public_taxonomy_source {
                errors.push("Generated Insights에 공개 taxonomy source가 없습니다".to_string());
                score -= 10;
            }

            let has_derived_insight_items = content.contains("GI-")
                || content.contains("Derived Insights")
                || content.contains("파생 인사이트");
            if !has_derived_insight_items {
                warnings.push("Generated Insights에 파생 인사이트 항목이 없습니다".to_string());
                score -= 5;
            }
        }
    }

    score = score.clamp(0, 100);

    if strict && !warnings.is_empty() {
        errors.extend(warnings.clone());
        warnings.clear();
    }

    ValidationResult {
        score,
        errors,
        warnings,
    }
}

fn requires_generated_insights(normalized: &str) -> bool {
    let has_primary_signal = GENERATED_INSIGHTS_PRIMARY_KEYWORDS
        .iter()
        .any(|keyword| normalized.contains(keyword));
    let has_generation_signal = GENERATED_INSIGHTS_GENERATION_KEYWORDS
        .iter()
        .any(|keyword| normalized.contains(keyword));

    has_primary_signal && has_generation_signal
}

fn colorize_score(score: usize) -> colored::ColoredString {
    let score_str = score.to_string();
    if score >= 80 {
        score_str.green()
    } else if score >= 60 {
        score_str.yellow()
    } else {
        score_str.red()
    }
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
        let content = "사용자가 양식을 제출하면 입력을 검증한다";
        let result = validate_spec_content(content, false);
        assert!(result.errors.iter().any(|e| e.contains("EARS")));
    }

    #[test]
    fn test_validate_ears_korean_pattern() {
        let content = "When 사용자가 로그인하면 시스템은 SHALL 토큰을 발급해야 한다";
        let result = validate_spec_content(content, false);
        // 한글 혼용 패턴도 EARS로 인식
        assert!(!result.errors.iter().any(|e| e.contains("EARS")));
    }

    #[test]
    fn test_validate_ears_lowercase_pattern() {
        let content = "When user logs in THE SYSTEM SHALL issue token";
        let result = validate_spec_content(content, false);
        // 소문자 When도 인식
        assert!(!result.errors.iter().any(|e| e.contains("EARS")));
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

    #[test]
    fn test_validate_context_section_warning() {
        let content = "WHEN user acts, THE SYSTEM MUST respond\nGIVEN x THEN y";
        let result = validate_spec_content(content, false);
        assert!(result.warnings.iter().any(|w| w.contains("Context")));
    }

    #[test]
    fn test_validate_given_when_then_now_error() {
        let content = "WHEN user acts, THE SYSTEM MUST respond";
        let result = validate_spec_content(content, false);
        // GIVEN-WHEN-THEN 없으면 이제 에러
        assert!(result.errors.iter().any(|e| e.contains("GIVEN-WHEN-THEN")));
    }

    #[test]
    fn test_validate_given_when_then_present() {
        let content = "WHEN user acts, THE SYSTEM MUST respond\nGIVEN x THEN y";
        let result = validate_spec_content(content, false);
        // GIVEN + THEN 있으면 에러 없음
        assert!(!result.errors.iter().any(|e| e.contains("GIVEN-WHEN-THEN")));
    }

    #[test]
    fn test_validate_security_section_missing() {
        let content = "WHEN user acts, THE SYSTEM MUST respond\nGIVEN x THEN y\n## Context\n### Current State";
        let result = validate_spec_content(content, false);
        // 보안 섹션 없으면 경고
        assert!(result
            .warnings
            .iter()
            .any(|w| w.contains("G-SER") || w.contains("보안")));
    }

    #[test]
    fn test_validate_security_section_present() {
        let content = "WHEN user acts, THE SYSTEM MUST respond\nGIVEN x THEN y\n## Security Requirements (G-SER)\n### G-SER-001";
        let result = validate_spec_content(content, false);
        // G-SER 있으면 보안 경고 없음
        assert!(!result
            .warnings
            .iter()
            .any(|w| w.contains("G-SER") || w.contains("보안")));
    }

    #[test]
    fn test_validate_traceability_missing() {
        let content =
            "WHEN user acts, THE SYSTEM MUST respond\nGIVEN x THEN y\n## Security (G-SER)";
        let result = validate_spec_content(content, false);
        // Related Files나 Implementation Context 없으면 추적가능성 경고
        assert!(result
            .warnings
            .iter()
            .any(|w| w.contains("추적가능성") || w.contains("RTM")));
    }

    #[test]
    fn test_validate_traceability_present() {
        let content = "WHEN user acts, THE SYSTEM MUST respond\nGIVEN x THEN y\n### Related Files\n| File | Status |\n## Security (G-SER)";
        let result = validate_spec_content(content, false);
        // Related Files 있으면 추적가능성 경고 없음
        assert!(!result
            .warnings
            .iter()
            .any(|w| w.contains("추적가능성") || w.contains("RTM")));
    }

    #[test]
    fn test_generated_insights_not_required_for_general_specs() {
        let content = "WHEN user acts, THE SYSTEM MUST respond\nGIVEN x THEN y\n## Security (G-SER)\n## Context\n### Related Files";
        let result = validate_spec_content(content, false);
        assert!(!result
            .errors
            .iter()
            .any(|e| e.contains("Generated Insights")));
    }

    #[test]
    fn test_generated_insights_required_for_privacy_specs() {
        let content = "WHEN privacy policy generator runs, THE SYSTEM MUST produce draft text\nGIVEN x THEN y\n## Security (G-SER)\n## Context\n### Related Files";
        let result = validate_spec_content(content, false);
        assert!(result
            .errors
            .iter()
            .any(|e| e.contains("Generated Insights")));
    }

    #[test]
    fn test_generated_insights_not_required_for_plain_cookie_usage() {
        let content = "WHEN user signs in, THE SYSTEM MUST store a session cookie\nGIVEN x THEN y\n## Security (G-SER)\n## Context\n### Related Files";
        let result = validate_spec_content(content, false);
        assert!(!result
            .errors
            .iter()
            .any(|e| e.contains("Generated Insights")));
    }

    #[test]
    fn test_generated_insights_requires_public_source() {
        let content = "WHEN privacy policy generator runs, THE SYSTEM MUST produce draft text\nGIVEN x THEN y\n## Security (G-SER)\n## Context\n### Related Files\n## Generated Insights\n- Jurisdiction: Korea\n- Derived Insights: present";
        let result = validate_spec_content(content, false);
        assert!(result.errors.iter().any(|e| e.contains("taxonomy source")));
    }

    #[test]
    fn test_generated_insights_passes_with_source_and_items() {
        let content = "WHEN privacy policy generator runs, THE SYSTEM MUST produce draft text\nGIVEN x THEN y\n## Security (G-SER)\n## Context\n### Related Files\n## Generated Insights\nSource Taxonomy: https://github.com/kimlawtech/korean-privacy-terms\nDerived Insights\n- GI-001 Korea PIPA disclosure\n- GI-002 Consent categories";
        let result = validate_spec_content(content, false);
        assert!(!result
            .errors
            .iter()
            .any(|e| e.contains("Generated Insights") || e.contains("taxonomy source")));
    }
}
