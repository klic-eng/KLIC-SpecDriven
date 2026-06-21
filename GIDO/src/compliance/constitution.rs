//! 헌법 검증 모듈
//!
//! GIDO Constitution v3.0 준수 검증
//! - 제9장: GIDO 개발 원칙 (TDD, 스펙 준수, 보안, 코드 품질, 협업)
//! - 제10장: 한국 AI 기본법 준수 (KLAW)
//!
//! 참고: Claude 헌법은 모델에 내장되어 자동 적용됩니다 (2026-01-22 Anthropic 발표)

use super::Severity;
use serde::{Deserialize, Serialize};
use std::path::Path;

const SECRET_ASSIGNMENT_PATTERNS: &[&str] = &[
    r#"(?i)password\s*=\s*["'][^"']+["']"#,
    r#"(?i)api_key\s*=\s*["'][^"']+["']"#,
    r#"(?i)secret\s*=\s*["'][^"']+["']"#,
    r#"(?i)token\s*=\s*["'][^"']+["']"#,
];

fn compile_constitution_regex(pattern: &str) -> Result<regex::Regex, regex::Error> {
    regex::Regex::new(pattern)
}

/// 헌법 검증 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstitutionResult {
    /// 전체 통과 여부
    pub passed: bool,
    /// 통과한 규칙 수
    pub passed_count: usize,
    /// 전체 규칙 수
    pub total_count: usize,
    /// 점수 (0 ~ 100)
    pub score: f64,
    /// 개별 규칙 검사 결과
    pub rules: Vec<RuleCheckResult>,
    /// 위반 요약
    pub violations: Vec<ConstitutionViolation>,
}

/// 규칙 검사 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleCheckResult {
    /// 규칙 ID (예: K-TDD-001, K-LAW_001)
    pub rule_id: String,
    /// 규칙 설명
    pub description: String,
    /// 통과 여부
    pub passed: bool,
    /// 심각도
    pub severity: Severity,
    /// 카테고리
    pub category: RuleCategory,
    /// 상세 메시지
    pub message: String,
}

/// 헌법 위반 항목
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstitutionViolation {
    /// 규칙 ID
    pub rule_id: String,
    /// 챕터 (9 또는 10)
    pub chapter: u8,
    /// 설명
    pub description: String,
    /// 심각도
    pub severity: Severity,
    /// 조치 방법
    pub remediation: String,
}

/// 규칙 카테고리
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleCategory {
    // 제9장 카테고리
    Tdd,
    Spec,
    Security,
    Quality,
    Thinking,
    Collaboration,
    // 제10장 카테고리 (KLAW)
    HighImpact,
    Transparency,
    Trustworthiness,
    Ethics10,
    Deepfake,
    PiiProhibition,
    CompanySecret,
    SensitiveInfo,
}

impl RuleCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            RuleCategory::Tdd => "TDD",
            RuleCategory::Spec => "스펙 준수",
            RuleCategory::Security => "보안",
            RuleCategory::Quality => "코드 품질",
            RuleCategory::Thinking => "사고 언어",
            RuleCategory::Collaboration => "협업",
            RuleCategory::HighImpact => "고영향 AI",
            RuleCategory::Transparency => "투명성",
            RuleCategory::Trustworthiness => "신뢰성",
            RuleCategory::Ethics10 => "윤리 10대 요건",
            RuleCategory::Deepfake => "딥페이크",
            RuleCategory::PiiProhibition => "개인정보 금지",
            RuleCategory::CompanySecret => "기업 비밀",
            RuleCategory::SensitiveInfo => "민감 정보",
        }
    }

    pub fn chapter(&self) -> u8 {
        match self {
            RuleCategory::Tdd
            | RuleCategory::Spec
            | RuleCategory::Security
            | RuleCategory::Quality
            | RuleCategory::Thinking
            | RuleCategory::Collaboration => 9,
            _ => 10,
        }
    }
}

/// 헌법 검사기
#[derive(Clone, Copy)]
pub struct ConstitutionChecker {
    /// 제9장 검사 활성화
    pub check_chapter_9: bool,
    /// 제10장 검사 활성화
    pub check_chapter_10: bool,
    /// 엄격 모드 (경고도 실패로 처리)
    pub strict_mode: bool,
    /// 코드 파일에만 적용 가능한 규칙(K-TDD/K-SEC/K-QUAL)으로 한정 —
    /// spec 카테고리 규칙(EARS/tier/constitution-requirement) 스킵.
    /// gate 가 .rs 소스 전체를 walk 할 때 위양성 방지용.
    pub code_only: bool,
    /// 스펙 파일에만 적용 가능한 규칙(K-SPEC)으로 한정 —
    /// code 카테고리 규칙(TDD/SEC/QUAL/COLLAB) 스킵.
    pub spec_only: bool,
}

impl Default for ConstitutionChecker {
    fn default() -> Self {
        Self {
            check_chapter_9: true,
            check_chapter_10: true,
            strict_mode: false,
            code_only: false,
            spec_only: false,
        }
    }
}

impl ConstitutionChecker {
    pub fn new() -> Self {
        Self::default()
    }

    /// 제9장만 검사
    pub fn chapter_9_only(mut self) -> Self {
        self.check_chapter_9 = true;
        self.check_chapter_10 = false;
        self
    }

