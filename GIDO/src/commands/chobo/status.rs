//! chobo status - 특정 프로젝트 상태 확인

use colored::Colorize;
use std::fs;

use super::chobo_base_dir;

/// chobo 스펙 상태 확인
pub fn handle_status(name: &str) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", format!("       📊 {} 상태", name).cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = chobo_base_dir().join(name);

    if !spec_dir.exists() {
        return Err(format!("프로젝트를 찾을 수 없습니다: {}", name));
    }

    let files = [
        ("requirements.md", "Plan (기획)", "📋"),
        ("design.md", "Design (설계)", "🎨"),
        ("tasks.md", "Tasks (작업)", "📝"),
        ("acceptance.md", "Check (검증)", "✅"),
        ("report.md", "Report (완료)", "📊"),
    ];

    println!(
        "\n  {:<25} {:<10} {}",
        "단계".bold(),
        "상태".bold(),
        "파일".bold()
    );
    println!("  {}", "─".repeat(55));

    let mut done_count = 0;
    let mut current_phase = None;

    for (file, phase, icon) in &files {
        let file_path = spec_dir.join(file);
        let (_status, status_str) = if file_path.exists() {
            if let Ok(content) = fs::read_to_string(&file_path) {
                if content.contains("status: done") {
                    done_count += 1;
                    ("done", "✅ 완료".green().to_string())
                } else {
                    if current_phase.is_none() {
                        current_phase = Some(*phase);
                    }
                    ("draft", "📝 작성 중".yellow().to_string())
                }
            } else {
                ("unknown", "❓ 알 수 없음".to_string())
            }
        } else {
            ("missing", "⬜ 없음".dimmed().to_string())
        };

        println!(
            "  {} {:<20} {:<15} {}",
            icon,
            phase,
            status_str,
            file.dimmed()
        );
    }

    let progress = (done_count * 100 / 5) as u8;
    println!("\n  {} 진행률: {}%", "📈".cyan(), progress);

    if let Some(phase) = current_phase {
        println!("  {} 현재 단계: {}", "→".cyan(), phase.yellow());
    } else if done_count == 5 {
        println!(
            "  {} 모든 단계 완료! {} 또는 {} 가능",
            "🎉".green(),
            "gido chobo archive".cyan(),
            "gido chobo convert".cyan()
        );
    }

    Ok(())
}
