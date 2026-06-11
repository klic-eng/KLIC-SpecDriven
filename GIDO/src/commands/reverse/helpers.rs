//! 유틸리티 함수

use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::analyzers::AnalyzerRegistry;
use crate::commands::spec::helpers::safe_spec_dir_path;
use crate::reverse::GeneratedSpec;

/// 제외할 경로 확인
pub fn is_excluded(path: &Path) -> bool {
    let excluded = [
        "node_modules",
        ".git",
        "target",
        "dist",
        "build",
        "__pycache__",
        ".pytest_cache",
        ".mypy_cache",
        "vendor",
        ".cargo",
        ".rustup",
    ];

    path.components().any(|c| {
        if let std::path::Component::Normal(name) = c {
            if let Some(name_str) = name.to_str() {
                return excluded.contains(&name_str);
            }
        }
        false
    })
}

pub fn legacy_specs_dir() -> PathBuf {
    crate::gido_paths::specs_dir().join("legacy")
}

pub fn output_spec_dir_path(output_path: &Path, name: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(output_path, name)
        .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", name))
}

pub fn legacy_spec_dir_path(name: &str) -> Result<PathBuf, String> {
    output_spec_dir_path(&legacy_specs_dir(), name)
}

pub fn safe_output_file_stem(value: &str, fallback: &str) -> String {
    let mut stem = String::new();
    let mut last_was_dash = false;

    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            stem.push(ch.to_ascii_lowercase());
            last_was_dash = false;
        } else if !last_was_dash {
            stem.push('-');
            last_was_dash = true;
        }

        if stem.len() >= 96 {
            break;
        }
    }

    let stem = stem.trim_matches('-');
    if stem.is_empty() {
        fallback.to_string()
    } else {
        stem.to_string()
    }
}

/// 스펙 메타데이터 저장
pub fn save_spec_metadata(spec_dir: &Path, spec: &GeneratedSpec) -> Result<(), String> {
    let meta = format!(
        r#"{{
  "name": "{}",
  "status": "{}",
  "confidence": {},
  "requirements_count": {},
  "generated_at": "{}",
  "analyzed_files": {}
}}"#,
        spec.name,
        spec.status.as_str(),
        spec.overall_confidence,
        spec.requirements.len(),
        spec.generated_at,
        spec.analyzed_files.len()
    );

    let meta_path = spec_dir.join("metadata.json");
    fs::write(meta_path, meta).map_err(|e| format!("메타데이터 저장 실패: {}", e))
}

/// 스펙 상태 업데이트
pub fn update_spec_status(spec_dir: &Path, status: &str) -> Result<(), String> {
    let meta_path = spec_dir.join("metadata.json");
    if let Ok(content) = fs::read_to_string(&meta_path) {
        // 간단한 문자열 치환 (JSON 파서 없이)
        let updated = content
            .replace(
                "\"status\": \"draft\"",
                &format!("\"status\": \"{}\"", status),
            )
            .replace(
                "\"status\": \"reviewed\"",
                &format!("\"status\": \"{}\"", status),
            );
        fs::write(&meta_path, updated).map_err(|e| format!("메타데이터 업데이트 실패: {}", e))?;
    }
    Ok(())
}

/// 스펙 요약 읽기
pub fn read_spec_summary(spec_dir: &Path) -> Option<(usize, f64, String)> {
    let meta_path = spec_dir.join("metadata.json");
    if let Ok(content) = fs::read_to_string(&meta_path) {
        // 간단한 파싱
        let mut req_count = 0;
        let mut confidence = 0.0;
        let mut status = String::from("draft");

        for line in content.lines() {
            if line.contains("\"requirements_count\"") {
                if let Some(val) = line.split(':').nth(1) {
                    req_count = val.trim().trim_matches(',').parse().unwrap_or(0);
                }
            } else if line.contains("\"confidence\"") {
                if let Some(val) = line.split(':').nth(1) {
                    confidence = val.trim().trim_matches(',').parse().unwrap_or(0.0);
                }
            } else if line.contains("\"status\"") {
                if let Some(val) = line.split(':').nth(1) {
                    status = val.trim().trim_matches(&['"', ',', ' '][..]).to_string();
                }
            }
        }

        return Some((req_count, confidence, status));
    }
    None
}

