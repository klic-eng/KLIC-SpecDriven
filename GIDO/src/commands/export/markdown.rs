//! Markdown 병합 모듈
//!
//! 스펙 파일들을 하나의 Markdown 파일로 병합

use colored::Colorize;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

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
    if !is_real_dir(&spec_dir) {
        return Err(format!("스펙이 존재하지 않습니다: {}", name));
    }

    println!("\n  {} 스펙: {}", "📜".cyan(), name.bold());

    let merged = merge_spec_markdown(&spec_dir, name, toc)?;

    let out_path = output
        .map(PathBuf::from)
        .unwrap_or_else(|| spec_dir.join(format!("{}-merged.md", name)));

    write_markdown_output(&out_path, &merged)?;
    println!("  {} → {}", "✅".green(), out_path.display());

    let line_count = merged.lines().count();
    let word_count = merged.split_whitespace().count();
    println!("\n  {}", "📊 통계".yellow());
    println!("  {}", "─".repeat(40));
    println!("    {} 줄 수: {}", "📄".cyan(), line_count);
    println!("    {} 단어 수: {}", "📝".cyan(), word_count);

    Ok(())
}

fn merge_spec_markdown(spec_dir: &Path, name: &str, toc: bool) -> Result<String, String> {
    if !is_real_dir(spec_dir) {
        return Err(format!(
            "스펙 디렉토리가 실제 디렉토리가 아닙니다: {}",
            spec_dir.display()
        ));
    }

    let mut merged = String::new();
    merged.push_str(&format!("# {} Specification\n\n", name));

    if toc {
        merged.push_str("## Table of Contents\n\n");
        merged.push_str("- [Requirements](#requirements)\n");
        if is_real_file(&spec_dir.join("design.md")) {
            merged.push_str("- [Design](#design)\n");
        }
        if is_real_file(&spec_dir.join("tasks.md")) {
            merged.push_str("- [Tasks](#tasks)\n");
        }
        merged.push_str("\n---\n\n");
    }

    let req_path = spec_dir.join("requirements.md");
    if is_real_file(&req_path) {
        merged.push_str("## Requirements\n\n");
        let content = read_real_file(&req_path)?;
        let content = remove_first_heading(&content);
        merged.push_str(&content);
        merged.push_str("\n\n");
    }

    let design_path = spec_dir.join("design.md");
    if is_real_file(&design_path) {
        merged.push_str("## Design\n\n");
        let content = read_real_file(&design_path)?;
        let content = remove_first_heading(&content);
        merged.push_str(&content);
        merged.push_str("\n\n");
    }

    let tasks_path = spec_dir.join("tasks.md");
    if is_real_file(&tasks_path) {
        merged.push_str("## Tasks\n\n");
        let content = read_real_file(&tasks_path)?;
        let content = remove_first_heading(&content);
        merged.push_str(&content);
        merged.push_str("\n\n");
    }

    Ok(merged)
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn read_real_file(path: &Path) -> Result<String, String> {
    if !is_real_file(path) {
        return Err(format!("파일이 실제 파일이 아닙니다: {}", path.display()));
    }

    fs::read_to_string(path).map_err(|e| format!("파일 읽기 실패: {}", e))
}

fn ensure_output_parent(path: &Path) -> Result<(), String> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };

    match parent.symlink_metadata() {
        Ok(metadata) if metadata.file_type().is_dir() => Ok(()),
        Ok(_) => Err(format!(
            "출력 디렉토리가 실제 디렉토리가 아닙니다: {}",
            parent.display()
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("출력 디렉토리 확인 실패: {}", e)),
    }
}

fn write_markdown_output(path: &Path, content: &str) -> Result<(), String> {
    ensure_output_parent(path)?;

    match path.symlink_metadata() {
        Ok(metadata) if metadata.file_type().is_file() => {}
        Ok(_) => {
            return Err(format!(
                "출력 파일이 실제 파일이 아닙니다: {}",
                path.display()
            ));
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(format!("출력 파일 확인 실패: {}", e)),
    }

    fs::write(path, content).map_err(|e| format!("파일 쓰기 실패: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn merge_spec_markdown_ignores_symlinked_sections() {
        let dir = tempfile::tempdir().unwrap();
        let spec_dir = dir.path().join("demo");
        fs::create_dir_all(&spec_dir).unwrap();
        fs::write(
            spec_dir.join("requirements.md"),
            "# Requirements\n\nREQ-001 THE SYSTEM MUST run\n",
        )
        .unwrap();

        let outside_design = dir.path().join("outside-design.md");
        fs::write(&outside_design, "# Design\n\nleaked design\n").unwrap();
        std::os::unix::fs::symlink(&outside_design, spec_dir.join("design.md")).unwrap();

        let merged = merge_spec_markdown(&spec_dir, "demo", true).unwrap();

        assert!(merged.contains("## Requirements"));
        assert!(!merged.contains("- [Design](#design)"));
        assert!(!merged.contains("leaked design"));
    }

    #[cfg(unix)]
    #[test]
    fn merge_spec_markdown_rejects_symlinked_spec_dir() {
        let dir = tempfile::tempdir().unwrap();
        let real_spec = dir.path().join("real-demo");
        let linked_spec = dir.path().join("linked-demo");
        fs::create_dir_all(&real_spec).unwrap();
        std::os::unix::fs::symlink(&real_spec, &linked_spec).unwrap();

        assert!(merge_spec_markdown(&linked_spec, "demo", false).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn write_markdown_output_rejects_symlinked_output_file() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.md");
        let output = dir.path().join("merged.md");
        fs::write(&outside, "unchanged").unwrap();
        std::os::unix::fs::symlink(&outside, &output).unwrap();

        assert!(write_markdown_output(&output, "changed").is_err());
        assert_eq!(fs::read_to_string(outside).unwrap(), "unchanged");
    }
}
