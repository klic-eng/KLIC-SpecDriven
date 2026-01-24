//! 스펙(기도) 관리 명령어
//!
//! EARS + RFC 2119 형식의 스펙 생성, 검증, 관리

use clap::Subcommand;
use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};
use chrono::Local;
use dialoguer::{Input, Select, theme::ColorfulTheme};

use crate::utils::{TaskSize, PdcaLevel, LanguageTier, TddGuideline, get_pdca_level, get_language_tier, is_code_file, detect_project_tier};

/// 스펙 액션
#[derive(Subcommand, Clone)]
pub enum SpecAction {
    /// 새 스펙 생성
    New {
        /// 기능명 (예: user-auth, post-editor)
        name: String,
        /// 템플릿 사용 (api, ui, batch)
        #[arg(short, long)]
        template: Option<String>,
        /// 21개 질문으로 상세 요구사항 도출
        #[arg(long)]
        questions: bool,
        /// 프로젝트 스캔으로 작업 크기 자동 분류
        #[arg(long)]
        auto_classify: bool,
        /// 자동 분류 대상 경로 (기본: src/)
        #[arg(long, default_value = "src")]
        scan_path: String,
    },
    /// 스펙 검증 (EARS + RFC 2119)
    Validate {
        /// 기능명 (없으면 전체 검증)
        name: Option<String>,
        /// 엄격 모드 (경고도 오류 처리)
        #[arg(long)]
        strict: bool,
    },
    /// 스펙 목록 조회
    List {
        /// 상세 정보 표시
        #[arg(short, long)]
        verbose: bool,
    },
    /// 스펙 상태 확인
    Status {
        /// 기능명
        name: String,
    },
}

/// 스펙 명령어 핸들러
pub fn handle_spec(action: SpecAction) -> Result<(), String> {
    match action {
        SpecAction::New { name, template, questions, auto_classify, scan_path } => {
            handle_new(&name, template, questions, auto_classify, &scan_path)
        },
        SpecAction::Validate { name, strict } => handle_validate(name.as_deref(), strict),
        SpecAction::List { verbose } => handle_list(verbose),
        SpecAction::Status { name } => handle_status(&name),
    }
}

// ============================================================================
// 스펙 생성
// ============================================================================

/// 새 스펙 생성
fn handle_new(name: &str, template: Option<String>, questions: bool, auto_classify: bool, scan_path: &str) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📜 새 스펙(기도) 생성".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    // 스펙 디렉토리 경로
    let spec_dir = PathBuf::from(".specs").join(name);

    if spec_dir.exists() {
        return Err(format!("스펙이 이미 존재합니다: {}", spec_dir.display()));
    }

    // 디렉토리 생성
    fs::create_dir_all(&spec_dir)
        .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    let date = Local::now().format("%Y-%m-%d").to_string();

    // 자동 분류 (--auto-classify)
    let (task_size, pdca_level, scan_result) = if auto_classify {
        println!("\n  {} 프로젝트 스캔 중...", "🔍".cyan());
        let result = scan_project_for_classification(scan_path);
        println!("    {} 스캔 완료: {} 파일, {} 라인",
            "✓".green(),
            result.file_count,
            result.total_lines
        );
        println!("    {} 작업 크기: {} ({})",
            "📊".cyan(),
            result.task_size.name(),
            result.task_size.description()
        );
        println!("    {} PDCA 레벨: {} ({})",
            "📋".cyan(),
            result.pdca_level.name(),
            result.pdca_level.guidance(result.total_lines)
        );
        println!("    {} 주요 언어: {} ({})",
            "🔤".cyan(),
            result.primary_tier.name(),
            result.primary_tier.description()
        );
        let tdd = result.primary_tier.tdd_guideline();
        println!("    {} TDD 레벨: {} (커버리지 {}%)",
            "🧪".cyan(),
            tdd.level.name(),
            tdd.coverage_target
        );
        (Some(result.task_size), Some(result.pdca_level), Some(result))
    } else {
        (None, None, None)
    };

    // 21개 질문 모드
    let (description, requirements) = if questions {
        collect_21_questions(name)?
    } else {
        // 기본 대화형 입력
        let desc = prompt_description(name)?;
        let reqs = prompt_basic_requirements(name)?;
        (desc, reqs)
    };

    // 템플릿 선택
    let template_type = template.unwrap_or_else(|| "default".to_string());

    // requirements.md 생성 (자동 분류 정보 포함)
    let requirements_content = generate_requirements_md_with_classification(
        name, &date, &description, &requirements, &template_type,
        task_size.as_ref(), pdca_level.as_ref(), scan_result.as_ref()
    );
    let requirements_path = spec_dir.join("requirements.md");
    fs::write(&requirements_path, requirements_content)
        .map_err(|e| format!("requirements.md 쓰기 실패: {}", e))?;

    // design.md 생성 (빈 템플릿)
    let design_content = generate_design_md(name, &date);
    let design_path = spec_dir.join("design.md");
    fs::write(&design_path, design_content)
        .map_err(|e| format!("design.md 쓰기 실패: {}", e))?;

    // tasks.md 생성 (Tier별 TDD 가이드라인 포함)
    let tasks_content = generate_tasks_md_with_tdd(name, &date, scan_result.as_ref());
    let tasks_path = spec_dir.join("tasks.md");
    fs::write(&tasks_path, tasks_content)
        .map_err(|e| format!("tasks.md 쓰기 실패: {}", e))?;

    // 완료 메시지
    println!("\n{}", "═══════════════════════════════════════════════".green());
    println!("{}", "    ✅ 스펙 생성 완료".green().bold());
    println!("{}", "═══════════════════════════════════════════════".green());
    println!("\n  생성된 파일:");
    println!("    {} {}", "📄".cyan(), requirements_path.display());
    println!("    {} {}", "📐".cyan(), design_path.display());
    println!("    {} {}", "✅".cyan(), tasks_path.display());

    // 자동 분류 결과에 따른 권장 사항
    if let (Some(ts), Some(pl)) = (&task_size, &pdca_level) {
        println!("\n  {}", "자동 분류 결과:".yellow());
        match pl {
            PdcaLevel::None => {
                println!("    {} Quick Fix - 바로 구현 가능", "⚡".green());
            }
            PdcaLevel::Light => {
                println!("    {} Minor Change - PDCA 선택적", "📝".cyan());
            }
            PdcaLevel::Recommended => {
                println!("    {} Feature - design.md 작성 권장", "📐".yellow());
            }
            PdcaLevel::Required => {
                println!("    {} Major Feature - design.md 작성 필수", "🔴".red());
                println!("    {} gido plan {} 실행을 권장합니다", "→".dimmed(), name);
            }
        }
    }

    println!("\n  {}", "다음 단계:".yellow());
    println!("    1. {} - 스펙 검증", "gido spec validate".cyan());
    println!("    2. {} - 구현 계획 수립", "gido plan".cyan());
    println!("    3. {} - TDD 구현 시작", "gido amen".cyan());

    Ok(())
}

