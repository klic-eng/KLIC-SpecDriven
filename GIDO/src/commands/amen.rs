//! Amen - 스펙 기반 코드 생성
//!
//! requirements.md를 기반으로 TDD 방식의 코드를 생성합니다.
//! 갭 분석 결과에 따라 자동 반복 개선을 수행할 수 있습니다.

use clap::Args;
use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};
use chrono::Local;
use regex::Regex;

use crate::utils::{LanguageTier, detect_project_tier};

/// Amen 명령어 인자
#[derive(Args, Clone)]
pub struct AmenArgs {
    /// 스펙 이름
    pub name: String,

    /// TDD 모드 (테스트 먼저 생성)
    #[arg(long)]
    pub tdd: bool,

    /// 자동 반복 개선 (갭 분석 → 코드 생성 반복)
    #[arg(long)]
    pub iterate: bool,

    /// 반복 최대 횟수 (기본: 3)
    #[arg(long, default_value = "3")]
    pub max_iterations: u32,

    /// 대상 매치율 (기본: 90)
    #[arg(long, default_value = "90")]
    pub target_rate: u32,

    /// 출력 디렉토리 (기본: src/)
    #[arg(short, long, default_value = "src")]
    pub output: String,

    /// 상세 출력
    #[arg(short, long)]
    pub verbose: bool,

    /// 드라이런 (실제 파일 생성 없이 시뮬레이션)
    #[arg(long)]
    pub dry_run: bool,

    /// 상태 확인 모드
    #[arg(long)]
    pub status: bool,

    /// 생성된 파일 목록 확인
    #[arg(long)]
    pub list: bool,
}

/// 생성할 코드 타입
#[derive(Debug, Clone, PartialEq)]
pub enum CodeType {
    /// 테스트 코드
    Test,
    /// 모델/타입 정의
    Model,
    /// 서비스/비즈니스 로직
    Service,
    /// API 핸들러
    Handler,
    /// 유틸리티
    Utility,
}

impl CodeType {
    pub fn name(&self) -> &'static str {
        match self {
            CodeType::Test => "test",
            CodeType::Model => "model",
            CodeType::Service => "service",
            CodeType::Handler => "handler",
            CodeType::Utility => "utility",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            CodeType::Test => "테스트 코드",
            CodeType::Model => "데이터 모델/타입",
            CodeType::Service => "비즈니스 로직",
            CodeType::Handler => "API 핸들러",
            CodeType::Utility => "유틸리티 함수",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            CodeType::Test => "🧪",
            CodeType::Model => "📦",
            CodeType::Service => "⚙️",
            CodeType::Handler => "🔌",
            CodeType::Utility => "🔧",
        }
    }
}

/// 코드 생성 계획
#[derive(Debug)]
pub struct GenerationPlan {
    pub spec_name: String,
    pub items: Vec<GenerationItem>,
    pub tier: LanguageTier,
    pub tdd_mode: bool,
}

/// 생성 항목
#[derive(Debug)]
pub struct GenerationItem {
    pub code_type: CodeType,
    pub file_path: String,
    pub description: String,
    pub requirement_ids: Vec<String>,
    pub priority: String,
}

/// 생성 결과
#[derive(Debug)]
pub struct GenerationResult {
    pub spec_name: String,
    pub files_created: Vec<String>,
    pub files_updated: Vec<String>,
    pub tests_created: usize,
    pub match_rate_before: f64,
    pub match_rate_after: f64,
    pub iterations: u32,
}

/// Amen 명령어 핸들러
pub fn handle_amen(args: AmenArgs) -> Result<(), String> {
    if args.status {
        return handle_status(&args.name);
    }

    if args.list {
        return handle_list(Some(&args.name));
    }

    handle_generate(
        &args.name,
        args.tdd,
        args.iterate,
        args.max_iterations,
        args.target_rate,
        &args.output,
        args.verbose,
        args.dry_run,
    )
}

// ============================================================================
// 코드 생성 (Generate)
// ============================================================================

