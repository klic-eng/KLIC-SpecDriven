//! 코드 생성 (Amen) 핸들러
//!
//! TDD 기반 코드 생성 및 헌법 준수 검증

use axum::{
    response::Json,
    http::StatusCode,
};
use serde::{Deserialize, Serialize};

use super::super::helpers::{find_specs_dir, parse_spec_metadata};

// ═══════════════════════════════════════════════════════════════════════════
// 타입 정의
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Serialize)]
pub struct AmenResponse {
    pub generations: Vec<AmenGeneration>,
    pub total_generations: u32,
    pub total_files_generated: u32,
}

#[derive(Serialize)]
pub struct AmenGeneration {
    pub id: String,
    pub spec_id: String,
    pub spec_title: String,
    pub created_at: String,
    pub status: String,
    pub files_generated: Vec<GeneratedFile>,
    pub tests_generated: u32,
    pub tests_passed: u32,
}

#[derive(Serialize)]
pub struct GeneratedFile {
    pub path: String,
    pub lines: u32,
    #[serde(rename = "type")]
    pub file_type: String,
}

#[derive(Deserialize)]
pub struct ExecuteAmenRequest {
    pub spec_id: String,
    pub mode: String, // "full" | "tests_only" | "impl_only"
    pub dry_run: Option<bool>,
}

#[derive(Serialize, Clone)]
pub struct ConstitutionCheck {
    pub rule_id: String,
    pub rule: String,
    pub severity: String,
    pub compliant: bool,
    pub message: Option<String>,
}

#[derive(Serialize)]
pub struct ExecuteAmenResponse {
    pub success: bool,
    pub generation_id: String,
    pub message: String,
    pub result: Option<AmenGeneration>,
    pub compliance: Option<ComplianceResult>,
}

#[derive(Serialize)]
pub struct ComplianceResult {
    pub passed: bool,
    pub total_rules: u32,
    pub passed_rules: u32,
    pub failed_rules: u32,
    pub checks: Vec<ConstitutionCheck>,
}

// ═══════════════════════════════════════════════════════════════════════════
// 헬퍼 함수
// ═══════════════════════════════════════════════════════════════════════════