/// 기본 설명 입력
fn prompt_description(name: &str) -> Result<String, String> {
    println!("\n  {} {}", "기능:".yellow(), name.cyan());

    Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  기능 설명 (한 줄)")
        .interact_text()
        .map_err(|e| e.to_string())
}

/// 기본 요구사항 입력
fn prompt_basic_requirements(name: &str) -> Result<Vec<Requirement>, String> {
    println!("\n  {} (빈 줄 입력 시 종료)", "요구사항 입력:".yellow());

    let mut requirements = Vec::new();
    let mut idx = 1;
    let prefix = name.to_uppercase().chars().take(4).collect::<String>();

    loop {
        let req_id = format!("{}-{:03}", prefix, idx);

        let title: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("    {} 제목", req_id))
            .allow_empty(true)
            .interact_text()
            .map_err(|e| e.to_string())?;

        if title.is_empty() {
            break;
        }

        // 우선순위 선택
        let priorities = vec!["MUST (필수)", "SHOULD (권장)", "MAY (선택)"];
        let priority_idx = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("    우선순위")
            .items(&priorities)
            .default(0)
            .interact()
            .map_err(|e| e.to_string())?;

        let priority = match priority_idx {
            0 => "MUST",
            1 => "SHOULD",
            _ => "MAY",
        };

        let description: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("    설명 (WHEN ... THE SYSTEM SHALL ...)")
            .interact_text()
            .map_err(|e| e.to_string())?;

        requirements.push(Requirement {
            id: req_id,
            title,
            priority: priority.to_string(),
            description,
        });

        idx += 1;
    }

    if requirements.is_empty() {
        // 기본 요구사항 추가
        requirements.push(Requirement {
            id: format!("{}-001", name.to_uppercase().chars().take(4).collect::<String>()),
            title: "기본 기능".to_string(),
            priority: "MUST".to_string(),
            description: format!("WHEN 사용자가 {}을(를) 요청하면 THE SYSTEM SHALL 해당 기능을 수행해야 한다", name),
        });
    }

    Ok(requirements)
}