/// 상태 포맷
pub fn format_status(status: &str) -> colored::ColoredString {
    match status {
        "draft" => "📋 Draft".yellow(),
        "reviewed" => "📝 Reviewed".cyan(),
        "approved" => "✅ Approved".green(),
        "finalized" => "🎯 Finalized".green().bold(),
        _ => status.normal(),
    }
}

/// 문자열 자르기
pub fn truncate_str(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len.saturating_sub(3)])
    }
}

/// 지원 언어 목록 핸들러
pub fn handle_languages() -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔧 Supported Languages".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let registry = AnalyzerRegistry::new();

    println!("\n  {} {}", "📝".cyan(), "소스 코드 분석".yellow());
    println!("  {:<15} {:>10} {:>20}", "언어", "정확도", "분석기");
    println!("  {}", "─".repeat(50));

    // 지원 언어 (모두 활성화됨)
    println!("  {:<15} {:>8}% {:>20}", "Rust", "100", "syn (native AST)");
    println!("  {:<15} {:>8}% {:>20}", "Python", "95", "tree-sitter");
    println!("  {:<15} {:>8}% {:>20}", "TypeScript", "95", "tree-sitter");
    println!("  {:<15} {:>8}% {:>20}", "JavaScript", "95", "tree-sitter");
    println!("  {:<15} {:>8}% {:>20}", "Go", "95", "tree-sitter");
    println!("  {:<15} {:>8}% {:>20}", "Java", "95", "tree-sitter");

    let mut exts: Vec<_> = registry.supported_extensions();
    exts.sort();
    println!("\n  {} 지원 확장자: {}", "✅".green(), exts.join(", "));

    // 바이너리 분석
    println!("\n  {} {}", "🔬".cyan(), "바이너리 분석".yellow());
    println!("  {:<15} {:>10} {:>20}", "포맷", "정확도", "분석기");
    println!("  {}", "─".repeat(50));
    println!("  {:<15} {:>8}% {:>20}", "ELF", "70", "goblin");
    println!("  {:<15} {:>8}% {:>20}", "PE/PE+", "70", "goblin");
    println!("  {:<15} {:>8}% {:>20}", "Mach-O", "70", "goblin");

    println!(
        "\n  {} 디스어셈블리: x86, x86_64, ARM, ARM64 (capstone)",
        "✅".green()
    );

    // 사용법
    println!("\n  {} 사용법:", "📋".cyan());
    println!("    gido reverse scan <path>              # 소스 코드 → 스펙");
    println!("    gido reverse binary <file> --all      # 바이너리 → 분석");

    Ok(())
}

/// AST-based code analysis legitimacy notice
/// Displayed before any reverse engineering operation
pub fn print_ast_analysis_notice() {
    println!(
        "\n  {}",
        "📋 AST-Based Code Analysis Notice".bright_blue().bold()
    );
    println!("  {}", "─".repeat(50));
    println!("  This tool is intended for the following purposes only:");
    println!();
    println!(
        "  {} Analyzing your own code (refactoring/structure analysis)",
        "✅".green()
    );
    println!(
        "  {} Learning open-source libraries (license compliant)",
        "✅".green()
    );
    println!(
        "  {} Developing static analysis tools (compilers/linters)",
        "✅".green()
    );
    println!(
        "  {} Extracting requirements for spec-driven development",
        "✅".green()
    );
    println!();
    println!(
        "  {} Unauthorized analysis/copying of copyrighted code",
        "❌".red()
    );
    println!("  {} Reusing code in violation of licenses", "❌".red());
    println!(
        "  {} Analyzing for malicious exploitation purposes",
        "❌".red()
    );
    println!("  {}", "─".repeat(50));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_spec_dir_path_rejects_traversal_names() {
        let dir = tempfile::tempdir().unwrap();

        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(output_spec_dir_path(dir.path(), spec_name).is_err());
        }
    }

    #[test]
    fn safe_output_file_stem_removes_path_syntax() {
        for value in ["../outside", "nested/function", r"nested\function", "a..b"] {
            let stem = safe_output_file_stem(value, "fallback");
            assert!(!stem.contains('/'));
            assert!(!stem.contains('\\'));
            assert!(!stem.contains(".."));
            assert!(!stem.is_empty());
        }
    }

    #[test]
    fn safe_output_file_stem_falls_back_for_non_ascii_values() {
        assert_eq!(safe_output_file_stem("함수", "function"), "function");
    }
}