fn handle_generate(
    spec_name: &str,
    tdd: bool,
    iterate: bool,
    max_iterations: u32,
    target_rate: u32,
    output_dir: &str,
    verbose: bool,
    dry_run: bool,
) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", format!("       🙏 Amen: {} 코드 생성", spec_name).cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    // 1. 스펙 확인
    let spec_dir = PathBuf::from(".specs").join(spec_name);
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", spec_name));
    }

    let req_path = spec_dir.join("requirements.md");
    if !req_path.exists() {
        return Err(format!("requirements.md가 없습니다. gido spec new {}를 먼저 실행하세요.", spec_name));
    }

    // 2. 스펙 검증
    println!("\n  {} 스펙 검증 중...", "🔍".cyan());
    let validation_result = validate_spec_for_generation(&req_path)?;
    if !validation_result.is_valid {
        println!("    {} 스펙 검증 실패", "✗".red());
        for error in &validation_result.errors {
            println!("      - {}", error.red());
        }
        return Err("스펙 검증 실패. gido spec validate를 실행하세요.".to_string());
    }
    println!("    {} 스펙 검증 통과 (점수: {})", "✓".green(), validation_result.score);

    // 3. 프로젝트 언어 티어 감지
    let tier = detect_project_tier(output_dir);
    let tdd_guideline = tier.tdd_guideline();
    println!("    {} 프로젝트 티어: {} ({})", "🔤".cyan(), tier.name(), tier.description());
    println!("    {} TDD 레벨: {} (커버리지 {}%)", "🧪".cyan(), tdd_guideline.level.name(), tdd_guideline.coverage_target);

    // 4. 생성 계획 수립
    println!("\n  {} 생성 계획 수립 중...", "📋".cyan());
    let plan = create_generation_plan(spec_name, &req_path, tier, tdd)?;

    if plan.items.is_empty() {
        println!("    {} 생성할 항목이 없습니다.", "⚠".yellow());
        return Ok(());
    }

    println!("    {} 생성 항목: {} 개", "✓".green(), plan.items.len());

    if verbose || dry_run {
        println!("\n    {}", "생성 계획:".yellow());
        for item in &plan.items {
            println!("      {} {} → {}",
                item.code_type.icon(),
                item.code_type.description(),
                item.file_path.dimmed()
            );
            if verbose {
                println!("        {} ({})",
                    item.description.dimmed(),
                    item.requirement_ids.join(", ").dimmed()
                );
            }
        }
    }

    // 5. 드라이런 모드
    if dry_run {
        println!("\n  {} 드라이런 모드 - 실제 파일은 생성되지 않습니다.", "ℹ".blue());
        print_generation_summary(&plan);
        return Ok(());
    }

    // 6. 코드 생성 실행
    println!("\n  {} 코드 생성 중...", "⚙️".cyan());
    let mut result = execute_generation(&plan, output_dir, verbose)?;

    // 7. 갭 분석 (iterate 모드)
    if iterate {
        println!("\n  {} 자동 반복 개선 모드", "🔄".cyan());

        let mut current_iteration = 1;
        while current_iteration <= max_iterations {
            println!("\n    [{}/{}] 갭 분석 중...", current_iteration, max_iterations);

            // 갭 분석 실행
            let gap_result = run_gap_analysis(spec_name)?;
            result.match_rate_after = gap_result.match_rate;

            println!("      매치율: {}%", colorize_rate(gap_result.match_rate));

            if gap_result.match_rate >= target_rate as f64 {
                println!("      {} 목표 매치율 달성!", "✓".green());
                break;
            }

            if gap_result.missing_requirements.is_empty() {
                println!("      {} 추가 생성할 항목 없음", "ℹ".blue());
                break;
            }

            // 추가 코드 생성
            println!("      누락 요구사항: {} 건", gap_result.missing_requirements.len());
            let additional_plan = create_iteration_plan(spec_name, &gap_result, tier)?;

            if additional_plan.items.is_empty() {
                break;
            }

            let iteration_result = execute_generation(&additional_plan, output_dir, verbose)?;
            result.files_created.extend(iteration_result.files_created);
            result.files_updated.extend(iteration_result.files_updated);
            result.tests_created += iteration_result.tests_created;
            result.iterations = current_iteration;

            current_iteration += 1;
        }
    } else {
        // 단일 갭 분석
        let gap_result = run_gap_analysis(spec_name)?;
        result.match_rate_after = gap_result.match_rate;
    }

    // 8. 결과 출력
    print_generation_result(&result);

    // 9. tasks.md 업데이트
    update_tasks_file(&spec_dir, &result)?;

    Ok(())
}

