//! GIDO 워크플로우 시작 명령어
//!
//! 프로젝트 상태를 분석하고 적절한 다음 단계로 안내합니다.

use colored::Colorize;
use dialoguer::{theme::ColorfulTheme, Select};
use std::fs;

/// GIDO 시작 핸들러
pub fn handle_start() -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🚀 GIDO 워크플로우 시작".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // 프로젝트 상태 분석
    let project_state = analyze_project_state();

    match project_state {
        ProjectState::NotInitialized => handle_not_initialized(),
        ProjectState::NoSpecs => handle_no_specs(),
        ProjectState::HasDraftSpecs(specs) => handle_draft_specs(specs),
        ProjectState::HasActiveSpecs(specs) => handle_active_specs(specs),
        ProjectState::AllCompleted => handle_all_completed(),
    }
}

/// 프로젝트 상태
enum ProjectState {
    /// GIDO 초기화 안됨
    NotInitialized,
    /// 초기화됨, 스펙 없음
    NoSpecs,
    /// Draft 상태 스펙 있음
    HasDraftSpecs(Vec<String>),
    /// Active 상태 스펙 있음
    HasActiveSpecs(Vec<String>),
    /// 모든 스펙 완료
    AllCompleted,
}

/// 프로젝트 상태 분석
fn analyze_project_state() -> ProjectState {
    // GIDO 설정 확인
    let gido_dir = crate::gido_paths::gido_dir();

    if !gido_dir.exists() {
        return ProjectState::NotInitialized;
    }

    // 스펙 디렉토리 확인
    let specs_dir = crate::gido_paths::specs_dir();
    if !specs_dir.exists() {
        return ProjectState::NoSpecs;
    }

    let specs: Vec<_> = fs::read_dir(&specs_dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter(|e| e.path().is_dir())
                .collect()
        })
        .unwrap_or_default();

    if specs.is_empty() {
        return ProjectState::NoSpecs;
    }

    // 스펙 상태 분류
    let mut draft_specs = Vec::new();
    let mut active_specs = Vec::new();
    let mut completed_count = 0;

    for entry in specs {
        let name = entry
            .path()
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        let req_path = entry.path().join("requirements.md");
        if req_path.exists() {
            if let Ok(content) = fs::read_to_string(&req_path) {
                let status = content
                    .lines()
                    .find(|l| l.starts_with("status:"))
                    .and_then(|l| l.split(':').nth(1))
                    .map(|s| s.trim())
                    .unwrap_or("draft");

                match status {
                    "draft" => draft_specs.push(name),
                    "active" | "in_progress" => active_specs.push(name),
                    "completed" | "done" => completed_count += 1,
                    _ => draft_specs.push(name),
                }
            }
        }
    }

    if !active_specs.is_empty() {
        ProjectState::HasActiveSpecs(active_specs)
    } else if !draft_specs.is_empty() {
        ProjectState::HasDraftSpecs(draft_specs)
    } else if completed_count > 0 {
        ProjectState::AllCompleted
    } else {
        ProjectState::NoSpecs
    }
}

/// 초기화 안됨 처리
fn handle_not_initialized() -> Result<(), String> {
    println!("\n  {} GIDO 프로젝트가 아닙니다.", "⚠".yellow());
    println!("\n  {}", "초기화 방법:".yellow().bold());
    println!("    {} - 현재 디렉토리에 초기화", "gido init".cyan());
    println!("    {} - 새 프로젝트 생성", "gido init my-project".cyan());

    println!("\n  {}", "워크플로우 선택:".yellow().bold());
    println!("    {} - 스펙 중심 TDD (기본)", "-w spec".dimmed());
    println!("    {} - 빠른 반복 (GSD)", "-w quick".dimmed());
    println!(
        "    {} - 서브에이전트 (Superpowers)",
        "-w subagent".dimmed()
    );
    println!("    {} - 완전 자동화 (MoAI)", "-w auto".dimmed());

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    Err("먼저 gido init을 실행하세요.".to_string())
}

/// 스펙 없음 처리
fn handle_no_specs() -> Result<(), String> {
    println!("\n  {} 프로젝트가 초기화되었습니다.", "✅".green());
    println!("  {} 아직 스펙이 없습니다.", "📝".yellow());

    println!("\n  {}", "다음 단계:".yellow().bold());

    let options = vec![
        "새 스펙 생성 (gido spec new)",
        "비개발자용 PDCA 스펙 (gido spec new --chobo)",
        "기존 코드에서 스펙 추출 (gido reverse)",
        "도움말 보기 (gido help)",
    ];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("  무엇을 하시겠습니까?")
        .items(&options)
        .default(0)
        .interact()
        .map_err(|e| e.to_string())?;

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    match selection {
        0 => {
            println!("\n  실행: {}", "gido spec new <feature-name>".cyan());
            println!("  예: gido spec new user-auth");
        }
        1 => {
            println!(
                "\n  실행: {}",
                "gido spec new <feature-name> --chobo".cyan()
            );
            println!("  비개발자용 PDCA 5파일 템플릿으로 스펙을 생성합니다.");
        }
        2 => {
            println!("\n  실행: {}", "gido reverse".cyan());
            println!("  기존 코드를 분석하여 스펙 초안을 생성합니다.");
        }
        3 => {
            println!("\n  실행: {}", "gido help".cyan());
        }
        _ => {}
    }

    Ok(())
}

