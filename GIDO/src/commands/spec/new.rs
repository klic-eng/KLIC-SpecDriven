//! 새 스펙 생성

use colored::Colorize;
use std::fs;
use chrono::Local;
use dialoguer::{Input, Select, theme::ColorfulTheme};

use crate::utils::PdcaLevel;
use super::helpers::{Requirement, list_available_templates, copy_template_dir};
use super::scan::scan_project_for_classification;
use super::templates::{generate_requirements_md_with_classification, generate_design_md, generate_tasks_md_with_tdd, generate_acceptance_md, generate_constitution_md, generate_steering_md};

/// 새 스펙 생성
pub fn handle_new(name: &str, template: Option<String>, questions: bool, auto_classify: bool, scan_path: &str) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📜 새 스펙(기도) 생성".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    // 스펙 디렉토리 경로
    let base_dir = crate::gido_paths::specs_dir();
    let spec_dir = base_dir.join(name);

    if spec_dir.exists() {
        return Err(format!("스펙이 이미 존재합니다: {}", spec_dir.display()));
    }

    // 템플릿 사용 시 복사
    if let Some(ref tpl_name) = template {
        let template_dir = crate::gido_paths::templates_dir().join(tpl_name);
        if template_dir.exists() {
            println!("\n  {} 템플릿 '{}' 사용", "📋".cyan(), tpl_name);
            copy_template_dir(&template_dir, &spec_dir)?;
            println!("  {} 템플릿 복사 완료: {}", "✓".green(), spec_dir.display());
            println!("\n  {}", "💡 LLM 스펙 생성 시 참고:".yellow());
            println!("    템플릿 위치: {}", template_dir.display());
            println!("    {} 형식으로 요구사항을 작성하세요", "EARS + RFC 2119".cyan());
            return Ok(());
        } else {
            let available = list_available_templates();
            if available.is_empty() {
                println!("  {} 템플릿 '{}' 없음. 기본 템플릿으로 생성합니다.", "⚠".yellow(), tpl_name);
            } else {
                println!("  {} 템플릿 '{}' 없음. 사용 가능한 템플릿:", "⚠".yellow(), tpl_name);
                for t in &available {
                    println!("    - {}", t.cyan());
                }
                println!("  기본 템플릿으로 생성합니다.");
            }
        }
    }

    // 디렉토리 생성
    fs::create_dir_all(&spec_dir)
        .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    let date = Local::now().format("%Y-%m-%d").to_string();

    // 자동 분류
    let (task_size, pdca_level, scan_result) = if auto_classify {
        println!("\n  {} 프로젝트 스캔 중...", "🔍".cyan());
        let result = scan_project_for_classification(scan_path);
        println!("    {} 스캔 완료: {} 파일, {} 라인", "✓".green(), result.file_count, result.total_lines);
        println!("    {} 작업 크기: {} ({})", "📊".cyan(), result.task_size.name(), result.task_size.description());
        println!("    {} PDCA 레벨: {} ({})", "📋".cyan(), result.pdca_level.name(), result.pdca_level.guidance(result.total_lines));
        println!("    {} 주요 언어: {} ({})", "🔤".cyan(), result.primary_tier.name(), result.primary_tier.description());
        let tdd = result.primary_tier.tdd_guideline();
        println!("    {} TDD 레벨: {} (커버리지 {}%)", "🧪".cyan(), tdd.level.name(), tdd.coverage_target);
        (Some(result.task_size), Some(result.pdca_level), Some(result))
    } else {
        (None, None, None)
    };

    // 대화형 질문 모드 (deprecated, --chobo 권장)
    let (description, requirements) = if questions {
        collect_interactive_questions(name)?
    } else {
        let desc = prompt_description(name)?;
        let reqs = prompt_basic_requirements(name)?;
        (desc, reqs)
    };

    let template_type = template.unwrap_or_else(|| "default".to_string());

    // 파일 생성
    let requirements_content = generate_requirements_md_with_classification(
        name, &date, &description, &requirements, &template_type,
        task_size.as_ref(), pdca_level.as_ref(), scan_result.as_ref()
    );
    fs::write(spec_dir.join("requirements.md"), requirements_content)
        .map_err(|e| format!("requirements.md 쓰기 실패: {}", e))?;

    fs::write(spec_dir.join("design.md"), generate_design_md(name, &date))
        .map_err(|e| format!("design.md 쓰기 실패: {}", e))?;

    fs::write(spec_dir.join("tasks.md"), generate_tasks_md_with_tdd(name, &date, scan_result.as_ref()))
        .map_err(|e| format!("tasks.md 쓰기 실패: {}", e))?;

    fs::write(spec_dir.join("acceptance.md"), generate_acceptance_md(name, &date, &requirements))
        .map_err(|e| format!("acceptance.md 쓰기 실패: {}", e))?;

    // K-SPEC-004: 헌법 준수 요구사항 포함
    fs::write(spec_dir.join("constitution.md"), generate_constitution_md(name, &date))
        .map_err(|e| format!("constitution.md 쓰기 실패: {}", e))?;

    // Steering 문서: Product/Tech/Structure 3축 방향 정의
    fs::write(spec_dir.join("steering.md"), generate_steering_md(name, &date))
        .map_err(|e| format!("steering.md 쓰기 실패: {}", e))?;

    // 완료 메시지
    println!("\n{}", "═══════════════════════════════════════════════".green());
    println!("{}", "    ✅ 스펙 생성 완료".green().bold());
    println!("{}", "═══════════════════════════════════════════════".green());
    println!("\n  생성된 파일:");
    println!("    {} {}/steering.md", "🧭".cyan(), spec_dir.display());
    println!("    {} {}/requirements.md", "📄".cyan(), spec_dir.display());
    println!("    {} {}/design.md", "📐".cyan(), spec_dir.display());
    println!("    {} {}/tasks.md", "✅".cyan(), spec_dir.display());
    println!("    {} {}/acceptance.md", "🧪".cyan(), spec_dir.display());
    println!("    {} {}/constitution.md", "📜".cyan(), spec_dir.display());

    if let (Some(_ts), Some(pl)) = (&task_size, &pdca_level) {
        println!("\n  {}", "자동 분류 결과:".yellow());
        match pl {
            PdcaLevel::None => println!("    {} Quick Fix - 바로 구현 가능", "⚡".green()),
            PdcaLevel::Light => println!("    {} Minor Change - PDCA 선택적", "📝".cyan()),
            PdcaLevel::Recommended => println!("    {} Feature - design.md 작성 권장", "📐".yellow()),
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

fn prompt_description(name: &str) -> Result<String, String> {
    println!("\n  {} {}", "기능:".yellow(), name.cyan());
    Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  기능 설명 (한 줄)")
        .interact_text()
        .map_err(|e| e.to_string())
}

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

        if title.is_empty() { break; }

        let priorities = vec!["MUST (필수)", "SHOULD (권장)", "MAY (선택)"];
        let priority_idx = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("    우선순위")
            .items(&priorities)
            .default(0)
            .interact()
            .map_err(|e| e.to_string())?;

        let priority = match priority_idx { 0 => "MUST", 1 => "SHOULD", _ => "MAY" };

        let description: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("    설명 (WHEN ... THE SYSTEM SHALL ...)")
            .interact_text()
            .map_err(|e| e.to_string())?;

        requirements.push(Requirement { id: req_id, title, priority: priority.to_string(), description });
        idx += 1;
    }

    if requirements.is_empty() {
        requirements.push(Requirement {
            id: format!("{}-001", prefix),
            title: "기본 기능".to_string(),
            priority: "MUST".to_string(),
            description: format!("WHEN 사용자가 {}을(를) 요청하면 THE SYSTEM SHALL 해당 기능을 수행해야 한다", name),
        });
    }

    Ok(requirements)
}

