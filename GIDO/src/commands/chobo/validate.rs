//! chobo validate - chobo 스펙 검증

use colored::Colorize;
use std::fs;
use std::path::Path;

use super::chobo_base_dir;

/// chobo 스펙 검증
pub fn handle_validate(name: Option<&str>, strict: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔍 Chobo 스펙 검증".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let base_dir = chobo_base_dir();

    if !base_dir.exists() {
        return Err("chobo 프로젝트가 없습니다.".to_string());
    }

    let projects: Vec<String> = if let Some(n) = name {
        vec![n.to_string()]
    } else {
        fs::read_dir(&base_dir)
            .map_err(|e| format!("디렉토리 읽기 실패: {}", e))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| !n.starts_with('_'))
            .collect()
    };

    let mut total_errors = 0;
    let mut total_warnings = 0;

    for project in &projects {
        let (errors, warnings) = validate_project(&base_dir.join(project), strict)?;
        total_errors += errors;
        total_warnings += warnings;
    }

    println!("\n  {}", "─".repeat(50));
    if total_errors > 0 {
        println!(
            "  {} 검증 실패: {} 오류, {} 경고",
            "❌".red(),
            total_errors,
            total_warnings
        );
        if strict {
            return Err(format!("{} 오류 발견", total_errors));
        }
    } else if total_warnings > 0 {
        println!("  {} 검증 통과 (경고 {}개)", "⚠".yellow(), total_warnings);
    } else {
        println!("  {} 검증 통과!", "✅".green());
    }

    Ok(())
}

fn validate_project(path: &Path, strict: bool) -> Result<(u32, u32), String> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Unknown");

    println!("\n  {} {}", "📁".cyan(), name.bold());

    let mut errors = 0;
    let mut warnings = 0;

    // requirements.md 검증
    let req_path = path.join("requirements.md");
    if req_path.exists() {
        let content =
            fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

        // EARS 패턴 체크
        if !content.contains("WHEN") && !content.contains("THE SYSTEM SHALL") {
            warnings += 1;
            println!("    {} requirements.md: EARS 패턴 미사용", "⚠".yellow());
        }

        // RFC 2119 키워드 체크
        if !content.contains("MUST") && !content.contains("SHOULD") && !content.contains("MAY") {
            warnings += 1;
            println!(
                "    {} requirements.md: RFC 2119 키워드 미사용",
                "⚠".yellow()
            );
        }

        // 요구사항 ID 체크
        if !content.contains("C-SFR-") && !content.contains("G-SFR-") {
            warnings += 1;
            println!("    {} requirements.md: 요구사항 ID 미사용", "⚠".yellow());
        }

        // Frontmatter 체크
        if !content.contains("spec_id:") {
            errors += 1;
            println!("    {} requirements.md: spec_id 누락", "❌".red());
        }
    } else {
        errors += 1;
        println!("    {} requirements.md 없음", "❌".red());
    }

    // 다른 파일들 존재 여부 체크
    let files = ["design.md", "tasks.md", "acceptance.md", "report.md"];
    for file in &files {
        let file_path = path.join(file);
        if !file_path.exists() {
            warnings += 1;
            println!("    {} {} 없음", "⚠".yellow(), file);
        }
    }

    if errors == 0 && warnings == 0 {
        println!("    {} 모든 검증 통과", "✅".green());
    }

    if strict && warnings > 0 {
        errors += warnings;
        warnings = 0;
    }

    Ok((errors, warnings))
}
