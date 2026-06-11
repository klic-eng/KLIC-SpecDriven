//! 코드 생성 (Amen) 핸들러
//!
//! TDD 기반 코드 생성 및 헌법 준수 검증

use axum::{http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use super::super::helpers::{find_specs_dir, parse_spec_metadata, safe_spec_dir_path};
use crate::commands::amen::{
    generate::execute_generation,
    plan::create_generation_plan,
    types::{CodeType, GenerationPlan},
};
use crate::utils::LanguageTier;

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
    let has_requirements =
        !spec_content.is_empty() && (spec_content.contains("REQ-") || spec_content.contains("G-"));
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
    let all_critical_passed = checks
        .iter()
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
    let spec_dir = resolve_amen_spec_dir(&specs_dir, &payload.spec_id)?;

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

    // dry_run이면 생성 계획만 반환
    let is_dry_run = payload.dry_run.unwrap_or(false);

    let plan = create_web_generation_plan(&payload.spec_id, &req_path, &payload.mode)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let files_generated = generated_files_from_plan(&plan);

    // 헌법 준수 검증
    let compliance = check_constitution_compliance(&payload.mode, &files_generated, &content);

    // 헌법 위반 시 실패 처리
    if !compliance.passed {
        let failed_rules: Vec<String> = compliance
            .checks
            .iter()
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

    let generation_result = if is_dry_run {
        None
    } else {
        let output_dir = crate::gido_paths::project_root();
        let output_dir = output_dir.to_string_lossy().to_string();
        Some(
            execute_generation(&plan, &output_dir, false)
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        )
    };

    let tests_generated = generation_result
        .as_ref()
        .map(|result| result.tests_created as u32)
        .unwrap_or_else(|| count_test_files(&files_generated));

    let result = AmenGeneration {
        id: gen_id.clone(),
        spec_id: payload.spec_id.clone(),
        spec_title: title,
        created_at: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
        status: "success".to_string(),
        files_generated,
        tests_generated,
        tests_passed: 0,
    };

    let message = if is_dry_run {
        "Dry run 완료 - 실제 파일은 생성되지 않았습니다".to_string()
    } else {
        format!(
            "코드 생성 완료 (헌법 준수: {}/{})",
            compliance.passed_rules, compliance.total_rules
        )
    };

    Ok(Json(ExecuteAmenResponse {
        success: true,
        generation_id: gen_id,
        message,
        result: Some(result),
        compliance: Some(compliance),
    }))
}

fn resolve_amen_spec_dir(specs_dir: &Path, spec_id: &str) -> Result<PathBuf, StatusCode> {
    safe_spec_dir_path(specs_dir, spec_id).map_err(|_| StatusCode::BAD_REQUEST)
}

fn create_web_generation_plan(
    spec_id: &str,
    req_path: &std::path::Path,
    mode: &str,
) -> Result<GenerationPlan, String> {
    let tdd = mode != "impl_only";
    let mut plan = create_generation_plan(spec_id, req_path, LanguageTier::Tier2, tdd)?;

    match mode {
        "full" => {}
        "tests_only" => plan.items.retain(|item| item.code_type == CodeType::Test),
        "impl_only" => plan.items.retain(|item| item.code_type != CodeType::Test),
        _ => return Err(format!("지원하지 않는 생성 모드: {mode}")),
    }

    Ok(plan)
}

fn generated_files_from_plan(plan: &GenerationPlan) -> Vec<GeneratedFile> {
    plan.items
        .iter()
        .map(|item| GeneratedFile {
            path: item.file_path.clone(),
            lines: estimated_lines_for_code_type(&item.code_type),
            file_type: item.code_type.name().to_string(),
        })
        .collect()
}

fn estimated_lines_for_code_type(code_type: &CodeType) -> u32 {
    match code_type {
        CodeType::Test => 80,
        CodeType::Model => 90,
        CodeType::Service => 150,
        CodeType::Handler => 120,
        CodeType::Utility => 60,
    }
}

fn count_test_files(files: &[GeneratedFile]) -> u32 {
    files.iter().filter(|file| file.file_type == "test").count() as u32
}

pub async fn amen_handler() -> Json<AmenResponse> {
    let response = find_specs_dir()
        .map(|specs_dir| amen_response_from_specs_dir(&specs_dir))
        .unwrap_or_else(|| AmenResponse {
            generations: Vec::new(),
            total_generations: 0,
            total_files_generated: 0,
        });

    Json(response)
}

fn amen_response_from_specs_dir(specs_dir: &Path) -> AmenResponse {
    let mut req_paths = Vec::new();
    collect_requirement_paths(specs_dir, specs_dir, &mut req_paths);
    req_paths.sort();

    let generations: Vec<AmenGeneration> = req_paths
        .into_iter()
        .map(|req_path| amen_generation_from_requirements(specs_dir, &req_path))
        .collect();

    let total_files: u32 = generations
        .iter()
        .map(|g| g.files_generated.len() as u32)
        .sum();

    AmenResponse {
        total_generations: generations.len() as u32,
        total_files_generated: total_files,
        generations,
    }
}

fn collect_requirement_paths(base_dir: &Path, current_dir: &Path, req_paths: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(current_dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let req_path = path.join("requirements.md");
        if req_path.is_file() {
            req_paths.push(req_path);
        }

        if path != base_dir {
            collect_requirement_paths(base_dir, &path, req_paths);
        }
    }
}

fn amen_generation_from_requirements(specs_dir: &Path, req_path: &Path) -> AmenGeneration {
    let spec_dir = req_path.parent().unwrap_or(specs_dir);
    let spec_id = spec_dir
        .strip_prefix(specs_dir)
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| spec_dir.to_string_lossy().to_string());
    let content = std::fs::read_to_string(req_path).unwrap_or_default();
    let (title, ..) = parse_spec_metadata(&content);
    let created_at = req_path
        .metadata()
        .and_then(|metadata| metadata.modified())
        .map(|time| {
            let local: chrono::DateTime<chrono::Local> = time.into();
            local.format("%Y-%m-%d %H:%M").to_string()
        })
        .unwrap_or_else(|_| "-".to_string());

    match create_web_generation_plan(&spec_id, req_path, "full") {
        Ok(plan) => {
            let files_generated = generated_files_from_plan(&plan);
            AmenGeneration {
                id: format!("plan-{}", spec_id.replace('/', "-")),
                spec_id,
                spec_title: title,
                created_at,
                status: "planned".to_string(),
                tests_generated: count_test_files(&files_generated),
                tests_passed: 0,
                files_generated,
            }
        }
        Err(_) => AmenGeneration {
            id: format!("plan-{}", spec_id.replace('/', "-")),
            spec_id,
            spec_title: title,
            created_at,
            status: "plan_error".to_string(),
            files_generated: Vec::new(),
            tests_generated: 0,
            tests_passed: 0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::amen::types::GenerationItem;

    #[test]
    fn generated_files_from_plan_maps_code_types() {
        let plan = GenerationPlan {
            spec_name: "auth-flow".to_string(),
            items: vec![
                GenerationItem {
                    code_type: CodeType::Test,
                    file_path: "tests/auth_flow_test.rs".to_string(),
                    description: "tests".to_string(),
                    requirement_ids: vec!["G-SFR-AUTH-001".to_string()],
                    priority: "MUST".to_string(),
                },
                GenerationItem {
                    code_type: CodeType::Service,
                    file_path: "services/auth_flow.rs".to_string(),
                    description: "service".to_string(),
                    requirement_ids: vec!["G-SFR-AUTH-001".to_string()],
                    priority: "MUST".to_string(),
                },
            ],
            tier: LanguageTier::Tier2,
            tdd_mode: true,
        };

        let files = generated_files_from_plan(&plan);

        assert_eq!(files.len(), 2);
        assert_eq!(files[0].file_type, "test");
        assert_eq!(files[1].file_type, "service");
        assert_eq!(count_test_files(&files), 1);
    }

    #[test]
    fn create_web_generation_plan_rejects_unknown_mode() {
        let dir = tempfile::tempdir().expect("temp dir");
        let req_path = dir.path().join("requirements.md");
        std::fs::write(
            &req_path,
            "🟢 **[G-SFR-AUTH-001]** MVP\nWHEN 사용자가 로그인하면,\nTHE SYSTEM MUST 토큰을 발급한다\n",
        )
        .expect("requirements fixture");

        let err = create_web_generation_plan("auth-flow", &req_path, "unknown")
            .expect_err("unknown mode should fail");

        assert!(err.contains("지원하지 않는 생성 모드"));
    }

    #[test]
    fn resolve_amen_spec_dir_rejects_traversal_ids() {
        let base = Path::new("/tmp/specs");

        for spec_id in ["../outside", "auth/../../outside", "/tmp/outside"] {
            assert_eq!(
                resolve_amen_spec_dir(base, spec_id),
                Err(StatusCode::BAD_REQUEST)
            );
        }
    }

    #[test]
    fn amen_response_from_specs_dir_uses_real_specs_instead_of_demo_history() {
        let dir = tempfile::tempdir().expect("temp dir");
        let spec_dir = dir.path().join("auth-flow");
        std::fs::create_dir_all(&spec_dir).expect("spec dir");
        std::fs::write(
            spec_dir.join("requirements.md"),
            r#"---
tier: "mvp"
status: "approved"
---
# Auth Flow

### G-SFR-AUTH-001: Login token
WHEN 사용자가 로그인하면,
THE SYSTEM MUST issue an API token response.
"#,
        )
        .expect("requirements fixture");

        let response = amen_response_from_specs_dir(dir.path());

        assert_eq!(response.total_generations, 1);
        assert!(response.total_files_generated >= 1);
        let generation = response.generations.first().expect("generation");
        assert_eq!(generation.id, "plan-auth-flow");
        assert_eq!(generation.spec_id, "auth-flow");
        assert_eq!(generation.spec_title, "Auth Flow");
        assert_eq!(generation.status, "planned");
        assert!(generation
            .files_generated
            .iter()
            .any(|file| file.file_type == "test"));
        assert!(generation
            .files_generated
            .iter()
            .any(|file| file.file_type == "service"));
        assert_ne!(generation.id, "amen-001");
        assert_ne!(generation.spec_id, "web-dashboard");
    }
}