fn collect_interactive_questions(name: &str) -> Result<(String, Vec<Requirement>), String> {
    use std::io::IsTerminal;

    if !std::io::stdin().is_terminal() {
        return Err("대화형 질문은 터미널에서만 사용 가능합니다. --chobo 옵션을 권장합니다.".to_string());
    }

    println!("\n{}", "  📋 대화형 질문으로 요구사항 도출".yellow().bold());
    println!("  {}\n", "(간단히 답하세요. 빈 칸은 건너뜁니다)".dimmed());

    let questions = [
        ("1. 이 기능의 한 줄 설명은?", true),
        ("2. 주요 사용자는 누구인가요?", true),
        ("3. 이 기능이 해결하는 문제는?", true),
        ("4. 성공 기준은 무엇인가요?", true),
        ("5. 핵심 유스케이스 하나를 설명해주세요", true),
        ("6. 필수 입력값은 무엇인가요?", false),
        ("7. 출력/결과물은 무엇인가요?", false),
        ("8. 데이터는 어디에 저장되나요?", false),
        ("9. 외부 연동이 필요한가요?", false),
        ("10. 에러 상황은 어떻게 처리하나요?", false),
        ("11. 응답 시간 요구사항은?", false),
        ("12. 동시 사용자 수는?", false),
        ("13. 보안 요구사항은?", false),
        ("14. 접근 권한은 누가 가지나요?", false),
        ("15. 로깅/모니터링 요구사항은?", false),
        ("16. 기술 스택 제약은?", false),
        ("17. 기존 시스템과의 호환성은?", false),
        ("18. 예산/일정 제약은?", false),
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

    let description = answers.get(0).map(|(_, a)| a.clone()).unwrap_or_else(|| format!("{} 기능", name));
    let mut requirements = Vec::new();
    let prefix = name.to_uppercase().chars().take(4).collect::<String>();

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