/// 21개 질문으로 요구사항 수집
fn collect_21_questions(name: &str) -> Result<(String, Vec<Requirement>), String> {
    use std::io::IsTerminal;

    if !std::io::stdin().is_terminal() {
        return Err("21개 질문은 대화형 터미널에서만 사용 가능합니다.".to_string());
    }

    println!("\n{}", "  📋 21개 질문으로 요구사항 도출".yellow().bold());
    println!("  {}\n", "(간단히 답하세요. 빈 칸은 건너뜁니다)".dimmed());

    let questions = [
        // 1-5: 기본 정보
        ("1. 이 기능의 한 줄 설명은?", true),
        ("2. 주요 사용자는 누구인가요?", true),
        ("3. 이 기능이 해결하는 문제는?", true),
        ("4. 성공 기준은 무엇인가요?", true),
        ("5. 핵심 유스케이스 하나를 설명해주세요", true),
        // 6-10: 기능 요구사항
        ("6. 필수 입력값은 무엇인가요?", false),
        ("7. 출력/결과물은 무엇인가요?", false),
        ("8. 데이터는 어디에 저장되나요?", false),
        ("9. 외부 연동이 필요한가요?", false),
        ("10. 에러 상황은 어떻게 처리하나요?", false),
        // 11-15: 비기능 요구사항
        ("11. 응답 시간 요구사항은? (예: 200ms 이내)", false),
        ("12. 동시 사용자 수는?", false),
        ("13. 보안 요구사항은?", false),
        ("14. 접근 권한은 누가 가지나요?", false),
        ("15. 로깅/모니터링 요구사항은?", false),
        // 16-18: 제약사항
        ("16. 기술 스택 제약은?", false),
        ("17. 기존 시스템과의 호환성은?", false),
        ("18. 예산/일정 제약은?", false),
        // 19-21: 검증
        ("19. 테스트 방법은?", false),
        ("20. 인수 조건은?", false),
        ("21. 추가로 고려할 사항은?", false),
    ];

    let mut answers: Vec<(String, String)> = Vec::new();

    for (question, required) in questions.iter() {
        let input: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("  {}", question))
            .allow_empty(!required)
            .interact_text()
            .map_err(|e| e.to_string())?;

        if !input.is_empty() {
            answers.push((question.to_string(), input));
        }
    }

    // 답변을 요구사항으로 변환
    let description = answers.get(0)
        .map(|(_, a)| a.clone())
        .unwrap_or_else(|| format!("{} 기능", name));

    let mut requirements = Vec::new();
    let prefix = name.to_uppercase().chars().take(4).collect::<String>();

    // 기능 요구사항 생성
    if let Some((_, usecase)) = answers.iter().find(|(q, _)| q.contains("유스케이스")) {
        requirements.push(Requirement {
            id: format!("{}-001", prefix),
            title: "핵심 유스케이스".to_string(),
            priority: "MUST".to_string(),
            description: format!("WHEN 사용자가 요청하면 THE SYSTEM SHALL {} 해야 한다", usecase),
        });
    }

    if let Some((_, input)) = answers.iter().find(|(q, _)| q.contains("입력값")) {
        requirements.push(Requirement {
            id: format!("{}-002", prefix),
            title: "입력 처리".to_string(),
            priority: "MUST".to_string(),
            description: format!("WHEN {}이(가) 입력되면 THE SYSTEM SHALL 유효성을 검증해야 한다", input),
        });
    }

    if let Some((_, output)) = answers.iter().find(|(q, _)| q.contains("출력")) {
        requirements.push(Requirement {
            id: format!("{}-003", prefix),
            title: "출력 생성".to_string(),
            priority: "MUST".to_string(),
            description: format!("WHEN 처리가 완료되면 THE SYSTEM SHALL {}을(를) 반환해야 한다", output),
        });
    }

    if let Some((_, error)) = answers.iter().find(|(q, _)| q.contains("에러")) {
        requirements.push(Requirement {
            id: format!("{}-004", prefix),
            title: "에러 처리".to_string(),
            priority: "SHOULD".to_string(),
            description: format!("WHEN 오류가 발생하면 THE SYSTEM SHALL {} 해야 한다", error),
        });
    }

    if let Some((_, perf)) = answers.iter().find(|(q, _)| q.contains("응답 시간")) {
        requirements.push(Requirement {
            id: format!("{}-005", prefix),
            title: "성능".to_string(),
            priority: "SHOULD".to_string(),
            description: format!("THE SYSTEM SHALL {} 내에 응답해야 한다", perf),
        });
    }

    if requirements.is_empty() {
        requirements.push(Requirement {
            id: format!("{}-001", prefix),
            title: "기본 기능".to_string(),
            priority: "MUST".to_string(),
            description: description.clone(),
        });
    }

    Ok((description, requirements))
}

// ============================================================================
// 스펙 검증
// ============================================================================

/// RFC 2119 키워드
const RFC_2119_KEYWORDS: &[&str] = &["MUST", "SHALL", "SHOULD", "MAY", "MUST NOT", "SHALL NOT", "SHOULD NOT"];

/// 모호한 표현
const AMBIGUOUS_TERMS: &[&str] = &[
    "빠르게", "적절히", "효율적으로", "사용자 친화적", "간단히",
    "필요에 따라", "가능하면", "적당히", "좋은", "나쁜",
    "quickly", "appropriately", "efficiently", "user-friendly", "simply",
];

