//! 상태 확인 및 파일 목록

use colored::Colorize;
use std::fs;

use super::gap::run_gap_analysis;
use super::helpers::{amen_spec_dir_path, colorize_rate};

/// 상태 확인 핸들러
pub fn handle_status(spec_name: &str) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!(
        "{}",
        format!("       📊 Amen 상태: {}", spec_name).cyan().bold()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = amen_spec_dir_path(spec_name)?;
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", spec_name));
    }

    // 스펙 파일 상태
    let req_path = spec_dir.join("requirements.md");
    let design_path = spec_dir.join("design.md");
    let tasks_path = spec_dir.join("tasks.md");

    println!("\n  {}", "스펙 파일:".yellow());
    println!(
        "    {} requirements.md",
        if req_path.exists() { "✅" } else { "❌" }
    );
    println!(
        "    {} design.md",
        if design_path.exists() {
            "✅"
        } else {
            "⚠️ (선택)"
        }
    );
    println!(
        "    {} tasks.md",
        if tasks_path.exists() {
            "✅"
        } else {
            "⚠️ (선택)"
        }
    );

    // 갭 분석
    let gap_result = run_gap_analysis(spec_name)?;
    println!("\n  {}", "갭 분석:".yellow());
    println!("    매치율: {}%", colorize_rate(gap_result.match_rate));

    // 권장 조치
    println!("\n  {}", "권장 조치:".yellow());
    if gap_result.match_rate < 70.0 {
        println!(
            "    {} gido code create {} --iterate",
            "→".dimmed(),
            spec_name
        );
        println!("      TDD 모드로 자동 반복 개선 권장");
    } else if gap_result.match_rate < 90.0 {
        println!("    {} gido code create {}", "→".dimmed(), spec_name);
        println!("      추가 구현 필요");
    } else {
        println!("    {} 구현 완료 상태", "✅".green());
        println!(
            "    {} gido spec status {} 로 최종 확인",
            "→".dimmed(),
            spec_name
        );
    }

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    Ok(())
}

/// 파일 목록 핸들러
pub fn handle_list(spec_name: Option<&str>) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📁 생성된 코드 목록".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let specs_dir = crate::gido_paths::specs_dir();
    if !specs_dir.exists() {
        println!("\n  {} 스펙이 없습니다.", "⚠".yellow());
        return Ok(());
    }

    let specs: Vec<_> = if let Some(name) = spec_name {
        vec![amen_spec_dir_path(name)?]
    } else {
        fs::read_dir(&specs_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .map(|e| e.path())
            .collect()
    };

    for spec_path in specs {
        let name = spec_path
            .file_name()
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

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    Ok(())
}
