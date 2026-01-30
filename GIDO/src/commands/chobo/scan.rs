//! chobo scan - chobo 폴더 스캔

use colored::Colorize;
use std::fs;
use std::path::PathBuf;

use super::CHOBO_BASE_DIR;

/// chobo 폴더 스캔
pub fn handle_scan() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🔍 Chobo 폴더 스캔".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let base_dir = PathBuf::from(CHOBO_BASE_DIR);

    if !base_dir.exists() {
        println!("\n  {} chobo 폴더가 없습니다: {}", "ℹ".blue(), CHOBO_BASE_DIR);
        println!("    {} gido chobo new <name> 으로 시작하세요", "→".cyan());
        return Ok(());
    }

    let mut total_projects = 0;
    let mut total_files = 0;
    let mut archived = 0;

    // 활성 프로젝트
    println!("\n  {} 활성 프로젝트:", "📂".cyan());
    for entry in fs::read_dir(&base_dir).map_err(|e| format!("읽기 실패: {}", e))?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Unknown");

            if name == "_archive" {
                // 아카이브 카운트
                if let Ok(entries) = fs::read_dir(&path) {
                    archived = entries.count();
                }
                continue;
            }

            total_projects += 1;
            let file_count = count_md_files(&path);
            total_files += file_count;

            println!("    {} {} ({} 파일)", "·".dimmed(), name.cyan(), file_count);
        }
    }

    // 아카이브
    let archive_dir = PathBuf::from(super::CHOBO_ARCHIVE_DIR);
    if archive_dir.exists() {
        println!("\n  {} 보관된 프로젝트: {}", "📦".dimmed(), archived);
    }

    println!("\n  {}", "─".repeat(40));
    println!("  {} 총 {} 프로젝트, {} 파일", "📊".cyan(), total_projects, total_files);

    Ok(())
}

fn count_md_files(path: &PathBuf) -> usize {
    fs::read_dir(path)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter(|e| {
                    e.path()
                        .extension()
                        .map(|ext| ext == "md")
                        .unwrap_or(false)
                })
                .count()
        })
        .unwrap_or(0)
}
