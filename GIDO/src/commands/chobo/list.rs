//! chobo list - chobo 프로젝트 목록

use colored::Colorize;
use std::fs;
use std::path::Path;

use super::chobo_base_dir;

/// chobo 프로젝트 목록
pub fn handle_list(verbose: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📋 Chobo 프로젝트 목록".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let base_dir = chobo_base_dir();

    if !base_dir.exists() {
        println!("\n  {} 아직 프로젝트가 없습니다.", "ℹ".blue());
        println!("    {} gido chobo new <name> 으로 시작하세요", "→".cyan());
        return Ok(());
    }

    let entries = fs::read_dir(&base_dir).map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    let mut projects: Vec<(String, String, u8)> = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Unknown")
                .to_string();

            // _archive 폴더 제외
            if name.starts_with('_') {
                continue;
            }

            let (status, progress) = get_project_status(&path);
            projects.push((name, status, progress));
        }
    }

    if projects.is_empty() {
        println!("\n  {} 아직 프로젝트가 없습니다.", "ℹ".blue());
        println!("    {} gido chobo new <name> 으로 시작하세요", "→".cyan());
        return Ok(());
    }

    // 상태별 정렬 (진행 중 > 미시작 > 완료)
    projects.sort_by(|a, b| b.2.cmp(&a.2));

    println!(
        "\n  {:<20} {:<15} {}",
        "프로젝트".bold(),
        "상태".bold(),
        "진행률".bold()
    );
    println!("  {}", "─".repeat(50));

    for (name, status, progress) in &projects {
        let status_icon = match status.as_str() {
            "완료" => "✅",
            "진행 중" => "🔄",
            _ => "📝",
        };
        let bar = progress_bar(*progress);
        println!(
            "  {:<20} {} {:<10} {}",
            name.cyan(),
            status_icon,
            status,
            bar
        );

        if verbose {
            let path = base_dir.join(name);
            print_file_status(&path);
        }
    }

    println!("\n  {} 총 {} 프로젝트", "📊".cyan(), projects.len());

    Ok(())
}

fn get_project_status(path: &Path) -> (String, u8) {
    let files = [
        "requirements.md",
        "design.md",
        "tasks.md",
        "acceptance.md",
        "report.md",
    ];
    let mut done_count = 0;

    for file in &files {
        let file_path = path.join(file);
        if file_path.exists() {
            if let Ok(content) = fs::read_to_string(&file_path) {
                if content.contains("status: done") {
                    done_count += 1;
                }
            }
        }
    }

    let progress = (done_count * 100 / 5) as u8;
    let status = match done_count {
        5 => "완료".to_string(),
        0 => "시작 전".to_string(),
        _ => "진행 중".to_string(),
    };

    (status, progress)
}

fn progress_bar(percent: u8) -> String {
    let filled = (percent / 10) as usize;
    let empty = 10 - filled;
    format!(
        "[{}{}] {}%",
        "█".repeat(filled).green(),
        "░".repeat(empty),
        percent
    )
}

fn print_file_status(path: &Path) {
    let files = [
        ("requirements.md", "Plan"),
        ("design.md", "Design"),
        ("tasks.md", "Tasks"),
        ("acceptance.md", "Check"),
        ("report.md", "Report"),
    ];

    for (file, phase) in &files {
        let file_path = path.join(file);
        let status = if file_path.exists() {
            if let Ok(content) = fs::read_to_string(&file_path) {
                if content.contains("status: done") {
                    "✅ done".green().to_string()
                } else {
                    "📝 draft".yellow().to_string()
                }
            } else {
                "❓ unknown".to_string()
            }
        } else {
            "⬜ missing".dimmed().to_string()
        };
        println!("    {} {}: {}", "·".dimmed(), phase, status);
    }
}
