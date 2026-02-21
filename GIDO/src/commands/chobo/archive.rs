//! chobo archive - 완료 프로젝트 보관

use colored::Colorize;
use std::fs;

use super::{chobo_archive_dir, chobo_base_dir};

/// 완료 프로젝트 보관
pub fn handle_archive(name: &str, force: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", format!("       📦 {} 보관", name).cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = chobo_base_dir().join(name);
    let archive_dir = chobo_archive_dir();

    if !spec_dir.exists() {
        return Err(format!("프로젝트를 찾을 수 없습니다: {}", name));
    }

    // 완료 여부 확인
    if !force {
        let report_path = spec_dir.join("report.md");
        if !report_path.exists() {
            println!("\n  {} 아직 완료되지 않은 프로젝트입니다.", "⚠".yellow());
            println!("    report.md가 없습니다.");
            println!(
                "\n    강제 보관: {} {} {}",
                "gido chobo archive".cyan(),
                name,
                "--force".yellow()
            );
            return Ok(());
        }

        if let Ok(content) = fs::read_to_string(&report_path) {
            if !content.contains("status: done") {
                println!("\n  {} 아직 완료되지 않은 프로젝트입니다.", "⚠".yellow());
                println!("    report.md의 status가 done이 아닙니다.");
                println!(
                    "\n    강제 보관: {} {} {}",
                    "gido chobo archive".cyan(),
                    name,
                    "--force".yellow()
                );
                return Ok(());
            }
        }
    }

    // 아카이브 디렉토리 생성
    fs::create_dir_all(&archive_dir).map_err(|e| format!("아카이브 디렉토리 생성 실패: {}", e))?;

    // 이동
    let dest = archive_dir.join(name);
    if dest.exists() {
        return Err(format!(
            "이미 보관된 프로젝트가 있습니다: {}",
            dest.display()
        ));
    }

    fs::rename(&spec_dir, &dest).map_err(|e| format!("이동 실패: {}", e))?;

    println!("\n  {} 프로젝트를 보관했습니다.", "✅".green());
    println!(
        "    {} → {}",
        spec_dir.display().to_string().dimmed(),
        dest.display().to_string().cyan()
    );

    Ok(())
}