// ============================================================================
// 스펙 검증
// ============================================================================

struct ValidationResult {
    is_valid: bool,
    score: u32,
    errors: Vec<String>,
    #[allow(dead_code)]
    warnings: Vec<String>,
}

fn validate_spec_for_generation(req_path: &Path) -> Result<ValidationResult, String> {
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

// ============================================================================
// 생성 계획 수립
// ============================================================================

fn create_generation_plan(
    spec_name: &str,
    req_path: &Path,
    tier: LanguageTier,
    tdd: bool,
) -> Result<GenerationPlan, String> {
    let content = fs::read_to_string(req_path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;

    let mut items = Vec::new();
    let snake_name = spec_name.replace("-", "_");

    // 1. 요구사항에서 코드 생성 항목 추출
    let requirements = extract_requirements_for_generation(&content);

    // 2. TDD 모드: 테스트 먼저
    if tdd {
        items.push(GenerationItem {
            code_type: CodeType::Test,
            file_path: format!("tests/{}_test.rs", snake_name),
            description: format!("{} 통합 테스트", spec_name),
            requirement_ids: requirements.iter().map(|r| r.id.clone()).collect(),
            priority: "MUST".to_string(),
        });
    }

    // 3. 모델/타입 생성
    let model_reqs: Vec<_> = requirements.iter()
        .filter(|r| r.keywords.iter().any(|k|
            k.contains("model") || k.contains("type") || k.contains("struct") ||
            k.contains("데이터") || k.contains("타입") || k.contains("모델")
        ))
        .collect();

    if !model_reqs.is_empty() {
        items.push(GenerationItem {
            code_type: CodeType::Model,
            file_path: format!("models/{}.rs", snake_name),
            description: format!("{} 데이터 모델", spec_name),
            requirement_ids: model_reqs.iter().map(|r| r.id.clone()).collect(),
            priority: "MUST".to_string(),
        });
    }

    // 4. 서비스/비즈니스 로직 생성
    let service_reqs: Vec<_> = requirements.iter()
        .filter(|r| r.priority == "MUST" || r.priority == "SHALL")
        .collect();

    if !service_reqs.is_empty() {
        items.push(GenerationItem {
            code_type: CodeType::Service,
            file_path: format!("services/{}.rs", snake_name),
            description: format!("{} 비즈니스 로직", spec_name),
            requirement_ids: service_reqs.iter().map(|r| r.id.clone()).collect(),
            priority: "MUST".to_string(),
        });
    }

    // 5. API 핸들러 생성 (API 관련 요구사항이 있는 경우)
    let handler_reqs: Vec<_> = requirements.iter()
        .filter(|r| r.keywords.iter().any(|k|
            k.contains("api") || k.contains("endpoint") || k.contains("http") ||
            k.contains("요청") || k.contains("응답") || k.contains("반환")
        ))
        .collect();

    if !handler_reqs.is_empty() {
        items.push(GenerationItem {
            code_type: CodeType::Handler,
            file_path: format!("handlers/{}.rs", snake_name),
            description: format!("{} API 핸들러", spec_name),
            requirement_ids: handler_reqs.iter().map(|r| r.id.clone()).collect(),
            priority: "SHOULD".to_string(),
        });
    }

    // 6. 단위 테스트 (TDD 모드가 아니어도 생성)
    if !tdd && !items.is_empty() {
        items.push(GenerationItem {
            code_type: CodeType::Test,
            file_path: format!("tests/{}_test.rs", snake_name),
            description: format!("{} 단위 테스트", spec_name),
            requirement_ids: requirements.iter()
                .filter(|r| r.priority == "MUST" || r.priority == "SHALL")
                .map(|r| r.id.clone())
                .collect(),
            priority: "SHOULD".to_string(),
        });
    }

    Ok(GenerationPlan {
        spec_name: spec_name.to_string(),
        items,
        tier,
        tdd_mode: tdd,
    })
}

/// 요구사항 추출 (생성용)
struct GenerationRequirement {
    id: String,
    #[allow(dead_code)]
    title: String,
    priority: String,
    keywords: Vec<String>,
}

fn extract_requirements_for_generation(content: &str) -> Vec<GenerationRequirement> {
    let mut requirements = Vec::new();

    // 요구사항 ID 패턴
    let header_re = Regex::new(r"###\s+([A-Z]{2,4}-\d{3}):\s*(.+)").ok();
    let priority_re = Regex::new(r"\(?(MUST|SHALL|SHOULD|MAY)\)?").ok();

    let lines: Vec<&str> = content.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];

        if let Some(ref re) = header_re {
            if let Some(caps) = re.captures(line) {
                let id = caps.get(1).map(|m| m.as_str()).unwrap_or("").to_string();
                let title = caps.get(2).map(|m| m.as_str()).unwrap_or("").to_string();

                let mut priority = "SHOULD".to_string();
                let mut keywords = Vec::new();

                // 다음 섹션까지 읽기
                i += 1;
                while i < lines.len() && !lines[i].starts_with("###") && !lines[i].starts_with("---") {
                    let desc_line = lines[i].trim();

                    if let Some(ref pre) = priority_re {
                        if let Some(pcaps) = pre.captures(desc_line) {
                            priority = pcaps.get(1).map(|m| m.as_str()).unwrap_or("SHOULD").to_string();
                        }
                    }

                    // 키워드 추출
                    keywords.extend(extract_keywords_from_text(desc_line));

                    i += 1;
                }

                keywords.extend(extract_keywords_from_text(&title));

                requirements.push(GenerationRequirement {
                    id,
                    title,
                    priority,
                    keywords,
                });

                continue;
            }
        }

        i += 1;
    }

    requirements
}