/// Draft 스펙 처리
fn handle_draft_specs(specs: Vec<String>) -> Result<(), String> {
    println!(
        "\n  {} {} 개의 Draft 스펙이 있습니다.",
        "📝".yellow(),
        specs.len()
    );

    println!("\n  {}", "Draft 스펙 목록:".yellow().bold());
    for (i, spec) in specs.iter().enumerate().take(5) {
        println!("    {}. {}", i + 1, spec.cyan());
    }
    if specs.len() > 5 {
        println!("    ... 외 {} 개", specs.len() - 5);
    }

    println!("\n  {}", "권장 다음 단계:".yellow().bold());

    let options = vec![
        "스펙 검증 (gido spec validate)",
        "특정 스펙 상세 보기 (gido spec status)",
        "새 스펙 추가 (gido spec new)",
        "스펙 목록 보기 (gido spec list)",
    ];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("  무엇을 하시겠습니까?")
        .items(&options)
        .default(0)
        .interact()
        .map_err(|e| e.to_string())?;

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    match selection {
        0 => {
            println!("\n  실행: {}", "gido spec validate".cyan());
            println!("  모든 스펙의 EARS + RFC 2119 형식을 검증합니다.");
        }
        1 => {
            println!(
                "\n  실행: {}",
                format!(
                    "gido spec status {}",
                    specs.first().unwrap_or(&"<name>".to_string())
                )
                .cyan()
            );
        }
        2 => {
            println!("\n  실행: {}", "gido spec new <feature-name>".cyan());
        }
        3 => {
            println!("\n  실행: {}", "gido spec list -v".cyan());
        }
        _ => {}
    }

    Ok(())
}

/// Active 스펙 처리
fn handle_active_specs(specs: Vec<String>) -> Result<(), String> {
    println!(
        "\n  {} {} 개의 Active 스펙이 있습니다.",
        "🔄".green(),
        specs.len()
    );

    println!("\n  {}", "진행 중인 스펙:".yellow().bold());
    for (i, spec) in specs.iter().enumerate().take(5) {
        println!("    {}. {}", i + 1, spec.cyan());
    }

    println!("\n  {}", "권장 다음 단계:".yellow().bold());

    let options = vec![
        "구현 계획 수립 (gido plan)",
        "TDD 구현 시작 (gido amen)",
        "스펙 상태 확인 (gido status)",
        "코드 리뷰 (gido review)",
    ];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("  무엇을 하시겠습니까?")
        .items(&options)
        .default(0)
        .interact()
        .map_err(|e| e.to_string())?;

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    match selection {
        0 => {
            println!(
                "\n  실행: {}",
                format!(
                    "gido plan {}",
                    specs.first().unwrap_or(&"<name>".to_string())
                )
                .cyan()
            );
            println!("  스펙을 기반으로 TDD 구현 계획을 수립합니다.");
        }
        1 => {
            println!(
                "\n  실행: {}",
                format!(
                    "gido amen {}",
                    specs.first().unwrap_or(&"<name>".to_string())
                )
                .cyan()
            );
            println!("  스펙 → 코드 TDD 구현을 시작합니다.");
        }
        2 => {
            println!("\n  실행: {}", "gido status".cyan());
        }
        3 => {
            println!("\n  실행: {}", "gido review".cyan());
        }
        _ => {}
    }

    Ok(())
}

/// 모든 스펙 완료 처리
fn handle_all_completed() -> Result<(), String> {
    println!("\n  {} 모든 스펙이 완료되었습니다!", "🎉".green());

    println!("\n  {}", "다음 단계:".yellow().bold());

    let options = vec![
        "새 기능 스펙 추가 (gido spec new)",
        "프로젝트 상태 확인 (gido status)",
        "컴플라이언스 검사 (gido compliance project)",
        "완료된 스펙 목록 (gido spec list)",
    ];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("  무엇을 하시겠습니까?")
        .items(&options)
        .default(0)
        .interact()
        .map_err(|e| e.to_string())?;

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    match selection {
        0 => {
            println!("\n  실행: {}", "gido spec new <feature-name>".cyan());
        }
        1 => {
            println!("\n  실행: {}", "gido status".cyan());
        }
        2 => {
            println!("\n  실행: {}", "gido compliance project".cyan());
            println!("  프로젝트 전체의 AI 기본법 준수 상태를 검사합니다.");
        }
        3 => {
            println!("\n  실행: {}", "gido spec list -v".cyan());
        }
        _ => {}
    }

    Ok(())
}
