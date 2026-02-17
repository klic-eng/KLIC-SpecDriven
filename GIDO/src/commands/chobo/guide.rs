//! chobo guide - PDCA 워크플로우 가이드

use colored::Colorize;
use std::path::Path;

/// PDCA 단계 상태
#[derive(Debug, Clone, PartialEq)]
enum PdcaPhase {
    Plan,
    Design,
    Tasks,
    Check,
    Report,
    Complete,
}

/// 프로젝트 상태 확인
fn check_project_status(project_dir: &Path) -> (PdcaPhase, Vec<String>) {
    let mut completed = Vec::new();
    let mut current = PdcaPhase::Plan;

    // requirements.md 확인
    let req_path = project_dir.join("requirements.md");
    if req_path.exists() {
        completed.push("requirements.md".to_string());
        current = PdcaPhase::Design;
    }

    // design.md 확인
    let design_path = project_dir.join("design.md");
    if design_path.exists() {
        completed.push("design.md".to_string());
        current = PdcaPhase::Tasks;
    }

    // tasks.md 확인
    let tasks_path = project_dir.join("tasks.md");
    if tasks_path.exists() {
        completed.push("tasks.md".to_string());
        current = PdcaPhase::Check;
    }

    // acceptance.md 확인
    let accept_path = project_dir.join("acceptance.md");
    if accept_path.exists() {
        completed.push("acceptance.md".to_string());
        current = PdcaPhase::Report;
    }

    // report.md 확인
    let report_path = project_dir.join("report.md");
    if report_path.exists() {
        completed.push("report.md".to_string());
        current = PdcaPhase::Complete;
    }

    (current, completed)
}

/// PDCA 진행률 바 그리기
fn draw_progress_bar(completed: usize, total: usize) {
    let filled = (completed as f64 / total as f64 * 20.0).round() as usize;
    let bar: String = (0..20)
        .map(|i| if i < filled { "█" } else { "░" })
        .collect();
    let percent = (completed as f64 / total as f64 * 100.0).round() as usize;

    println!(
        "    {} [{}] {}%",
        "진행률:".cyan(),
        bar.green(),
        percent.to_string().green()
    );
}

/// 대화형 가이드 실행
fn run_interactive_guide(project_name: Option<String>) -> Result<(), String> {
    if let Some(name) = project_name {
        let chobo_dir = crate::commands::chobo::chobo_base_dir().join(&name);

        if !chobo_dir.exists() {
            return Err(format!("프로젝트를 찾을 수 없습니다: {}", name));
        }

        let (phase, completed) = check_project_status(&chobo_dir);

        println!("\n  {} 프로젝트: {}", "📜".cyan(), name.bold());
        draw_progress_bar(completed.len(), 5);

        println!("\n  {} 완료된 단계:", "✅".green());
        for file in &completed {
            println!("    ✓ {}", file.cyan());
        }

        println!("\n  {} 다음 단계:", "➡️".yellow());
        match phase {
            PdcaPhase::Plan => {
                println!(
                    "    ① {} 작성 - 프로젝트 목표, 요구사항 정의",
                    "requirements.md".green().bold()
                );
                println!(
                    "       명령어: {}",
                    format!("gido chobo next {}", name).cyan()
                );
            }
            PdcaPhase::Design => {
                println!(
                    "    ② {} 작성 - 화면 구성, 데이터 구조 설계",
                    "design.md".green().bold()
                );
                println!(
                    "       명령어: {}",
                    format!("gido chobo next {}", name).cyan()
                );
            }
            PdcaPhase::Tasks => {
                println!(
                    "    ③ {} 작성 - 작업 목록, 마일스톤 정의",
                    "tasks.md".green().bold()
                );
                println!(
                    "       명령어: {}",
                    format!("gido chobo next {}", name).cyan()
                );
            }
            PdcaPhase::Check => {
                println!(
                    "    ④ {} 작성 - 인수 조건, 테스트 시나리오",
                    "acceptance.md".green().bold()
                );
                println!(
                    "       명령어: {}",
                    format!("gido chobo next {}", name).cyan()
                );
            }
            PdcaPhase::Report => {
                println!(
                    "    ⑤ {} 작성 - 완료 보고, 성과 정리",
                    "report.md".green().bold()
                );
                println!(
                    "       명령어: {}",
                    format!("gido chobo next {}", name).cyan()
                );
            }
            PdcaPhase::Complete => {
                println!("    {} 모든 단계 완료!", "🎉".green().bold());
                println!(
                    "       - 프로젝트 보관: {}",
                    format!("gido chobo archive {}", name).cyan()
                );
                println!(
                    "       - 정식 스펙 승격: {}",
                    format!("gido chobo convert {}", name).green()
                );
            }
        }
    } else {
        // 새 프로젝트 안내
        println!("\n  {} 새 프로젝트 시작:", "🚀".green().bold());
        println!("    1. 프로젝트 생성:");
        println!("       {}", "gido chobo new <project-name>".cyan());
        println!("\n    2. 각 단계별 문서 작성:");
        println!("       - requirements.md: 목표, 요구사항, 범위");
        println!("       - design.md: 화면, 프로세스, 기술 스택");
        println!("       - tasks.md: 작업 목록, 우선순위");
        println!("       - acceptance.md: 인수 조건, 테스트 계획");
        println!("       - report.md: 최종 보고");
    }

    Ok(())
}

/// PDCA 워크플로우 가이드
pub fn handle_guide() -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📚 Chobo PDCA 워크플로우 가이드".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );

    // 대화형 가이드 실행
    run_interactive_guide(None)?;

    println!(
        r#"
    ┌─────────────────────────────────────────────────────────────┐
    │                      PDCA 사이클                            │
    ├─────────────────────────────────────────────────────────────┤
    │                                                             │
    │   ① Plan        ② Design       ③ Tasks        ④ Check     │
    │   ┌─────────┐   ┌─────────┐   ┌─────────┐   ┌─────────┐   │
    │   │require- │ → │ design  │ → │ tasks   │ → │accept-  │   │
    │   │ments.md │   │   .md   │   │   .md   │   │ance.md  │   │
    │   └─────────┘   └─────────┘   └─────────┘   └─────────┘   │
    │                                                   │         │
    │                                                   ▼         │
    │                                            ⑤ Report         │
    │                                            ┌─────────┐     │
    │                                            │ report  │     │
    │                                            │   .md   │     │
    │                                            └─────────┘     │
    │                                                             │
    │                                     ┌─────────────┴──────┐ │
    │                                     ▼                    ▼ │
    │                               {} archive        {} convert │
    │                                (보관)             (승격)   │
    │                                                             │
    └─────────────────────────────────────────────────────────────┘
"#,
        "gido chobo".cyan(),
        "gido chobo".cyan()
    );

    println!("  {} 명령어 요약:", "⌨".cyan().bold());
    println!(
        r#"
    {} gido chobo new <name>       새 프로젝트 시작
    {} gido chobo list             프로젝트 목록
    {} gido chobo status <name>    상태 확인
    {} gido chobo next <name>      다음 단계 안내 ⭐
    {} gido chobo validate <name>  스펙 검증
    {} gido chobo export <name>    내보내기 (HTML/JSON/MD)
    {} gido chobo archive <name>   완료 후 보관
    {} gido chobo convert <name>   정식 스펙으로 승격
"#,
        "→".green(),
        "→".green(),
        "→".green(),
        "→".green(),
        "→".green(),
        "→".green(),
        "→".green(),
        "→".green()
    );

    Ok(())
}