/// 스펙 검증
fn handle_validate(name: Option<&str>, strict: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🔍 스펙 검증 (EARS + RFC 2119)".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let specs_dir = PathBuf::from(".specs");
    if !specs_dir.exists() {
        return Err(".specs 디렉토리가 없습니다. 먼저 gido spec new를 실행하세요.".to_string());
    }

    let specs = if let Some(n) = name {
        vec![specs_dir.join(n)]
    } else {
        // 모든 스펙 디렉토리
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
        let spec_name = spec_dir.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        let req_path = spec_dir.join("requirements.md");
        if !req_path.exists() {
            println!("\n  {} {} - requirements.md 없음", "⚠".yellow(), spec_name);
            continue;
        }

        let content = fs::read_to_string(&req_path)
            .map_err(|e| format!("파일 읽기 실패: {}", e))?;

        let result = validate_spec_content(&content, strict);
        total_score += result.score;
        total_specs += 1;

        // 결과 출력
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
    }

    // 전체 결과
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

/// 검증 결과
struct ValidationResult {
    score: usize,
    errors: Vec<String>,
    warnings: Vec<String>,
}

/// 스펙 내용 검증
fn validate_spec_content(content: &str, strict: bool) -> ValidationResult {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut score = 100;

    // 1. EARS 형식 검증 (WHEN ... THE SYSTEM SHALL ...)
    let has_ears = content.contains("WHEN") && content.contains("THE SYSTEM");
    if !has_ears {
        errors.push("EARS 형식이 없습니다 (WHEN ... THE SYSTEM SHALL ...)".to_string());
        score -= 20;
    }

    // 2. RFC 2119 키워드 검증
    let has_rfc_keyword = RFC_2119_KEYWORDS.iter().any(|kw| content.contains(kw));
    if !has_rfc_keyword {
        errors.push("RFC 2119 키워드가 없습니다 (MUST, SHALL, SHOULD, MAY)".to_string());
        score -= 20;
    }

    // 3. 요구사항 ID 검증
    let has_req_id = content.contains("-001") || content.contains("-01") ||
                     content.lines().any(|l| l.contains("###") && l.contains(":"));
    if !has_req_id {
        warnings.push("요구사항 ID가 없습니다 (예: AUTH-001)".to_string());
        score -= 10;
    }

    // 4. 모호한 표현 검증
    for term in AMBIGUOUS_TERMS {
        if content.to_lowercase().contains(&term.to_lowercase()) {
            warnings.push(format!("모호한 표현: '{}' → 구체적인 수치로 변경 권장", term));
            score -= 5;
        }
    }

    // 5. 검증 기준 확인
    let has_criteria = content.contains("검증") || content.contains("테스트") ||
                       content.contains("- [ ]") || content.contains("criteria");
    if !has_criteria {
        warnings.push("검증 기준이 명시되지 않았습니다".to_string());
        score -= 10;
    }

    // 6. GIVEN-WHEN-THEN 시나리오
    let has_scenario = content.contains("GIVEN") && content.contains("WHEN") && content.contains("THEN");
    if !has_scenario {
        warnings.push("GIVEN-WHEN-THEN 시나리오가 없습니다".to_string());
        score -= 5;
    }

    // 점수 보정
    score = score.max(0).min(100);

    // strict 모드에서 경고를 오류로 변환
    if strict && !warnings.is_empty() {
        errors.extend(warnings.clone());
        warnings.clear();
    }

    ValidationResult { score, errors, warnings }
}

/// 점수에 따른 색상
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

// ============================================================================
// 스펙 목록
// ============================================================================

fn handle_list(verbose: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📚 스펙(기도) 목록".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let specs_dir = PathBuf::from(".specs");
    if !specs_dir.exists() {
        println!("\n  {} .specs 디렉토리가 없습니다.", "⚠".yellow());
        println!("  {} 로 새 스펙을 생성하세요.", "gido spec new <name>".cyan());
        return Ok(());
    }

    let specs: Vec<_> = fs::read_dir(&specs_dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .collect();

    if specs.is_empty() {
        println!("\n  {} 등록된 스펙이 없습니다.", "⚠".yellow());
        return Ok(());
    }

    println!("\n  총 {} 개 스펙\n", specs.len().to_string().cyan());

    for entry in specs {
        let path = entry.path();
        let name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        let req_path = path.join("requirements.md");
        let has_req = req_path.exists();
        let has_design = path.join("design.md").exists();
        let has_tasks = path.join("tasks.md").exists();

        let status_icon = if has_req && has_design && has_tasks {
            "✅".green()
        } else if has_req {
            "📝".yellow()
        } else {
            "❌".red()
        };

        println!("  {} {}", status_icon, name.bold());

        if verbose {
            // 상태 읽기
            if has_req {
                if let Ok(content) = fs::read_to_string(&req_path) {
                    // frontmatter에서 status 추출
                    let status = content.lines()
                        .find(|l| l.starts_with("status:"))
                        .and_then(|l| l.split(':').nth(1))
                        .map(|s| s.trim())
                        .unwrap_or("unknown");
                    println!("      상태: {}", status);

                    // 요구사항 수 카운트
                    let req_count = content.matches("MUST").count() +
                                   content.matches("SHALL").count() +
                                   content.matches("SHOULD").count() +
                                   content.matches("MAY").count();
                    println!("      요구사항: {} 건", req_count);
                }
            }
            println!("      파일: {} {} {}",
                if has_req { "requirements.md".dimmed() } else { "".dimmed() },
                if has_design { "design.md".dimmed() } else { "".dimmed() },
                if has_tasks { "tasks.md".dimmed() } else { "".dimmed() }
            );
        }
    }

    println!("\n{}", "═══════════════════════════════════════════════".cyan());

    Ok(())
}

// ============================================================================
// 스펙 상태
// ============================================================================

fn handle_status(name: &str) -> Result<(), String> {
    let spec_dir = PathBuf::from(".specs").join(name);

    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", name));
    }

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", format!("       📜 스펙 상태: {}", name).cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let req_path = spec_dir.join("requirements.md");
    let design_path = spec_dir.join("design.md");
    let tasks_path = spec_dir.join("tasks.md");

    // 파일 상태
    println!("\n  {}", "파일 상태:".yellow());
    println!("    {} requirements.md", if req_path.exists() { "✅" } else { "❌" });
    println!("    {} design.md", if design_path.exists() { "✅" } else { "❌" });
    println!("    {} tasks.md", if tasks_path.exists() { "✅" } else { "❌" });

    // 요구사항 분석
    if req_path.exists() {
        let content = fs::read_to_string(&req_path).map_err(|e| e.to_string())?;

        let must_count = content.matches("MUST").count() + content.matches("SHALL").count();
        let should_count = content.matches("SHOULD").count();
        let may_count = content.matches("MAY").count();

        println!("\n  {}", "요구사항 분석:".yellow());
        println!("    {} MUST/SHALL: {} 건", "🔴", must_count);
        println!("    {} SHOULD: {} 건", "🟡", should_count);
        println!("    {} MAY: {} 건", "🟢", may_count);
    }

    // 태스크 진행률
    if tasks_path.exists() {
        let content = fs::read_to_string(&tasks_path).map_err(|e| e.to_string())?;

        let total_tasks = content.matches("- [ ]").count() + content.matches("- [x]").count();
        let completed_tasks = content.matches("- [x]").count();
        let progress = if total_tasks > 0 { completed_tasks * 100 / total_tasks } else { 0 };

        println!("\n  {}", "태스크 진행:".yellow());
        println!("    진행률: {}% ({}/{})", progress, completed_tasks, total_tasks);

        // 프로그레스 바
        let bar_width = 30;
        let filled = (progress * bar_width / 100) as usize;
        let empty = bar_width - filled;
        let bar = format!("[{}{}]", "█".repeat(filled), "░".repeat(empty));
        println!("    {}", if progress >= 80 { bar.green() } else if progress >= 50 { bar.yellow() } else { bar.red() });
    }

    println!("\n{}", "═══════════════════════════════════════════════".cyan());

    Ok(())
}

// ============================================================================
// 템플릿 생성
// ============================================================================

/// 요구사항 구조체
struct Requirement {
    id: String,
    title: String,
    priority: String,
    description: String,
}

// ============================================================================
// 프로젝트 스캔 및 자동 분류 (Phase 2.3)
// ============================================================================

/// 프로젝트 스캔 결과
struct ScanResult {
    file_count: usize,
    total_lines: usize,
    task_size: TaskSize,
    pdca_level: PdcaLevel,
    tier_breakdown: TierBreakdown,
    primary_tier: LanguageTier,
}

/// 언어 티어별 파일 분포
struct TierBreakdown {
    tier1: usize,
    tier2: usize,
    tier3: usize,
    tier4: usize,
    experimental: usize,
}

/// 프로젝트 스캔하여 작업 크기 분류
fn scan_project_for_classification(scan_path: &str) -> ScanResult {
    let path = Path::new(scan_path);

    let mut total_lines = 0usize;
    let mut file_count = 0usize;
    let mut tier_breakdown = TierBreakdown {
        tier1: 0, tier2: 0, tier3: 0, tier4: 0, experimental: 0,
    };

    // 제외 패턴
    let exclude_patterns = [
        "node_modules", ".git", "dist", "build", ".next",
        "__pycache__", ".venv", "venv", "coverage",
        ".pytest_cache", "target", ".cargo", "vendor",
        ".specs", ".gido", ".claude",
    ];

    if path.exists() && path.is_dir() {
        scan_directory_recursive(path, &exclude_patterns, &mut total_lines, &mut file_count, &mut tier_breakdown);
    } else if path.exists() && path.is_file() {
        // 단일 파일
        if let Ok(content) = fs::read_to_string(path) {
            total_lines = content.lines().count();
            file_count = 1;
            update_tier_breakdown(path.to_str().unwrap_or(""), &mut tier_breakdown);
        }
    }

    // 라인 수 기반 분류
    let task_size = classify_lines_to_task_size(total_lines);
    let pdca_level = get_pdca_level(&task_size);

    // 주요 언어 티어 결정 (가장 많은 파일 수 기준)
    let primary_tier = determine_primary_tier(&tier_breakdown);

    ScanResult {
        file_count,
        total_lines,
        task_size,
        pdca_level,
        tier_breakdown,
        primary_tier,
    }
}

/// 티어 분포에서 주요 티어 결정
fn determine_primary_tier(breakdown: &TierBreakdown) -> LanguageTier {
    let tiers = [
        (breakdown.tier1, LanguageTier::Tier1),
        (breakdown.tier2, LanguageTier::Tier2),
        (breakdown.tier3, LanguageTier::Tier3),
        (breakdown.tier4, LanguageTier::Tier4),
        (breakdown.experimental, LanguageTier::Experimental),
    ];

    tiers
        .into_iter()
        .max_by_key(|(count, _)| *count)
        .filter(|(count, _)| *count > 0)
        .map(|(_, tier)| tier)
        .unwrap_or(LanguageTier::Unknown)
}

/// 디렉토리 재귀 스캔
fn scan_directory_recursive(
    dir: &Path,
    exclude_patterns: &[&str],
    total_lines: &mut usize,
    file_count: &mut usize,
    tier_breakdown: &mut TierBreakdown,
) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        let path_str = path.to_string_lossy();

        // 제외 패턴 체크
        if exclude_patterns.iter().any(|p| path_str.contains(p)) {
            continue;
        }

        if path.is_dir() {
            scan_directory_recursive(&path, exclude_patterns, total_lines, file_count, tier_breakdown);
        } else if path.is_file() {
            let file_path = path.to_str().unwrap_or("");
            if is_code_file(file_path) {
                if let Ok(content) = fs::read_to_string(&path) {
                    *total_lines += content.lines().count();
                    *file_count += 1;
                    update_tier_breakdown(file_path, tier_breakdown);
                }
            }
        }
    }
}