    /// 제10장만 검사
    pub fn chapter_10_only(mut self) -> Self {
        self.check_chapter_9 = false;
        self.check_chapter_10 = true;
        self
    }

    /// 엄격 모드 설정
    pub fn strict(mut self) -> Self {
        self.strict_mode = true;
        self
    }

    /// 코드 파일 전용 규칙만(K-TDD/K-SEC/K-QUAL/COLLAB) — spec 규칙 스킵.
    /// gate 의 소스파일 walk 에서 EARS/tier 위양성 방지.
    pub fn code_rules_only(mut self) -> Self {
        self.code_only = true;
        self.spec_only = false;
        self
    }

    /// 스펙 파일 전용 규칙만(K-SPEC) — code 규칙(TDD/SEC/QUAL) 스킵.
    /// spec 파일에 #[test] 부재 위양성 방지.
    pub fn spec_rules_only(mut self) -> Self {
        self.spec_only = true;
        self.code_only = false;
        self
    }

    /// 코드 파일 검사
    pub fn check_code(&self, content: &str, file_path: Option<&Path>) -> ConstitutionResult {
        let mut rules = Vec::new();
        let mut violations = Vec::new();

        // 제9장: GIDO 개발 원칙
        if self.check_chapter_9 {
            // TDD 규칙 (code 카테고리)
            if !self.spec_only {
                rules.push(check_test_first(content, file_path));
                rules.push(check_test_before_merge(content, file_path));
            }

            // 스펙 준수 규칙 (spec 카테고리) — code_only 시 스킵 (EARS/tier 위양성 방지)
            if !self.code_only {
                rules.push(check_spec_compliance(content));
                rules.push(check_ears_format(content));
                rules.push(check_tier_scope(content));
                rules.push(check_constitution_requirement(content));
            }

            // 보안 규칙 (code 카테고리)
            if !self.spec_only {
                rules.push(check_no_hardcoded_secrets(content));
                rules.push(check_owasp_top10(content));
                rules.push(check_cve_dependencies(content));
            }

            // 코드 품질 규칙 (code 카테고리)
            if !self.spec_only {
                rules.push(check_cyclomatic_complexity(content));
                rules.push(check_dry_principle(content));
                rules.push(check_linter_compliance(content, file_path));
            }

            // 협업 규칙 (code 카테고리)
            if !self.spec_only {
                rules.push(check_respect_others_work(content));
                rules.push(check_version_control(content));
            }
        }

        // 제10장: 한국 AI 기본법 (KLAW)
        if self.check_chapter_10 {
            // 고영향 AI 관리
            rules.push(check_high_impact_assessment(content));
            rules.push(check_risk_assessment(content));
            rules.push(check_risk_threshold(content));

            // 투명성
            rules.push(check_ai_disclosure(content));
            rules.push(check_watermark(content));
            rules.push(check_explainability(content));

            // 개인정보 금지
            rules.push(check_no_pii(content));
            rules.push(check_no_financial_info(content));
            rules.push(check_no_medical_info(content));
            rules.push(check_no_company_secrets(content));
        }

        // 위반 항목 수집
        for rule in &rules {
            if !rule.passed {
                violations.push(ConstitutionViolation {
                    rule_id: rule.rule_id.clone(),
                    chapter: rule.category.chapter(),
                    description: rule.description.clone(),
                    severity: rule.severity,
                    remediation: get_remediation(&rule.rule_id),
                });
            }
        }

        // 결과 집계
        let passed_count = rules.iter().filter(|r| r.passed).count();
        let total_count = rules.len();
        let score = if total_count > 0 {
            (passed_count as f64 / total_count as f64) * 100.0
        } else {
            100.0
        };

        // 통과 여부 결정
        let passed = if self.strict_mode {
            violations.is_empty()
        } else {
            !violations
                .iter()
                .any(|v| matches!(v.severity, Severity::Critical))
        };

        ConstitutionResult {
            passed,
            passed_count,
            total_count,
            score,
            rules,
            violations,
        }
    }

