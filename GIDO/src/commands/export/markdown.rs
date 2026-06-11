//! Markdown 병합 모듈
//!
//! 스펙 파일들을 하나의 Markdown 파일로 병합

use colored::Colorize;
use std::fs;

use super::helpers::{export_spec_dir_path, find_specs_dir, remove_first_heading};

pub fn handle_markdown(name: &str, output: Option<&str>, toc: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📝 Markdown 병합".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = export_spec_dir_path(&find_specs_dir(), name)?;
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", name));
    }

    println!("\n  {} 스펙: {}", "📜".cyan(), name.bold());

    let mut merged = String::new();
    merged.push_str(&format!("# {} Specification\n\n", name));

    if toc {
        merged.push_str("## Table of Contents\n\n");
        merged.push_str("- [Requirements](#requirements)\n");
        if spec_dir.join("design.md").exists() {
            merged.push_str("- [Design](#design)\n");
        }
        if spec_dir.join("tasks.md").exists() {
            merged.push_str("- [Tasks](#tasks)\n");
        }
        merged.push_str("\n---\n\n");
    }

    let req_path = spec_dir.join("requirements.md");
    if req_path.exists() {
        merged.push_str("## Requirements\n\n");
        let content =
            fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;
        let content = remove_first_heading(&content);
        merged.push_str(&content);
        merged.push_str("\n\n");
    }

    let design_path = spec_dir.join("design.md");
    if design_path.exists() {
        merged.push_str("## Design\n\n");
        let content =
            fs::read_to_string(&design_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;
        let content = remove_first_heading(&content);
        merged.push_str(&content);
        merged.push_str("\n\n");
    }

    let tasks_path = spec_dir.join("tasks.md");
    if tasks_path.exists() {
        merged.push_str("## Tasks\n\n");
        let content =
            fs::read_to_string(&tasks_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;
        let content = remove_first_heading(&content);
        merged.push_str(&content);
        merged.push_str("\n\n");
    }

    let out_path = output
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("{}/{}-merged.md", spec_dir.display(), name));

    fs::write(&out_path, &merged).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
    println!("  {} → {}", "✅".green(), out_path);

    let line_count = merged.lines().count();
    let word_count = merged.split_whitespace().count();
    println!("\n  {}", "📊 통계".yellow());
    println!("  {}", "─".repeat(40));
    println!("    {} 줄 수: {}", "📄".cyan(), line_count);
    println!("    {} 단어 수: {}", "📝".cyan(), word_count);

    Ok(())
}