fn extract_keywords_from_text(text: &str) -> Vec<String> {
    let stopwords = [
        "the", "a", "an", "is", "are", "was", "were", "be", "been",
        "이", "가", "을", "를", "에", "에서", "으로", "와", "과",
        "하다", "한다", "해야", "되다", "된다", "있다", "없다",
    ];

    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| w.len() > 2)
        .map(|w| w.to_lowercase())
        .filter(|w| !stopwords.contains(&w.as_str()))
        .collect()
}

// ============================================================================
// 코드 생성 실행
// ============================================================================

fn execute_generation(
    plan: &GenerationPlan,
    output_dir: &str,
    verbose: bool,
) -> Result<GenerationResult, String> {
    let mut files_created = Vec::new();
    let mut files_updated = Vec::new();
    let mut tests_created = 0;

    for item in &plan.items {
        let file_path = PathBuf::from(output_dir).join(&item.file_path);

        // 디렉토리 생성
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
        }

        // 파일 존재 여부 확인
        let file_exists = file_path.exists();

        // 코드 생성
        let code = generate_code_content(item, &plan.spec_name)?;

        // 파일 쓰기
        fs::write(&file_path, code)
            .map_err(|e| format!("파일 쓰기 실패: {}", e))?;

        let path_str = file_path.to_string_lossy().to_string();
        if file_exists {
            files_updated.push(path_str.clone());
            if verbose {
                println!("    {} 업데이트: {}", "📝".yellow(), path_str);
            }
        } else {
            files_created.push(path_str.clone());
            if verbose {
                println!("    {} 생성: {}", "✨".green(), path_str);
            }
        }

        if item.code_type == CodeType::Test {
            tests_created += 1;
        }
    }

    Ok(GenerationResult {
        spec_name: plan.spec_name.clone(),
        files_created,
        files_updated,
        tests_created,
        match_rate_before: 0.0,
        match_rate_after: 0.0,
        iterations: 1,
    })
}