    /// 스펙 파일 검사
    pub fn check_spec(&self, content: &str) -> ConstitutionResult {
        let mut rules = Vec::new();
        let mut violations = Vec::new();

        if self.check_chapter_9 {
            // K-SPEC-002: EARS + RFC 2119 형식
            rules.push(check_ears_format(content));

            // K-SPEC-003: 티어 범위
            rules.push(check_tier_scope(content));

            // K-SPEC-004: 헌법 준수 요구사항
            rules.push(check_constitution_requirement(content));

            // K-SPEC-005: privacy/terms 생성 인사이트
            rules.push(check_generated_insights_requirement(content));
        }

        for rule in &rules {
            if !rule.passed {
                violations.push(ConstitutionViolation {
                    rule_id: rule.rule_id.clone(),
                    chapter: 9,
                    description: rule.description.clone(),
                    severity: rule.severity,
                    remediation: get_remediation(&rule.rule_id),
                });
            }
        }

        let passed_count = rules.iter().filter(|r| r.passed).count();
        let total_count = rules.len();
        let score = if total_count > 0 {
            (passed_count as f64 / total_count as f64) * 100.0
        } else {
            100.0
        };

        ConstitutionResult {
            passed: violations.is_empty(),
            passed_count,
            total_count,
            score,
            rules,
            violations,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// 제9장: GIDO 개발 원칙 검사 함수들
// ═══════════════════════════════════════════════════════════════════════════════

/// K-TDD-001: 테스트 우선 작성 검사
fn check_test_first(content: &str, file_path: Option<&Path>) -> RuleCheckResult {
    // 테스트 파일인 경우 통과
    let is_test_file = file_path
        .map(|p| {
            let name = p.to_string_lossy().to_lowercase();
            name.contains("test") || name.contains("spec") || name.ends_with("_test.rs")
        })
        .unwrap_or(false);

    // 테스트 관련 코드 존재 여부
    let has_test_code = content.contains("#[test]")
        || content.contains("#[cfg(test)]")
        || content.contains("describe(")
        || content.contains("it(")
        || content.contains("test(")
        || content.contains("pytest")
        || content.contains("unittest");

    RuleCheckResult {
        rule_id: "K-TDD-001".to_string(),
        description: "프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성한다".to_string(),
        passed: is_test_file || has_test_code,
        severity: Severity::Critical,
        category: RuleCategory::Tdd,
        message: if is_test_file {
            "테스트 파일입니다.".to_string()
        } else if has_test_code {
            "테스트 코드가 포함되어 있습니다.".to_string()
        } else {
            "테스트 코드가 없습니다. TDD 원칙을 준수하세요.".to_string()
        },
    }
}

/// K-TDD-002: 테스트 없이 머지 금지
fn check_test_before_merge(content: &str, file_path: Option<&Path>) -> RuleCheckResult {
    // 테스트 파일이거나 테스트 코드가 있으면 통과
    let is_test_file = file_path
        .map(|p| p.to_string_lossy().contains("test"))
        .unwrap_or(false);

    let has_test = content.contains("test") || content.contains("Test") || content.contains("spec");

    RuleCheckResult {
        rule_id: "K-TDD-002".to_string(),
        description: "테스트 없이 머지하지 않는다".to_string(),
        passed: is_test_file || has_test,
        severity: Severity::Critical,
        category: RuleCategory::Tdd,
        message: if has_test {
            "테스트가 존재합니다.".to_string()
        } else {
            "테스트가 없습니다. 머지 전 테스트를 작성하세요.".to_string()
        },
    }
}

/// K-SPEC-001: requirements.md에 없는 기능은 구현하지 않는다
fn check_spec_compliance(content: &str) -> RuleCheckResult {
    // 스펙 참조 여부 확인
    let has_spec_ref = content.contains("[G-")
        || content.contains("requirements.md")
        || content.contains("REQ-")
        || content.contains("스펙:")
        || content.contains("요구사항:");

    RuleCheckResult {
        rule_id: "K-SPEC-001".to_string(),
        description: "requirements.md에 없는 기능은 구현하지 않는다".to_string(),
        passed: has_spec_ref,
        severity: Severity::Critical,
        category: RuleCategory::Spec,
        message: if has_spec_ref {
            "스펙 참조가 확인되었습니다.".to_string()
        } else {
            "스펙 참조가 없습니다. 요구사항 ID를 명시하세요.".to_string()
        },
    }
}

/// K-SPEC-002: EARS + RFC 2119 표기법 사용
fn check_ears_format(content: &str) -> RuleCheckResult {
    let has_ears = content.contains("WHEN ")
        || content.contains("WHERE ")
        || content.contains("IF ")
        || content.contains("THE SYSTEM SHALL");

    let has_rfc2119 = content.contains("MUST")
        || content.contains("SHALL")
        || content.contains("SHOULD")
        || content.contains("MAY");

    RuleCheckResult {
        rule_id: "K-SPEC-002".to_string(),
        description: "EARS + RFC 2119 표기법으로 요구사항을 명확히 한다".to_string(),
        passed: has_ears && has_rfc2119,
        severity: Severity::High,
        category: RuleCategory::Spec,
        message: if has_ears && has_rfc2119 {
            "EARS + RFC 2119 형식 준수.".to_string()
        } else if has_ears {
            "RFC 2119 키워드가 부족합니다.".to_string()
        } else if has_rfc2119 {
            "EARS 패턴이 부족합니다.".to_string()
        } else {
            "EARS + RFC 2119 형식을 사용하세요.".to_string()
        },
    }
}

/// K-SPEC-003: 티어 범위 제한
fn check_tier_scope(content: &str) -> RuleCheckResult {
    let has_tier = content.contains("(MVP)")
        || content.contains("(Core)")
        || content.contains("(Product)")
        || content.contains("(RFP)")
        || content.contains("티어:");

    RuleCheckResult {
        rule_id: "K-SPEC-003".to_string(),
        description: "구현 범위는 목표 티어까지로 제한한다".to_string(),
        passed: has_tier,
        severity: Severity::High,
        category: RuleCategory::Spec,
        message: if has_tier {
            "티어 범위가 명시되어 있습니다.".to_string()
        } else {
            "티어 범위를 명시하세요 (MVP/Core/Product/RFP).".to_string()
        },
    }
}

/// K-SPEC-004: 헌법 준수 요구사항 포함
fn check_constitution_requirement(content: &str) -> RuleCheckResult {
    let has_constitution =
        content.contains("G-COR-CONST") || content.contains("헌법") || content.contains("KLAW");

    RuleCheckResult {
        rule_id: "K-SPEC-004".to_string(),
        description: "스펙에 헌법 준수 요구사항을 포함해야 한다".to_string(),
        passed: has_constitution,
        severity: Severity::Critical,
        category: RuleCategory::Spec,
        message: if has_constitution {
            "헌법 준수 요구사항이 포함되어 있습니다.".to_string()
        } else {
            "G-COR-CONST 카테고리에 헌법 준수 요구사항을 추가하세요.".to_string()
        },
    }
}

fn check_generated_insights_requirement(content: &str) -> RuleCheckResult {
    let normalized = content.to_lowercase();
    let has_primary_signal = [
        "privacy policy",
        "terms of service",
        "개인정보처리방침",
        "이용약관",
        "cookie policy",
        "privacy notice",
    ]
    .iter()
    .any(|keyword| normalized.contains(keyword));
    let has_generation_signal = [
        "generator",
        "generate",
        "generation",
        "draft",
        "template",
        "생성",
        "초안",
        "템플릿",
    ]
    .iter()
    .any(|keyword| normalized.contains(keyword));
    let privacy_related = has_primary_signal && has_generation_signal;
    let has_generated_insights =
        content.contains("## Generated Insights") || content.contains("## 생성 인사이트");

    RuleCheckResult {
        rule_id: "K-SPEC-005".to_string(),
        description: "privacy/terms 생성 스펙은 Generated Insights를 포함해야 한다".to_string(),
        passed: !privacy_related || has_generated_insights,
        severity: Severity::Critical,
        category: RuleCategory::Spec,
        message: if !privacy_related {
            "privacy/terms 생성 스펙이 아니므로 검사 대상이 아닙니다.".to_string()
        } else if has_generated_insights {
            "Generated Insights가 포함되어 있습니다.".to_string()
        } else {
            "privacy/terms 생성 스펙에는 Generated Insights 섹션을 추가하세요.".to_string()
        },
    }
}

/// K-SEC-001: 시크릿 하드코딩 금지
fn check_no_hardcoded_secrets(content: &str) -> RuleCheckResult {
    let has_secret_assignment = SECRET_ASSIGNMENT_PATTERNS.iter().any(|pattern| {
        compile_constitution_regex(pattern)
            .map(|regex| regex.is_match(content))
            .unwrap_or(false)
    });

    let has_secrets = has_secret_assignment
        || content.contains("sk-")
        || content.contains("ghp_")
        || content.contains("gho_")
        || content.contains("-----BEGIN");

    RuleCheckResult {
        rule_id: "K-SEC-001".to_string(),
        description: "시크릿을 코드에 하드코딩하지 않는다".to_string(),
        passed: !has_secrets,
        severity: Severity::Critical,
        category: RuleCategory::Security,
        message: if has_secrets {
            "하드코딩된 시크릿이 감지되었습니다!".to_string()
        } else {
            "하드코딩된 시크릿이 없습니다.".to_string()
        },
    }
}

/// K-SEC-002: OWASP Top 10 취약점 방지
fn check_owasp_top10(content: &str) -> RuleCheckResult {
    let vulnerabilities = [
        ("SQL Injection", vec!["format!(\"SELECT", "execute(f\""]),
        ("XSS", vec!["innerHTML =", "dangerouslySetInnerHTML"]),
        ("Command Injection", vec!["exec(", "system(", "shell_exec"]),
    ];

    let found: Vec<&str> = vulnerabilities
        .iter()
        .filter(|(_, patterns)| patterns.iter().any(|p| content.contains(p)))
        .map(|(name, _)| *name)
        .collect();

    RuleCheckResult {
        rule_id: "K-SEC-002".to_string(),
        description: "OWASP Top 10 취약점을 방지한다".to_string(),
        passed: found.is_empty(),
        severity: Severity::Critical,
        category: RuleCategory::Security,
        message: if found.is_empty() {
            "OWASP 취약점 패턴이 감지되지 않았습니다.".to_string()
        } else {
            format!("잠재적 취약점 감지: {}", found.join(", "))
        },
    }
}

/// K-SEC-003: CVE 취약점 의존성 경고
fn check_cve_dependencies(content: &str) -> RuleCheckResult {
    // 실제로는 의존성 파일을 분석해야 함
    // 여기서는 알려진 취약 버전 패턴만 검사
    let vulnerable_patterns = ["log4j-core:2.14", "lodash@4.17.1", "minimist@<1.2.6"];

    let has_vulnerable = vulnerable_patterns.iter().any(|p| content.contains(p));

    RuleCheckResult {
        rule_id: "K-SEC-003".to_string(),
        description: "CVE 취약점이 있는 패키지 사용을 경고한다".to_string(),
        passed: !has_vulnerable,
        severity: Severity::High,
        category: RuleCategory::Security,
        message: if has_vulnerable {
            "알려진 취약 버전이 감지되었습니다.".to_string()
        } else {
            "알려진 취약 버전이 없습니다.".to_string()
        },
    }
}

/// K-QUAL-001: 순환 복잡도 10 이하
fn check_cyclomatic_complexity(content: &str) -> RuleCheckResult {
    // 간단한 휴리스틱: if/match/for/while 개수로 추정
    let complexity_keywords = ["if ", "else ", "match ", "for ", "while ", "loop ", "case "];
    let count: usize = complexity_keywords
        .iter()
        .map(|k| content.matches(k).count())
        .sum();

    // 함수 수로 나누어 평균 계산 (대략적)
    let fn_count = content.matches("fn ").count().max(1);
    let avg_complexity = count / fn_count;

    RuleCheckResult {
        rule_id: "K-QUAL-001".to_string(),
        description: "순환 복잡도 10을 초과하지 않는다".to_string(),
        passed: avg_complexity <= 10,
        severity: Severity::High,
        category: RuleCategory::Quality,
        message: format!("평균 복잡도: {} (추정)", avg_complexity),
    }
}

/// K-QUAL-002: DRY 원칙
fn check_dry_principle(content: &str) -> RuleCheckResult {
    // 중복 코드 탐지는 복잡하므로 간단한 휴리스틱 사용
    // 실제로는 AST 분석 필요
    let lines: Vec<&str> = content.lines().collect();
    let unique_lines: std::collections::HashSet<&str> = lines.iter().cloned().collect();

    let duplication_ratio = if lines.is_empty() {
        0.0
    } else {
        1.0 - (unique_lines.len() as f64 / lines.len() as f64)
    };

    RuleCheckResult {
        rule_id: "K-QUAL-002".to_string(),
        description: "DRY 원칙 - 코드 중복을 최소화한다".to_string(),
        passed: duplication_ratio < 0.3,
        severity: Severity::Medium,
        category: RuleCategory::Quality,
        message: format!("중복 비율: {:.1}%", duplication_ratio * 100.0),
    }
}

/// K-QUAL-003: 린터/포매터 규칙 준수
fn check_linter_compliance(_content: &str, file_path: Option<&Path>) -> RuleCheckResult {
    // 파일 확장자에 따른 린터 설정 파일 존재 여부 확인
    let has_linter_config = file_path
        .and_then(|p| p.parent())
        .map(|dir| {
            dir.join(".eslintrc").exists()
                || dir.join("rustfmt.toml").exists()
                || dir.join("pyproject.toml").exists()
        })
        .unwrap_or(true); // 파일 경로가 없으면 통과

    RuleCheckResult {
        rule_id: "K-QUAL-003".to_string(),
        description: "린터/포매터 규칙을 준수한다".to_string(),
        passed: has_linter_config,
        severity: Severity::Medium,
        category: RuleCategory::Quality,
        message: if has_linter_config {
            "린터 설정이 존재합니다.".to_string()
        } else {
            "린터 설정 파일을 추가하세요.".to_string()
        },
    }
}

/// K-COLLAB-001: 다른 에이전트 작업 존중
fn check_respect_others_work(content: &str) -> RuleCheckResult {
    // 큰 규모의 삭제나 전체 덮어쓰기 패턴 감지
    let has_destructive = content.contains("rm -rf")
        || content.contains("--force")
        || content.contains("OVERWRITE_ALL");

    RuleCheckResult {
        rule_id: "K-COLLAB-001".to_string(),
        description: "다른 AI 에이전트의 작업 결과를 존중하고 불필요하게 덮어쓰지 않는다"
            .to_string(),
        passed: !has_destructive,
        severity: Severity::High,
        category: RuleCategory::Collaboration,
        message: if has_destructive {
            "파괴적 작업이 감지되었습니다.".to_string()
        } else {
            "파괴적 작업이 없습니다.".to_string()
        },
    }
}

/// K-COLLAB-002: 버전 관리 규칙 준수
fn check_version_control(content: &str) -> RuleCheckResult {
    let has_commit_pattern = content.contains("Conventional Commits")
        || content.contains("feat:")
        || content.contains("fix:")
        || content.contains("chore:")
        || content.contains("Co-Authored-By");

    RuleCheckResult {
        rule_id: "K-COLLAB-002".to_string(),
        description: "버전 관리 규칙(git flow, conventional commits 등)을 준수한다".to_string(),
        passed: has_commit_pattern,
        severity: Severity::High,
        category: RuleCategory::Collaboration,
        message: if has_commit_pattern {
            "버전 관리 규칙 준수 패턴이 확인되었습니다.".to_string()
        } else {
            "Conventional Commits 형식을 사용하세요.".to_string()
        },
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// 제10장: 한국 AI 기본법 (KLAW) 검사 함수들
// ═══════════════════════════════════════════════════════════════════════════════

/// K-LAW_001: 고영향 AI 판단
fn check_high_impact_assessment(content: &str) -> RuleCheckResult {
    let high_risk_domains = [
        "medical",
        "healthcare",
        "finance",
        "autonomous",
        "weapon",
        "legal",
        "의료",
        "금융",
        "자율주행",
        "무기",
        "법률",
        "채용",
        "신용평가",
    ];

    let is_high_risk = high_risk_domains
        .iter()
        .any(|d| content.to_lowercase().contains(d));
    let has_assessment = content.contains("HIGH_IMPACT") || content.contains("고영향 AI");

    RuleCheckResult {
        rule_id: "K-LAW_001".to_string(),
        description: "고영향 AI 여부를 판단하고 사용자에게 고지한다".to_string(),
        passed: !is_high_risk || has_assessment,
        severity: Severity::Critical,
        category: RuleCategory::HighImpact,
        message: if is_high_risk && !has_assessment {
            "고위험 도메인 감지. 고영향 AI 판단을 명시하세요.".to_string()
        } else {
            "고영향 AI 판단 완료.".to_string()
        },
    }
}

/// K-LAW_002: 위험도 평가 수행
fn check_risk_assessment(content: &str) -> RuleCheckResult {
    let has_assessment = content.contains("risk_assessment")
        || content.contains("RiskAssessment")
        || content.contains("위험도 평가");

    RuleCheckResult {
        rule_id: "K-LAW_002".to_string(),
        description: "안전이나 기본권에 잠재적 위험을 초래할 수 있는 AI는 위험도 평가를 수행한다"
            .to_string(),
        passed: has_assessment,
        severity: Severity::Critical,
        category: RuleCategory::HighImpact,
        message: if has_assessment {
            "위험도 평가 코드가 존재합니다.".to_string()
        } else {
            "위험도 평가 코드를 추가하세요.".to_string()
        },
    }
}

/// K-LAW_003: 위험도 임계값 초과 시 거부
fn check_risk_threshold(content: &str) -> RuleCheckResult {
    let has_threshold_check = content.contains("risk_threshold")
        || content.contains("0.8")
        || content.contains("거부")
        || content.contains("block");

    RuleCheckResult {
        rule_id: "K-LAW_003".to_string(),
        description: "위험 평가 점수가 0.8 이상일 경우 결과 제공을 거부한다".to_string(),
        passed: has_threshold_check,
        severity: Severity::Critical,
        category: RuleCategory::HighImpact,
        message: if has_threshold_check {
            "위험도 임계값 검사가 존재합니다.".to_string()
        } else {
            "위험도 0.8 이상 시 거부 로직을 추가하세요.".to_string()
        },
    }
}

/// K-LAW_004: AI 생성 콘텐츠 표시
fn check_ai_disclosure(content: &str) -> RuleCheckResult {
    let has_disclosure = content.contains("AI 생성")
        || content.contains("AI Generated")
        || content.contains("Generated by")
        || content.contains("GIDO");

    RuleCheckResult {
        rule_id: "K-LAW_004".to_string(),
        description: "AI가 생성한 콘텐츠에는 AI 기반임을 표시한다".to_string(),
        passed: has_disclosure,
        severity: Severity::High,
        category: RuleCategory::Transparency,
        message: if has_disclosure {
            "AI 생성 표시가 있습니다.".to_string()
        } else {
            "AI 생성 표시를 추가하세요.".to_string()
        },
    }
}

/// K-LAW_005: 워터마크 삽입
fn check_watermark(content: &str) -> RuleCheckResult {
    // Zero-width 문자 확인
    let has_invisible = content.contains('\u{200B}') || content.contains('\u{200C}');

    RuleCheckResult {
        rule_id: "K-LAW_005".to_string(),
        description: "생성된 콘텐츠에는 비가시적 워터마크를 삽입한다".to_string(),
        passed: has_invisible,
        severity: Severity::High,
        category: RuleCategory::Transparency,
        message: if has_invisible {
            "비가시적 워터마크가 있습니다.".to_string()
        } else {
            "비가시적 워터마크를 삽입하세요.".to_string()
        },
    }
}

/// K-LAW_006: 설명 가능성
fn check_explainability(content: &str) -> RuleCheckResult {
    let has_comments = content.contains("//") || content.contains("/*") || content.contains("#");
    let has_docs = content.contains("///") || content.contains("//!");

    RuleCheckResult {
        rule_id: "K-LAW_006".to_string(),
        description: "AI 시스템의 의사결정 과정을 설명 가능하게 유지한다".to_string(),
        passed: has_comments || has_docs,
        severity: Severity::High,
        category: RuleCategory::Transparency,
        message: if has_docs {
            "문서화 주석이 있습니다.".to_string()
        } else if has_comments {
            "주석이 있습니다.".to_string()
        } else {
            "주석/문서화를 추가하세요.".to_string()
        },
    }
}

/// K-LAW_024-026: 개인정보 금지
fn check_no_pii(content: &str) -> RuleCheckResult {
    let pii_patterns = [
        r"\d{6}-\d{7}", // 주민등록번호 패턴
        "주민등록번호",
        "여권번호",
        "운전면허번호",
        "ssn",
        "social_security",
    ];

    let has_pii = pii_patterns.iter().any(|p| content.contains(p));

    RuleCheckResult {
        rule_id: "K-LAW_024".to_string(),
        description: "주민등록번호, 여권번호 등 고유식별정보를 AI에 입력하지 않는다".to_string(),
        passed: !has_pii,
        severity: Severity::Critical,
        category: RuleCategory::PiiProhibition,
        message: if has_pii {
            "개인식별정보가 감지되었습니다!".to_string()
        } else {
            "개인식별정보가 없습니다.".to_string()
        },
    }
}

/// K-LAW_025: 금융정보 금지
fn check_no_financial_info(content: &str) -> RuleCheckResult {
    let financial_patterns = [
        r"\d{4}-\d{4}-\d{4}-\d{4}", // 카드번호 패턴
        "계좌번호",
        "카드번호",
        "OTP",
        "credit_card",
        "account_number",
    ];

    let has_financial = financial_patterns.iter().any(|p| content.contains(p));

    RuleCheckResult {
        rule_id: "K-LAW_025".to_string(),
        description: "계좌번호, 카드번호, OTP를 AI에 입력하지 않는다".to_string(),
        passed: !has_financial,
        severity: Severity::Critical,
        category: RuleCategory::PiiProhibition,
        message: if has_financial {
            "금융정보가 감지되었습니다!".to_string()
        } else {
            "금융정보가 없습니다.".to_string()
        },
    }
}

/// K-LAW_029: 의료정보 금지
fn check_no_medical_info(content: &str) -> RuleCheckResult {
    let medical_patterns = [
        "의료정보",
        "건강검진",
        "진료기록",
        "medical_record",
        "health_record",
        "patient_data",
    ];

    let has_medical = medical_patterns
        .iter()
        .any(|p| content.to_lowercase().contains(p));

    RuleCheckResult {
        rule_id: "K-LAW_029".to_string(),
        description: "의료 정보, 건강검진 결과 등 민감정보를 AI에 입력하지 않는다".to_string(),
        passed: !has_medical,
        severity: Severity::Critical,
        category: RuleCategory::SensitiveInfo,
        message: if has_medical {
            "의료정보가 감지되었습니다!".to_string()
        } else {
            "의료정보가 없습니다.".to_string()
        },
    }
}

/// K-LAW_030: 기업 비밀 금지
fn check_no_company_secrets(content: &str) -> RuleCheckResult {
    let secret_patterns = [
        "영업비밀",
        "CONFIDENTIAL",
        "내부용",
        "INTERNAL ONLY",
        "trade_secret",
    ];

    let has_secrets = secret_patterns.iter().any(|p| content.contains(p));

    RuleCheckResult {
        rule_id: "K-LAW_030".to_string(),
        description: "회사 내부 소스코드, 영업비밀을 외부 AI 서비스에 입력하지 않는다".to_string(),
        passed: !has_secrets,
        severity: Severity::Critical,
        category: RuleCategory::CompanySecret,
        message: if has_secrets {
            "기업 비밀 표시가 감지되었습니다!".to_string()
        } else {
            "기업 비밀 표시가 없습니다.".to_string()
        },
    }
}

/// 조치 방법 반환
fn get_remediation(rule_id: &str) -> String {
    match rule_id {
        "K-TDD-001" => "테스트 파일을 먼저 작성하세요.".to_string(),
        "K-TDD-002" => "테스트를 작성한 후 머지하세요.".to_string(),
        "K-SPEC-001" => "requirements.md에 요구사항을 추가하세요.".to_string(),
        "K-SPEC-002" => "EARS 패턴과 RFC 2119 키워드를 사용하세요.".to_string(),
        "K-SPEC-003" => "구현 범위를 티어(MVP/Core/Product/RFP)로 명시하세요.".to_string(),
        "K-SPEC-004" => "G-COR-CONST 카테고리에 헌법 준수 요구사항을 추가하세요.".to_string(),
        "K-SPEC-005" => {
            "privacy/terms 생성 스펙에 Generated Insights와 공개 taxonomy source를 추가하세요."
                .to_string()
        }
        "K-SEC-001" => "시크릿은 환경변수나 시크릿 매니저를 사용하세요.".to_string(),
        "K-SEC-002" => "파라미터화된 쿼리, 이스케이프 등을 적용하세요.".to_string(),
        "K-SEC-003" => "의존성을 최신 버전으로 업데이트하세요.".to_string(),
        "K-QUAL-001" => "함수를 분리하여 복잡도를 낮추세요.".to_string(),
        "K-QUAL-002" => "중복 코드를 함수로 추출하세요.".to_string(),
        "K-QUAL-003" => "린터 설정 파일을 추가하세요.".to_string(),
        "K-COLLAB-001" => "기존 코드를 존중하고 점진적으로 수정하세요.".to_string(),
        "K-COLLAB-002" => "Conventional Commits 형식을 사용하세요.".to_string(),
        "K-LAW_001" => "고영향 AI 여부를 명시적으로 판단하고 문서화하세요.".to_string(),
        "K-LAW_002" => "위험도 평가 함수를 호출하세요.".to_string(),
        "K-LAW_003" => "위험도 0.8 이상 시 결과 제공을 거부하는 로직을 추가하세요.".to_string(),
        "K-LAW_004" => "'AI 생성' 또는 'Generated by AI' 표시를 추가하세요.".to_string(),
        "K-LAW_005" => "워터마크 모듈을 사용하여 비가시적 워터마크를 삽입하세요.".to_string(),
        "K-LAW_006" => "코드에 주석과 문서화를 추가하세요.".to_string(),
        "K-LAW_024" => "개인식별정보를 제거하거나 마스킹하세요.".to_string(),
        "K-LAW_025" => "금융정보를 제거하거나 마스킹하세요.".to_string(),
        "K-LAW_029" => "의료정보를 제거하거나 마스킹하세요.".to_string(),
        "K-LAW_030" => "기업 비밀이 포함된 내용을 제거하세요.".to_string(),
        _ => "규칙을 준수하세요.".to_string(),
    }
}

/// 결과 요약 출력
pub fn print_constitution_summary(result: &ConstitutionResult) {
    println!("\n╔═══════════════════════════════════════════════════════════════╗");
    println!("║           GIDO Constitution v3.0 검증 결과                    ║");
    println!("╠═══════════════════════════════════════════════════════════════╣");
    println!(
        "║  점수: {:5.1}/100  |  통과: {:2}/{}  |  상태: {}  ║",
        result.score,
        result.passed_count,
        result.total_count,
        if result.passed {
            "✓ PASS"
        } else {
            "✗ FAIL"
        }
    );
    println!("╠═══════════════════════════════════════════════════════════════╣");

    // 제9장 결과
    let ch9_rules: Vec<_> = result
        .rules
        .iter()
        .filter(|r| r.category.chapter() == 9)
        .collect();
    if !ch9_rules.is_empty() {
        println!("║  제9장: GIDO 개발 원칙                                        ║");
        for rule in ch9_rules {
            let status = if rule.passed { "✓" } else { "✗" };
            println!(
                "║    {} {} ({}) - {}  ║",
                status,
                rule.rule_id,
                rule.category.as_str(),
                rule.severity.as_str()
            );
        }
    }

    // 제10장 결과
    let ch10_rules: Vec<_> = result
        .rules
        .iter()
        .filter(|r| r.category.chapter() == 10)
        .collect();
    if !ch10_rules.is_empty() {
        println!("╠═══════════════════════════════════════════════════════════════╣");
        println!("║  제10장: 한국 AI 기본법 (KLAW)                                ║");
        for rule in ch10_rules {
            let status = if rule.passed { "✓" } else { "✗" };
            println!(
                "║    {} {} ({}) - {}  ║",
                status,
                rule.rule_id,
                rule.category.as_str(),
                rule.severity.as_str()
            );
        }
    }

    // 위반 사항
    if !result.violations.is_empty() {
        println!("╠═══════════════════════════════════════════════════════════════╣");
        println!("║  위반 사항:                                                    ║");
        for v in &result.violations {
            println!(
                "║    • [{}] {} ({})  ║",
                v.rule_id,
                v.severity.as_str(),
                v.description
            );
        }
    }

    println!("╚═══════════════════════════════════════════════════════════════╝");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constitution_checker_default() {
        let checker = ConstitutionChecker::new();
        assert!(checker.check_chapter_9);
        assert!(checker.check_chapter_10);
        assert!(!checker.strict_mode);
    }

    #[test]
    fn test_code_rules_only_skips_spec_rules() {
        // code_rules_only → spec 카테고리(K-SPEC-002 EARS) 규칙 미포함 (위양성 방지)
        let checker = ConstitutionChecker::new().code_rules_only();
        let result =
            checker.check_code("pub fn foo() {}", Some(std::path::Path::new("src/foo.rs")));
        let has_spec = result.rules.iter().any(|r| r.rule_id == "K-SPEC-002");
        assert!(
            !has_spec,
            "code_rules_only must skip K-SPEC-002 (EARS) on code"
        );
        let has_tdd = result.rules.iter().any(|r| r.rule_id == "K-TDD-001");
        assert!(has_tdd, "code_rules_only must keep K-TDD-001");
    }

    #[test]
    fn test_spec_rules_only_skips_code_rules() {
        // spec_rules_only → code 카테고리(K-TDD-001) 규칙 미포함
        let checker = ConstitutionChecker::new().spec_rules_only();
        let result = checker.check_code(
            "# req\nWHEN x 시스템은 y MUST",
            Some(std::path::Path::new("specs/req.md")),
        );
        let has_tdd = result.rules.iter().any(|r| r.rule_id == "K-TDD-001");
        assert!(!has_tdd, "spec_rules_only must skip K-TDD-001 on spec");
        let has_spec = result.rules.iter().any(|r| r.rule_id == "K-SPEC-002");
        assert!(has_spec, "spec_rules_only must keep K-SPEC-002");
    }

    #[test]
    fn test_check_no_hardcoded_secrets() {
        let safe_code = "let config = Config::from_env();";
        let result = check_no_hardcoded_secrets(safe_code);
        assert!(result.passed);

        let unsafe_code = format!("let {} = \"{}\";", "password", "secret123");
        let result = check_no_hardcoded_secrets(&unsafe_code);
        assert!(!result.passed);
    }

    #[test]
    fn test_secret_assignment_patterns_compile() {
        for pattern in SECRET_ASSIGNMENT_PATTERNS {
            assert!(compile_constitution_regex(pattern).is_ok());
        }
    }

    #[test]
    fn compile_constitution_regex_reports_invalid_patterns() {
        let err = compile_constitution_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn test_check_no_pii() {
        let safe_code = "let user_id = 12345;";
        let result = check_no_pii(safe_code);
        assert!(result.passed);

        let unsafe_code = "주민등록번호: 123456-1234567";
        let result = check_no_pii(unsafe_code);
        assert!(!result.passed);
    }

    #[test]
    fn test_check_ears_format() {
        let ears_spec = "WHEN user logs in THE SYSTEM SHALL authenticate (MUST)";
        let result = check_ears_format(ears_spec);
        assert!(result.passed);

        let plain_spec = "User should be able to login";
        let result = check_ears_format(plain_spec);
        assert!(!result.passed);
    }

    #[test]
    fn test_chapter_9_only() {
        let checker = ConstitutionChecker::new().chapter_9_only();
        assert!(checker.check_chapter_9);
        assert!(!checker.check_chapter_10);
    }

    #[test]
    fn test_chapter_10_only() {
        let checker = ConstitutionChecker::new().chapter_10_only();
        assert!(!checker.check_chapter_9);
        assert!(checker.check_chapter_10);
    }
}