// 헌법 준수 검증 함수
fn check_constitution_compliance(
    mode: &str,
    files: &[GeneratedFile],
    spec_content: &str,
) -> ComplianceResult {
    let mut checks = Vec::new();

    // K-TDD-001: 테스트 먼저 작성 (TDD)
    let has_tests = files.iter().any(|f| f.file_type == "test");
    let test_001_compliant = mode == "tests_only" || mode == "full" && has_tests;
    checks.push(ConstitutionCheck {
        rule_id: "K-TDD-001".to_string(),
        rule: "프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성한다".to_string(),
        severity: "critical".to_string(),
        compliant: test_001_compliant,
        message: if test_001_compliant {
            None
        } else {
            Some("테스트 코드가 생성되지 않았습니다".to_string())
        },
    });

    // K-TDD-002: 테스트 없이 머지 금지
    checks.push(ConstitutionCheck {
        rule_id: "K-TDD-002".to_string(),
        rule: "테스트 없이 머지하지 않는다".to_string(),
        severity: "critical".to_string(),
        compliant: has_tests || mode == "tests_only",
        message: if has_tests || mode == "tests_only" {
            None
        } else {
            Some("테스트 파일이 없습니다".to_string())
        },
    });

    // K-SPEC-001: requirements.md에 없는 기능 금지
    // REQ- 또는 G- (GIDO 형식) 요구사항 ID 확인
    let has_requirements = !spec_content.is_empty() &&
        (spec_content.contains("REQ-") || spec_content.contains("G-"));
    checks.push(ConstitutionCheck {
        rule_id: "K-SPEC-001".to_string(),
        rule: "requirements.md에 없는 기능은 구현하지 않는다".to_string(),
        severity: "critical".to_string(),
        compliant: has_requirements,
        message: if has_requirements {
            None
        } else {
            Some("requirements.md에 요구사항 ID(REQ- 또는 G-)가 없습니다".to_string())
        },
    });

    // K-SEC-001: 시크릿 하드코딩 금지 (시뮬레이션에서는 항상 통과)
    checks.push(ConstitutionCheck {
        rule_id: "K-SEC-001".to_string(),
        rule: "시크릿을 코드에 하드코딩하지 않는다".to_string(),
        severity: "critical".to_string(),
        compliant: true,
        message: None,
    });

    // K-QUAL-001: 순환 복잡도 10 이하 (시뮬레이션에서는 항상 통과)
    checks.push(ConstitutionCheck {
        rule_id: "K-QUAL-001".to_string(),
        rule: "순환 복잡도 10을 초과하지 않는다".to_string(),
        severity: "high".to_string(),
        compliant: true,
        message: None,
    });

    // K-LAW_004: AI 생성 콘텐츠 표시
    checks.push(ConstitutionCheck {
        rule_id: "K-LAW_004".to_string(),
        rule: "AI가 생성한 콘텐츠에는 AI 기반임을 표시한다".to_string(),
        severity: "high".to_string(),
        compliant: true,
        message: Some("생성된 코드에 AI 생성 주석이 포함됩니다".to_string()),
    });

    let passed_count = checks.iter().filter(|c| c.compliant).count() as u32;
    let failed_count = checks.iter().filter(|c| !c.compliant).count() as u32;
    let all_critical_passed = checks.iter()
        .filter(|c| c.severity == "critical")
        .all(|c| c.compliant);

    ComplianceResult {
        passed: all_critical_passed,
        total_rules: checks.len() as u32,
        passed_rules: passed_count,
        failed_rules: failed_count,
        checks,
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// 핸들러
// ═══════════════════════════════════════════════════════════════════════════

pub async fn execute_amen_handler(
    axum::extract::Json(payload): axum::extract::Json<ExecuteAmenRequest>,
) -> Result<Json<ExecuteAmenResponse>, StatusCode> {
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_dir = specs_dir.join(&payload.spec_id);

    if !spec_dir.exists() {
        return Ok(Json(ExecuteAmenResponse {
            success: false,
            generation_id: String::new(),
            message: format!("스펙 '{}'을 찾을 수 없습니다", payload.spec_id),
            result: None,
            compliance: None,
        }));
    }

    // 새 생성 ID
    let gen_id = format!("amen-{}", chrono::Utc::now().timestamp_millis());

    // 스펙 제목 읽기
    let req_path = spec_dir.join("requirements.md");
    let content = std::fs::read_to_string(&req_path).unwrap_or_default();
    let (title, ..) = parse_spec_metadata(&content);

    // dry_run이면 시뮬레이션만
    let is_dry_run = payload.dry_run.unwrap_or(false);

    // 실제 코드 생성 (현재는 시뮬레이션)
    // TODO: 실제 TDD 코드 생성 로직 연동
    let files_generated = match payload.mode.as_str() {
        "tests_only" => vec![
            GeneratedFile {
                path: format!("tests/{}_test.rs", payload.spec_id.replace("-", "_")),
                lines: 80,
                file_type: "test".to_string(),
            },
        ],
        "impl_only" => vec![
            GeneratedFile {
                path: format!("src/{}.rs", payload.spec_id.replace("-", "_")),
                lines: 150,
                file_type: "source".to_string(),
            },
        ],
        _ => vec![
            GeneratedFile {
                path: format!("src/{}.rs", payload.spec_id.replace("-", "_")),
                lines: 150,
                file_type: "source".to_string(),
            },
            GeneratedFile {
                path: format!("tests/{}_test.rs", payload.spec_id.replace("-", "_")),
                lines: 80,
                file_type: "test".to_string(),
            },
        ],
    };

    // 헌법 준수 검증
    let compliance = check_constitution_compliance(&payload.mode, &files_generated, &content);

    // 헌법 위반 시 실패 처리
    if !compliance.passed {
        let failed_rules: Vec<String> = compliance.checks.iter()
            .filter(|c| !c.compliant && c.severity == "critical")
            .map(|c| format!("{}: {}", c.rule_id, c.message.as_deref().unwrap_or("위반")))
            .collect();

        return Ok(Json(ExecuteAmenResponse {
            success: false,
            generation_id: String::new(),
            message: format!("헌법 준수 검증 실패: {}", failed_rules.join(", ")),
            result: None,
            compliance: Some(compliance),
        }));
    }

    let result = AmenGeneration {
        id: gen_id.clone(),
        spec_id: payload.spec_id.clone(),
        spec_title: title,
        created_at: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
        status: "success".to_string(),
        files_generated,
        tests_generated: 5,
        tests_passed: 5,
    };

    let message = if is_dry_run {
        "Dry run 완료 - 실제 파일은 생성되지 않았습니다".to_string()
    } else {
        format!("코드 생성 완료 (헌법 준수: {}/{})", compliance.passed_rules, compliance.total_rules)
    };

    Ok(Json(ExecuteAmenResponse {
        success: true,
        generation_id: gen_id,
        message,
        result: Some(result),
        compliance: Some(compliance),
    }))
}

pub async fn amen_handler() -> Json<AmenResponse> {
    // 데모 데이터
    let generations = vec![
        AmenGeneration {
            id: "amen-001".to_string(),
            spec_id: "web-dashboard".to_string(),
            spec_title: "Web Dashboard".to_string(),
            created_at: "2026-01-25 14:30".to_string(),
            status: "success".to_string(),
            files_generated: vec![
                GeneratedFile {
                    path: "src/pages/Dashboard.tsx".to_string(),
                    lines: 120,
                    file_type: "source".to_string(),
                },
                GeneratedFile {
                    path: "src/pages/Dashboard.test.tsx".to_string(),
                    lines: 85,
                    file_type: "test".to_string(),
                },
            ],
            tests_generated: 5,
            tests_passed: 5,
        },
        AmenGeneration {
            id: "amen-002".to_string(),
            spec_id: "spec-export".to_string(),
            spec_title: "Spec Export".to_string(),
            created_at: "2026-01-25 10:15".to_string(),
            status: "success".to_string(),
            files_generated: vec![
                GeneratedFile {
                    path: "src/commands/export.rs".to_string(),
                    lines: 200,
                    file_type: "source".to_string(),
                },
                GeneratedFile {
                    path: "tests/export_test.rs".to_string(),
                    lines: 150,
                    file_type: "test".to_string(),
                },
                GeneratedFile {
                    path: "src/templates/export.toml".to_string(),
                    lines: 30,
                    file_type: "config".to_string(),
                },
            ],
            tests_generated: 8,
            tests_passed: 8,
        },
        AmenGeneration {
            id: "amen-003".to_string(),
            spec_id: "cli-cicd".to_string(),
            spec_title: "CLI CI/CD".to_string(),
            created_at: "2026-01-24 16:45".to_string(),
            status: "partial".to_string(),
            files_generated: vec![
                GeneratedFile {
                    path: ".github/workflows/ci.yml".to_string(),
                    lines: 80,
                    file_type: "config".to_string(),
                },
            ],
            tests_generated: 3,
            tests_passed: 2,
        },
    ];

    let total_files: u32 = generations.iter().map(|g| g.files_generated.len() as u32).sum();

    Json(AmenResponse {
        total_generations: generations.len() as u32,
        total_files_generated: total_files,
        generations,
    })
}
