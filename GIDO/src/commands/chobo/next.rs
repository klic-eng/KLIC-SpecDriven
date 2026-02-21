//! chobo next - 다음 PDCA 단계 안내

use colored::Colorize;
use std::fs;

use super::chobo_base_dir;

/// 다음 PDCA 단계 안내
pub fn handle_next(name: &str) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", format!("       🚀 {} 다음 단계", name).cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = chobo_base_dir().join(name);

    if !spec_dir.exists() {
        println!("\n  {} 프로젝트가 없습니다.", "❌".red());
        println!("    {} gido chobo new {} 으로 시작하세요", "→".cyan(), name);
        return Ok(());
    }

    let phases = [
        (
            "requirements.md",
            "Plan (기획)",
            "기획서를 작성하세요. 프로젝트의 목표와 요구사항을 정의합니다.",
        ),
        (
            "design.md",
            "Design (설계)",
            "설계서를 작성하세요. 화면 구성과 데이터 구조를 정의합니다.",
        ),
        (
            "tasks.md",
            "Tasks (작업)",
            "작업 목록을 작성하세요. 구현할 태스크를 나열합니다.",
        ),
        (
            "acceptance.md",
            "Check (검증)",
            "검증서를 작성하세요. 인수 조건과 테스트 결과를 기록합니다.",
        ),
        (
            "report.md",
            "Report (완료)",
            "완료 보고서를 작성하세요. 프로젝트 결과를 정리합니다.",
        ),
    ];

    let mut current_phase = None;
    let mut all_done = true;

    for (file, phase, guidance) in &phases {
        let file_path = spec_dir.join(file);

        if !file_path.exists() {
            current_phase = Some((file, phase, guidance, "create"));
            all_done = false;
            break;
        }

        if let Ok(content) = fs::read_to_string(&file_path) {
            if !content.contains("status: done") {
                current_phase = Some((file, phase, guidance, "complete"));
                all_done = false;
                break;
            }
        }
    }

    if all_done {
        println!("\n  {} 모든 단계 완료!", "🎉".green());
        println!("\n  {} 다음 선택지:", "💡".yellow());
        println!(
            "    {} {} {} - 프로젝트 보관",
            "1.".cyan(),
            "gido chobo archive".bold(),
            name
        );
        println!(
            "    {} {} {} - 정식 스펙으로 승격",
            "2.".cyan(),
            "gido chobo convert".bold(),
            name
        );
        return Ok(());
    }

    if let Some((file, phase, guidance, action)) = current_phase {
        let action_text = if action == "create" {
            "생성 필요"
        } else {
            "완성 필요"
        };

        println!(
            "\n  {} 현재 단계: {} ({})",
            "→".cyan(),
            phase.yellow().bold(),
            action_text
        );
        println!("\n  {} {}", "📝".cyan(), guidance);

        println!("\n  {} 작업할 파일:", "📂".cyan());
        println!("    {}", spec_dir.join(file).display().to_string().cyan());

        println!("\n  {} 완료 후:", "💡".yellow());
        println!(
            "    1. 파일 내 {} 를 {} 로 변경",
            "status: draft".dimmed(),
            "status: done".green()
        );
        println!(
            "    2. {} {} 로 다음 단계 확인",
            "gido chobo next".cyan(),
            name
        );
    }

    Ok(())
}