/// 티어 분포 업데이트
fn update_tier_breakdown(file_path: &str, breakdown: &mut TierBreakdown) {
    let tier = get_language_tier(file_path);
    match tier {
        crate::utils::LanguageTier::Tier1 => breakdown.tier1 += 1,
        crate::utils::LanguageTier::Tier2 => breakdown.tier2 += 1,
        crate::utils::LanguageTier::Tier3 => breakdown.tier3 += 1,
        crate::utils::LanguageTier::Tier4 => breakdown.tier4 += 1,
        crate::utils::LanguageTier::Experimental => breakdown.experimental += 1,
        _ => {}
    }
}

/// 라인 수를 TaskSize로 분류
fn classify_lines_to_task_size(lines: usize) -> TaskSize {
    if lines < 10 {
        TaskSize::QuickFix
    } else if lines < 50 {
        TaskSize::MinorChange
    } else if lines < 200 {
        TaskSize::Feature
    } else {
        TaskSize::MajorFeature
    }
}

/// requirements.md 생성 (자동 분류 정보 포함)
fn generate_requirements_md_with_classification(
    name: &str,
    date: &str,
    description: &str,
    requirements: &[Requirement],
    template: &str,
    task_size: Option<&TaskSize>,
    pdca_level: Option<&PdcaLevel>,
    scan_result: Option<&ScanResult>,
) -> String {
    let mut md = String::new();

    // 자동 분류 정보 섹션
    let classification_section = if let (Some(ts), Some(pl)) = (task_size, pdca_level) {
        let scan_info = scan_result.map(|r| format!(r#"
# 자동 분류 결과 (--auto-classify)
auto_classification:
  enabled: true
  task_size: {}              # quick_fix | minor_change | feature | major_feature
  pdca_level: {}             # none | light | recommended | required
  scan_stats:
    files: {}
    lines: {}
  tier_breakdown:
    tier1: {}                # AI-Native (py, ts, js)
    tier2: {}                # Mainstream (go, rs, dart)
    tier3: {}                # Domain (java, swift, c)
    tier4: {}                # Legacy (php, rb, cs)
    experimental: {}
"#,
            ts.name(),
            pl.name(),
            r.file_count,
            r.total_lines,
            r.tier_breakdown.tier1,
            r.tier_breakdown.tier2,
            r.tier_breakdown.tier3,
            r.tier_breakdown.tier4,
            r.tier_breakdown.experimental,
        )).unwrap_or_else(|| format!(r#"
# 자동 분류 결과 (--auto-classify)
auto_classification:
  enabled: true
  task_size: {}              # quick_fix | minor_change | feature | major_feature
  pdca_level: {}             # none | light | recommended | required
"#,
            ts.name(),
            pl.name(),
        ));
        scan_info
    } else {
        r#"
# 자동 분류 (--auto-classify 미사용)
auto_classification:
  enabled: false
"#.to_string()
    };

    // Frontmatter (Claude, Gemini, Codex 호환)
    md.push_str(&format!(r#"---
# ═══════════════════════════════════════════════════════════════════════════════
# GIDO Spec Frontmatter - Multi-Platform Compatible
# Platforms: Claude Code, Gemini CLI, OpenAI Codex
# ═══════════════════════════════════════════════════════════════════════════════

# 기본 식별 정보
id: {name}
title: "{name}"
version: "1.0.0"

# 스펙 메타데이터
type: requirements              # requirements | design | tasks
status: draft                   # draft | review | approved | active | completed
priority: high                  # critical | high | medium | low

# 날짜 정보
created: {date}
updated: {date}

# 의존성
depends: []                     # 의존하는 다른 스펙 ID 목록
{classification_section}
# 플랫폼 설정
platforms:
  claude:                           # Claude Code (Anthropic)
    enabled: true
    model: sonnet                   # sonnet | opus | haiku | auto
    features:
      - spec-driven
      - tdd
      - code-review
  gemini:                           # Gemini CLI (Google)
    enabled: true
    model: auto                     # auto | pro | flash
    features:
      - code-generation
      - analysis
  codex:                            # Codex (OpenAI)
    enabled: true
    model: codex                    # codex | codex-mini | codex-max
    features:
      - completion
      - edit

# AI 어시스턴트 지시사항
instructions:
  language: ko                  # 출력 언어
  style: concise                # concise | detailed | verbose
  format: ears                  # EARS + RFC 2119 형식
  tdd: true                     # TDD 방식 구현

# 태그
tags:
  - gido
  - spec-driven
  - {name}

# 참조
refs: []                        # 관련 문서 경로

---

"#, name=name, date=date, classification_section=classification_section));

    // 헤더
    md.push_str(&format!("# {} 요구사항\n\n", name));
    md.push_str(&format!("> {}\n\n", description));

    // PDCA 가이드라인 (자동 분류 결과에 따라)
    if let Some(pl) = pdca_level {
        let guidance = match pl {
            PdcaLevel::None => "",
            PdcaLevel::Light => "> 💡 **PDCA 가이드**: Minor Change - PDCA 선택적. 바로 구현 가능.\n\n",
            PdcaLevel::Recommended => "> ⚠️ **PDCA 가이드**: Feature 수준 - design.md 작성 권장.\n\n",
            PdcaLevel::Required => "> 🔴 **PDCA 가이드**: Major Feature - design.md 작성 필수. `gido plan` 실행 권장.\n\n",
        };
        if !guidance.is_empty() {
            md.push_str(guidance);
        }
    }

    md.push_str("---\n\n");

    // 요구사항 목록
    md.push_str("## 기능 요구사항\n\n");

    for req in requirements {
        md.push_str(&format!("### {}: {}\n\n", req.id, req.title));
        md.push_str(&format!("{} ({})\n\n", req.description, req.priority));
        md.push_str("**검증 기준:**\n");
        md.push_str("- [ ] 성공 시나리오 테스트\n");
        md.push_str("- [ ] 실패 시나리오 테스트\n");
        md.push_str("- [ ] 엣지 케이스 테스트\n\n");
    }

    // 비기능 요구사항
    md.push_str("---\n\n");
    md.push_str("## 비기능 요구사항\n\n");
    md.push_str("- **성능**: 응답 시간 200ms 이내 (SHOULD)\n");
    md.push_str("- **보안**: 인증/인가 필수 (MUST)\n");
    md.push_str("- **가용성**: 99.9% uptime (SHOULD)\n\n");

    // 제약사항
    md.push_str("---\n\n");
    md.push_str("## 제약사항\n\n");
    md.push_str("- 기존 시스템과의 호환성 유지\n");
    md.push_str("- 프로젝트 코딩 가이드라인 준수\n");

    md
}

/// requirements.md 생성 (기본, 하위 호환성)
fn generate_requirements_md(name: &str, date: &str, description: &str, requirements: &[Requirement], _template: &str) -> String {
    let mut md = String::new();

    // Frontmatter (Claude, Gemini, Codex 호환)
    md.push_str(&format!(r#"---
# ═══════════════════════════════════════════════════════════════════════════════
# GIDO Spec Frontmatter - Multi-Platform Compatible
# Platforms: Claude Code, Gemini CLI, OpenAI Codex
# ═══════════════════════════════════════════════════════════════════════════════

# 기본 식별 정보
id: {name}
title: "{name}"
version: "1.0.0"

# 스펙 메타데이터
type: requirements              # requirements | design | tasks
status: draft                   # draft | review | approved | active | completed
priority: high                  # critical | high | medium | low

# 날짜 정보
created: {date}
updated: {date}

# 의존성
depends: []                     # 의존하는 다른 스펙 ID 목록

# 플랫폼 설정
platforms:
  claude:                           # Claude Code (Anthropic)
    enabled: true
    model: sonnet                   # sonnet | opus | haiku | auto
    features:
      - spec-driven
      - tdd
      - code-review
  gemini:                           # Gemini CLI (Google)
    enabled: true
    model: auto                     # auto | pro | flash
    features:
      - code-generation
      - analysis
  codex:                            # Codex (OpenAI)
    enabled: true
    model: codex                    # codex | codex-mini | codex-max
    features:
      - completion
      - edit

# AI 어시스턴트 지시사항
instructions:
  language: ko                  # 출력 언어
  style: concise                # concise | detailed | verbose
  format: ears                  # EARS + RFC 2119 형식
  tdd: true                     # TDD 방식 구현

# 태그
tags:
  - gido
  - spec-driven
  - {name}

# 참조
refs: []                        # 관련 문서 경로

---

"#, name=name, date=date));

    // 헤더
    md.push_str(&format!("# {} 요구사항\n\n", name));
    md.push_str(&format!("> {}\n\n", description));
    md.push_str("---\n\n");

    // 요구사항 목록
    md.push_str("## 기능 요구사항\n\n");

    for req in requirements {
        md.push_str(&format!("### {}: {}\n\n", req.id, req.title));
        md.push_str(&format!("{} ({})\n\n", req.description, req.priority));
        md.push_str("**검증 기준:**\n");
        md.push_str("- [ ] 성공 시나리오 테스트\n");
        md.push_str("- [ ] 실패 시나리오 테스트\n");
        md.push_str("- [ ] 엣지 케이스 테스트\n\n");
    }

    // 비기능 요구사항
    md.push_str("---\n\n");
    md.push_str("## 비기능 요구사항\n\n");
    md.push_str("- **성능**: 응답 시간 200ms 이내 (SHOULD)\n");
    md.push_str("- **보안**: 인증/인가 필수 (MUST)\n");
    md.push_str("- **가용성**: 99.9% uptime (SHOULD)\n\n");

    // 제약사항
    md.push_str("---\n\n");
    md.push_str("## 제약사항\n\n");
    md.push_str("- 기존 시스템과의 호환성 유지\n");
    md.push_str("- 프로젝트 코딩 가이드라인 준수\n");

    md
}

/// design.md 생성
fn generate_design_md(name: &str, date: &str) -> String {
    format!(r#"---
# ═══════════════════════════════════════════════════════════════════════════════
# GIDO Design Document - Multi-Platform Compatible
# Platforms: Claude Code, Gemini CLI, OpenAI Codex
# ═══════════════════════════════════════════════════════════════════════════════

id: {name}-design
title: "{name} 설계 문서"
version: "1.0.0"
type: design
status: draft

created: {date}
updated: {date}

# 연결된 스펙
spec_id: {name}
depends:
  - {name}

# 플랫폼 설정
platforms:
  claude:                           # Claude Code (Anthropic)
    enabled: true
    model: sonnet                   # sonnet | opus | haiku | auto
    features: [architecture, diagram, code-review]
  gemini:                           # Gemini CLI (Google)
    enabled: true
    model: auto                     # auto | pro | flash
    features: [analysis, optimization]
  codex:                            # Codex (OpenAI)
    enabled: true
    model: codex                    # codex | codex-mini | codex-max
    features: [implementation]

# AI 지시사항
instructions:
  language: ko
  diagram_tool: mermaid         # mermaid | plantuml | ascii
  architecture_style: clean     # clean | hexagonal | layered | microservices

tags:
  - design
  - architecture
  - {name}
---

# {name} 설계 문서

## 1. 아키텍처

> 시스템 구조 설명

## 2. 데이터 모델

> 데이터 구조 정의

## 3. API 설계

> API 엔드포인트 정의

## 4. 시퀀스 다이어그램

```mermaid
sequenceDiagram
    participant User
    participant System
    User->>System: 요청
    System->>User: 응답
```

## 5. 기술 결정

| 항목 | 선택 | 근거 |
|------|------|------|
| | | |
"#, name=name, date=date)
}

/// tasks.md 생성 (TDD 가이드라인 포함)
fn generate_tasks_md_with_tdd(name: &str, date: &str, scan_result: Option<&ScanResult>) -> String {
    // 주요 언어 티어와 TDD 가이드라인 결정
    let (primary_tier, tdd_guideline) = if let Some(result) = scan_result {
        let tier = result.primary_tier;
        (tier, tier.tdd_guideline())
    } else {
        (LanguageTier::Unknown, LanguageTier::Unknown.tdd_guideline())
    };

    // 프레임워크 문자열
    let frameworks = tdd_guideline.recommended_frameworks.join(", ");

    // TDD 설정 섹션
    let tdd_config = format!(r#"
# TDD 설정 (Tier별 차등 적용)
tdd:
  tier: {}                    # {}
  level: {}                   # full | standard | basic | minimal
  test_first: {}              # 테스트 우선 개발
  coverage_target: {}         # 권장 커버리지 (%)
  recommended_frameworks:
    - {}
  ai_assist_level: {}
"#,
        primary_tier.name(),
        primary_tier.description(),
        tdd_guideline.level.name(),
        tdd_guideline.test_first,
        tdd_guideline.coverage_target,
        if frameworks.is_empty() { "N/A".to_string() } else { frameworks.replace(", ", "\n    - ") },
        tdd_guideline.ai_assist_level,
    );

    // TDD 체크리스트
    let tdd_checklist = tdd_guideline.to_checklist();

    format!(r#"---
# ═══════════════════════════════════════════════════════════════════════════════
# GIDO Tasks Document - Multi-Platform Compatible
# Platforms: Claude Code, Gemini CLI, OpenAI Codex
# ═══════════════════════════════════════════════════════════════════════════════

id: {name}-tasks
title: "{name} 구현 태스크"
version: "1.0.0"
type: tasks
status: pending                 # pending | in_progress | blocked | completed

created: {date}
updated: {date}

# 연결된 스펙/설계
spec_id: {name}
design_id: {name}-design
depends:
  - {name}
  - {name}-design

# 플랫폼 설정
platforms:
  claude:                           # Claude Code (Anthropic)
    enabled: true
    model: sonnet                   # sonnet | opus | haiku | auto
    features: [tdd, implementation, refactoring]
  gemini:                           # Gemini CLI (Google)
    enabled: true
    model: auto                     # auto | pro | flash
    features: [code-generation, testing]
  codex:                            # Codex (OpenAI)
    enabled: true
    model: codex                    # codex | codex-mini | codex-max
    features: [completion, edit]

# AI 지시사항
instructions:
  language: ko
  methodology: tdd              # tdd | bdd | traditional
  test_framework: auto          # auto | jest | pytest | cargo-test
  commit_style: conventional    # conventional | gitmoji | simple
{tdd_config}
# 진행률 추적
progress:
  total_tasks: 9
  completed: 0
  percentage: 0

tags:
  - tasks
  - implementation
  - {name}
---

# {name} 구현 태스크

## TDD 가이드라인

> 💡 **{tier_desc}** - {notes}

{tdd_checklist}

---

## Phase 1: 기반 구조

- [ ] 1.1 프로젝트 구조 설정
- [ ] 1.2 데이터 모델 정의
- [ ] 1.3 기본 테스트 설정

## Phase 2: 핵심 기능

- [ ] 2.1 핵심 로직 구현
- [ ] 2.2 단위 테스트 작성
- [ ] 2.3 통합 테스트 작성

## Phase 3: 완성

- [ ] 3.1 에러 처리
- [ ] 3.2 문서화
- [ ] 3.3 최종 검증

---

## 진행 상황

| Phase | 상태 | 완료율 |
|-------|------|--------|
| 1 | 대기 | 0% |
| 2 | 대기 | 0% |
| 3 | 대기 | 0% |
"#, name=name, date=date, tdd_config=tdd_config,
    tier_desc=tdd_guideline.level.description(),
    notes=tdd_guideline.notes,
    tdd_checklist=tdd_checklist)
}

/// tasks.md 생성 (기본, 하위 호환성)
fn generate_tasks_md(name: &str, date: &str) -> String {
    format!(r#"---
# ═══════════════════════════════════════════════════════════════════════════════
# GIDO Tasks Document - Multi-Platform Compatible
# Platforms: Claude Code, Gemini CLI, OpenAI Codex
# ═══════════════════════════════════════════════════════════════════════════════

id: {name}-tasks
title: "{name} 구현 태스크"
version: "1.0.0"
type: tasks
status: pending                 # pending | in_progress | blocked | completed

created: {date}
updated: {date}

# 연결된 스펙/설계
spec_id: {name}
design_id: {name}-design
depends:
  - {name}
  - {name}-design

# 플랫폼 설정
platforms:
  claude:                           # Claude Code (Anthropic)
    enabled: true
    model: sonnet                   # sonnet | opus | haiku | auto
    features: [tdd, implementation, refactoring]
  gemini:                           # Gemini CLI (Google)
    enabled: true
    model: auto                     # auto | pro | flash
    features: [code-generation, testing]
  codex:                            # Codex (OpenAI)
    enabled: true
    model: codex                    # codex | codex-mini | codex-max
    features: [completion, edit]

# AI 지시사항
instructions:
  language: ko
  methodology: tdd              # tdd | bdd | traditional
  test_framework: auto          # auto | jest | pytest | cargo-test
  commit_style: conventional    # conventional | gitmoji | simple

# 진행률 추적
progress:
  total_tasks: 9
  completed: 0
  percentage: 0

tags:
  - tasks
  - implementation
  - {name}
---

# {name} 구현 태스크

## Phase 1: 기반 구조

- [ ] 1.1 프로젝트 구조 설정
- [ ] 1.2 데이터 모델 정의
- [ ] 1.3 기본 테스트 설정

## Phase 2: 핵심 기능

- [ ] 2.1 핵심 로직 구현
- [ ] 2.2 단위 테스트 작성
- [ ] 2.3 통합 테스트 작성

## Phase 3: 완성

- [ ] 3.1 에러 처리
- [ ] 3.2 문서화
- [ ] 3.3 최종 검증

---

## 진행 상황

| Phase | 상태 | 완료율 |
|-------|------|--------|
| 1 | 대기 | 0% |
| 2 | 대기 | 0% |
| 3 | 대기 | 0% |
"#, name=name, date=date)
}
