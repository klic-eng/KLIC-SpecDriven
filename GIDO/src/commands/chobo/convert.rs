//! chobo convert - 정식 스펙으로 승격

use colored::Colorize;
use std::fs;
use std::path::Path;

use super::validate::handle_validate;
use super::{chobo_archive_dir, chobo_base_dir};

/// 정식 스펙으로 승격
pub fn handle_convert(name: &str) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!(
        "{}",
        format!("       🚀 {} 정식 스펙 승격", name).cyan().bold()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let chobo_dir = chobo_base_dir().join(name);
    let specs_dir = crate::gido_paths::specs_dir().join(name);
    let archive_dir = chobo_archive_dir();

    if !chobo_dir.exists() {
        return Err(format!("프로젝트를 찾을 수 없습니다: {}", name));
    }

    if specs_dir.exists() {
        return Err(format!(
            "이미 정식 스펙이 존재합니다: {}",
            specs_dir.display()
        ));
    }

    // Step 1: 검증
    println!("\n  {} Step 1: 스펙 검증", "→".cyan());
    if let Err(e) = handle_validate(Some(name), false) {
        println!("    {} 검증 실패: {}", "❌".red(), e);
        println!("\n    검증 오류를 수정한 후 다시 시도하세요.");
        return Ok(());
    }
    println!("    {} 검증 통과", "✅".green());

    // Step 2: 누락 섹션 확인 및 알림
    println!("\n  {} Step 2: 누락 섹션 확인", "→".cyan());
    let missing_sections = check_missing_sections(&chobo_dir);
    if !missing_sections.is_empty() {
        println!("    {} 다음 섹션이 보강됩니다 (빈 상태):", "ℹ".blue());
        for section in &missing_sections {
            println!("      {} {}", "·".dimmed(), section);
        }
    } else {
        println!("    {} 모든 섹션 존재", "✅".green());
    }

    // Step 3: 복사
    println!("\n  {} Step 3: 정식 스펙으로 복사", "→".cyan());
    copy_dir_recursive(&chobo_dir, &specs_dir)?;
    println!(
        "    {} → {}",
        chobo_dir.display().to_string().dimmed(),
        specs_dir.display().to_string().cyan()
    );

    // Step 4: 원본 아카이브
    println!("\n  {} Step 4: 원본 아카이브", "→".cyan());
    fs::create_dir_all(&archive_dir).map_err(|e| format!("아카이브 디렉토리 생성 실패: {}", e))?;

    let archive_dest = archive_dir.join(format!("{}-converted", name));
    fs::rename(&chobo_dir, &archive_dest).map_err(|e| format!("아카이브 이동 실패: {}", e))?;
    println!("    {} 원본 보관: {}", "📦".cyan(), archive_dest.display());

    println!("\n  {} 승격 완료!", "🎉".green());
    println!(
        "\n  {} 정식 스펙 위치: {}",
        "📂".cyan(),
        specs_dir.display()
    );
    println!(
        "    이제 {} 명령어로 관리할 수 있습니다.",
        "gido spec".cyan()
    );

    Ok(())
}

fn check_missing_sections(path: &Path) -> Vec<String> {
    let mut missing = Vec::new();

    // requirements.md 필수 섹션 체크
    let req_path = path.join("requirements.md");
    if req_path.exists() {
        if let Ok(content) = fs::read_to_string(&req_path) {
            let required = ["## 1. 개요", "## 2. 주요 기능", "## 5. 성공 기준"];
            for section in &required {
                if !content.contains(section) {
                    missing.push(format!("requirements.md: {}", section));
                }
            }
        }
    }

    missing
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    for entry in fs::read_dir(src)
        .map_err(|e| format!("읽기 실패: {}", e))?
        .flatten()
    {
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path).map_err(|e| format!("복사 실패: {}", e))?;
        }
    }

    Ok(())
}