fn generate_code_content(
    item: &GenerationItem,
    spec_name: &str,
) -> Result<String, String> {
    let date = Local::now().format("%Y-%m-%d").to_string();
    let snake_name = spec_name.replace("-", "_");
    let pascal_name = spec_name
        .split('-')
        .map(|s| {
            let mut c = s.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect::<String>();

    let code = match item.code_type {
        CodeType::Test => generate_test_code(&snake_name, &pascal_name, &item.requirement_ids, &date),
        CodeType::Model => generate_model_code(&snake_name, &pascal_name, &item.requirement_ids, &date),
        CodeType::Service => generate_service_code(&snake_name, &pascal_name, &item.requirement_ids, &date),
        CodeType::Handler => generate_handler_code(&snake_name, &pascal_name, &item.requirement_ids, &date),
        CodeType::Utility => generate_utility_code(&snake_name, &pascal_name, &item.requirement_ids, &date),
    };

    Ok(code)
}

fn generate_test_code(snake_name: &str, pascal_name: &str, req_ids: &[String], date: &str) -> String {
    let mut code = format!(r#"//! {} 테스트
//!
//! 스펙: .specs/{}/requirements.md
//! 생성일: {}
//! 요구사항: {}

#[cfg(test)]
mod tests {{
    use super::*;

"#, pascal_name, snake_name.replace("_", "-"), date, req_ids.join(", "));

    for (i, req_id) in req_ids.iter().enumerate() {
        code.push_str(&format!(r#"    /// {} 테스트
    #[test]
    fn test_{}_requirement_{}() {{
        // Given: 초기 상태 설정
        // TODO: 테스트 데이터 준비

        // When: 테스트 대상 실행
        // TODO: 테스트 대상 호출

        // Then: 결과 검증
        // TODO: 어서션 추가
        assert!(true, "{} 요구사항 테스트 구현 필요");
    }}

"#, req_id, snake_name, i + 1, req_id));
    }

    code.push_str("}\n");
    code
}

fn generate_model_code(snake_name: &str, pascal_name: &str, req_ids: &[String], date: &str) -> String {
    format!(r#"//! {} 데이터 모델
//!
//! 스펙: .specs/{}/requirements.md
//! 생성일: {}
//! 요구사항: {}

use serde::{{Deserialize, Serialize}};

/// {} 모델
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {} {{
    /// 고유 식별자
    pub id: String,
    // TODO: 스펙에 따라 필드 추가
}}

impl {} {{
    /// 새 {} 인스턴스 생성
    pub fn new(id: impl Into<String>) -> Self {{
        Self {{
            id: id.into(),
        }}
    }}
}}

impl Default for {} {{
    fn default() -> Self {{
        Self {{
            id: String::new(),
        }}
    }}
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn test_{}_new() {{
        let instance = {}::new("test-id");
        assert_eq!(instance.id, "test-id");
    }}
}}
"#,
        pascal_name, snake_name.replace("_", "-"), date, req_ids.join(", "),
        pascal_name, pascal_name, pascal_name, pascal_name, pascal_name,
        snake_name, pascal_name
    )
}

fn generate_service_code(snake_name: &str, pascal_name: &str, req_ids: &[String], date: &str) -> String {
    format!(r#"//! {} 서비스
//!
//! 스펙: .specs/{}/requirements.md
//! 생성일: {}
//! 요구사항: {}

use std::error::Error;

/// {} 서비스 결과 타입
pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// {} 서비스
pub struct {}Service {{
    // TODO: 의존성 주입 필드 추가
}}

impl {}Service {{
    /// 새 서비스 인스턴스 생성
    pub fn new() -> Self {{
        Self {{}}
    }}

    // TODO: 각 요구사항에 대한 메서드 구현
    // 요구사항: {}
}}

impl Default for {}Service {{
    fn default() -> Self {{
        Self::new()
    }}
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn test_{}_service_new() {{
        let service = {}Service::new();
        // TODO: 서비스 초기화 테스트
    }}
}}
"#,
        pascal_name, snake_name.replace("_", "-"), date, req_ids.join(", "),
        pascal_name, pascal_name, pascal_name, pascal_name,
        req_ids.join(", "),
        pascal_name, snake_name, pascal_name
    )
}

fn generate_handler_code(snake_name: &str, pascal_name: &str, req_ids: &[String], date: &str) -> String {
    format!(r#"//! {} API 핸들러
//!
//! 스펙: .specs/{}/requirements.md
//! 생성일: {}
//! 요구사항: {}

use std::error::Error;

/// {} 핸들러 결과 타입
pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// {} API 요청
#[derive(Debug)]
pub struct {}Request {{
    // TODO: 요청 필드 추가
}}

/// {} API 응답
#[derive(Debug)]
pub struct {}Response {{
    pub success: bool,
    pub message: String,
    // TODO: 응답 필드 추가
}}

/// {} 핸들러
pub async fn handle_{}(request: {}Request) -> Result<{}Response> {{
    // TODO: 요구사항 구현
    // 요구사항: {}

    Ok({}Response {{
        success: true,
        message: "OK".to_string(),
    }})
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[tokio::test]
    async fn test_handle_{}() {{
        let request = {}Request {{}};
        let response = handle_{}(request).await;
        assert!(response.is_ok());
    }}
}}
"#,
        pascal_name, snake_name.replace("-", "_"), date, req_ids.join(", "),
        pascal_name, pascal_name, pascal_name, pascal_name, pascal_name,
        pascal_name, snake_name, pascal_name, pascal_name,
        req_ids.join(", "),
        pascal_name,
        snake_name, pascal_name, snake_name
    )
}

fn generate_utility_code(snake_name: &str, pascal_name: &str, req_ids: &[String], date: &str) -> String {
    format!(r#"//! {} 유틸리티
//!
//! 스펙: .specs/{}/requirements.md
//! 생성일: {}
//! 요구사항: {}

/// {} 관련 유틸리티 함수
pub mod {} {{
    // TODO: 유틸리티 함수 구현
    // 요구사항: {}
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn test_{}_utils() {{
        // TODO: 유틸리티 테스트
    }}
}}
"#,
        pascal_name, snake_name.replace("_", "-"), date, req_ids.join(", "),
        pascal_name, snake_name, req_ids.join(", "),
        snake_name
    )
}

// ============================================================================
// 갭 분석 연동
// ============================================================================

struct GapAnalysisResult {
    match_rate: f64,
    missing_requirements: Vec<String>,
}

fn run_gap_analysis(spec_name: &str) -> Result<GapAnalysisResult, String> {
    // Gap 분석 실행 (간소화 - 실제로는 gap.rs의 로직 재사용)
    let spec_dir = PathBuf::from(".specs").join(spec_name);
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

fn create_iteration_plan(
    spec_name: &str,
    gap_result: &GapAnalysisResult,
    tier: LanguageTier,
) -> Result<GenerationPlan, String> {
    // 누락된 요구사항에 대한 추가 생성 계획
    let items = gap_result.missing_requirements.iter()
        .map(|req_id| GenerationItem {
            code_type: CodeType::Service,
            file_path: format!("services/{}_{}.rs", spec_name.replace("-", "_"), req_id.to_lowercase()),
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

// ============================================================================
// 상태 확인 (Status)
// ============================================================================

fn handle_status(spec_name: &str) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", format!("       📊 Amen 상태: {}", spec_name).cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let spec_dir = PathBuf::from(".specs").join(spec_name);
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", spec_name));
    }

    // 스펙 파일 상태
    let req_path = spec_dir.join("requirements.md");
    let design_path = spec_dir.join("design.md");
    let tasks_path = spec_dir.join("tasks.md");

    println!("\n  {}", "스펙 파일:".yellow());
    println!("    {} requirements.md", if req_path.exists() { "✅" } else { "❌" });
    println!("    {} design.md", if design_path.exists() { "✅" } else { "⚠️ (선택)" });
    println!("    {} tasks.md", if tasks_path.exists() { "✅" } else { "⚠️ (선택)" });

    // 갭 분석
    let gap_result = run_gap_analysis(spec_name)?;
    println!("\n  {}", "갭 분석:".yellow());
    println!("    매치율: {}%", colorize_rate(gap_result.match_rate));

    // 권장 조치
    println!("\n  {}", "권장 조치:".yellow());
    if gap_result.match_rate < 70.0 {
        println!("    {} gido amen {} --tdd --iterate", "→".dimmed(), spec_name);
        println!("      TDD 모드로 자동 반복 개선 권장");
    } else if gap_result.match_rate < 90.0 {
        println!("    {} gido amen {}", "→".dimmed(), spec_name);
        println!("      추가 구현 필요");
    } else {
        println!("    {} 구현 완료 상태", "✅".green());
        println!("    {} gido spec status {} 로 최종 확인", "→".dimmed(), spec_name);
    }

    println!("\n{}", "═══════════════════════════════════════════════".cyan());

    Ok(())
}

// ============================================================================
// 생성된 파일 목록 (List)
// ============================================================================

fn handle_list(spec_name: Option<&str>) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📁 생성된 코드 목록".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let specs_dir = PathBuf::from(".specs");
    if !specs_dir.exists() {
        println!("\n  {} 스펙이 없습니다.", "⚠".yellow());
        return Ok(());
    }

    let specs: Vec<_> = if let Some(name) = spec_name {
        vec![specs_dir.join(name)]
    } else {
        fs::read_dir(&specs_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .map(|e| e.path())
            .collect()
    };

    for spec_path in specs {
        let name = spec_path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        println!("\n  {} {}", "📜".cyan(), name.bold());

        // 관련 파일 검색
        let snake_name = name.replace("-", "_");

        let mut found_files = Vec::new();
        for dir in &["src", "tests", "lib"] {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.to_string_lossy().contains(&snake_name) {
                        found_files.push(path);
                    }
                }
            }
        }

        if found_files.is_empty() {
            println!("    {} 생성된 파일 없음", "ℹ".blue());
        } else {
            for file in &found_files {
                println!("    {} {}", "📄".dimmed(), file.display());
            }
        }
    }

    println!("\n{}", "═══════════════════════════════════════════════".cyan());

    Ok(())
}

// ============================================================================
// 유틸리티
// ============================================================================

fn print_generation_summary(plan: &GenerationPlan) {
    println!("\n  {}", "생성 요약:".yellow());
    println!("    스펙: {}", plan.spec_name);
    println!("    티어: {} ({})", plan.tier.name(), plan.tier.description());
    println!("    TDD 모드: {}", if plan.tdd_mode { "활성화" } else { "비활성화" });
    println!("    생성 항목: {} 개", plan.items.len());

    for item in &plan.items {
        println!("      {} {} → {}",
            item.code_type.icon(),
            item.code_type.description(),
            item.file_path
        );
    }
}

fn print_generation_result(result: &GenerationResult) {
    println!("\n{}", "═══════════════════════════════════════════════".green());
    println!("{}", "       ✅ Amen 완료".green().bold());
    println!("{}", "═══════════════════════════════════════════════".green());

    println!("\n  {}", "생성 결과:".yellow());
    println!("    생성된 파일: {} 개", result.files_created.len());
    println!("    업데이트된 파일: {} 개", result.files_updated.len());
    println!("    테스트 파일: {} 개", result.tests_created);

    if result.iterations > 1 {
        println!("    반복 횟수: {} 회", result.iterations);
    }

    if result.match_rate_after > 0.0 {
        println!("\n  {}", "매치율:".yellow());
        if result.match_rate_before > 0.0 {
            println!("    이전: {}%", result.match_rate_before as u32);
        }
        println!("    현재: {}%", colorize_rate(result.match_rate_after));
    }

    println!("\n  {}", "다음 단계:".yellow());
    println!("    1. {} - 갭 분석", format!("gido gap analyze {}", result.spec_name).cyan());
    println!("    2. {} - 테스트 실행", "cargo test".cyan());
    println!("    3. {} - 상태 확인", format!("gido spec status {}", result.spec_name).cyan());
}

fn update_tasks_file(spec_dir: &Path, result: &GenerationResult) -> Result<(), String> {
    let tasks_path = spec_dir.join("tasks.md");

    if !tasks_path.exists() {
        return Ok(());
    }

    let content = fs::read_to_string(&tasks_path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // 진행률 업데이트
    let updated = content
        .replace("status: pending", "status: in_progress")
        .replace("completed: 0", &format!("completed: {}", result.files_created.len()))
        .replace("percentage: 0", &format!("percentage: {}", (result.match_rate_after as u32).min(100)));

    fs::write(&tasks_path, updated)
        .map_err(|e| format!("파일 쓰기 실패: {}", e))?;

    Ok(())
}

fn colorize_rate(rate: f64) -> colored::ColoredString {
    let rate_str = format!("{}", rate as u32);
    if rate >= 90.0 {
        rate_str.green()
    } else if rate >= 70.0 {
        rate_str.yellow()
    } else {
        rate_str.red()
    }
}
