//! 스펙 리뷰, 승인, 확정 핸들러

use colored::Colorize;
use std::fs;
use std::path::Path;

use super::helpers::{
    format_status, legacy_spec_dir_path, legacy_specs_dir, output_spec_dir_path, read_spec_summary,
    truncate_str, update_spec_status,
};

/// 스펙 리뷰 핸들러
pub fn handle_review(spec_name: Option<&str>) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📝 Reverse Spec Review".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let legacy_dir = legacy_specs_dir();
    if !legacy_dir.exists() {
        return Err("생성된 스펙이 없습니다. 먼저 gido reverse scan을 실행하세요.".to_string());
    }

    if let Some(name) = spec_name {
        // 특정 스펙 리뷰
        let spec_dir = legacy_spec_dir_path(name)?;
        if !spec_dir.exists() {
            return Err(format!("스펙이 존재하지 않습니다: {}", name));
        }
        review_single_spec(&spec_dir, name)?;
    } else {
        // 전체 스펙 리뷰
        let specs: Vec<_> = fs::read_dir(&legacy_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .collect();

        if specs.is_empty() {
            return Err("리뷰할 스펙이 없습니다.".to_string());
        }

        println!(
            "\n  {:<20} {:>10} {:>10} {:>10}",
            "스펙", "요구사항", "신뢰도", "상태"
        );
        println!("  {}", "─".repeat(55));

        for entry in specs {
            let spec_dir = entry.path();
            let name = spec_dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");

            if let Some((req_count, confidence, status)) = read_spec_summary(&spec_dir) {
                let status_icon = match status.as_str() {
                    "approved" => "✅",
                    "reviewed" => "📝",
                    _ => "📋",
                };
                println!(
                    "  {:<20} {:>10} {:>8}% {:>10}",
                    truncate_str(name, 20),
                    req_count,
                    (confidence * 100.0) as u32,
                    status_icon
                );
            }
        }

        println!(
            "\n  {} 상세 리뷰: gido reverse review <spec-name>",
            "→".dimmed()
        );

        // AI 지원 안내
        println!("\n  {}", "🤖 AI 지원 스펙 리뷰".cyan());
        println!("  {}", "─".repeat(40));
        println!("    Claude Code에서 /gido:reverse review 실행");
        println!("    → AI가 생성된 스펙의 완성도/일관성 검토");
        println!("    → 누락된 요구사항 제안, 중복 제거");
    }

    Ok(())
}

/// 단일 스펙 리뷰
fn review_single_spec(spec_dir: &Path, name: &str) -> Result<(), String> {
    let req_path = spec_dir.join("requirements.md");
    if !req_path.exists() {
        return Err(format!("requirements.md가 없습니다: {}", name));
    }

    let content = fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // 프론트매터 파싱
    let mut confidence = 0.0;
    let mut status = "draft".to_string();
    let mut req_count = 0;

    for line in content.lines() {
        if line.starts_with("confidence:") {
            if let Some(val) = line.split(':').nth(1) {
                confidence = val.trim().trim_end_matches('%').parse().unwrap_or(0.0);
                if confidence > 1.0 {
                    confidence /= 100.0;
                }
            }
        } else if line.starts_with("status:") {
            if let Some(val) = line.split(':').nth(1) {
                status = val.trim().to_string();
            }
        } else if line.starts_with("**REQ-") {
            req_count += 1;
        }
    }

    println!("\n  {} {}", "📜".cyan(), name.bold());
    println!("    상태: {}", format_status(&status));
    println!("    요구사항: {} 건", req_count);
    println!("    신뢰도: {:.1}%", confidence * 100.0);

    // 요구사항 목록 표시
    println!("\n  {}", "요구사항 목록:".yellow());

    let mut in_requirements = false;
    for line in content.lines() {
        if line.contains("## Functional Requirements") {
            in_requirements = true;
            continue;
        }
        if in_requirements && line.starts_with("## ") {
            break;
        }
        if in_requirements && line.starts_with("**REQ-") {
            // **REQ-001** [MUST] _(confidence: 80%)_
            println!("    {}", line);
        }
    }

    // 상태에 따른 안내
    println!("\n  {} 다음 단계:", "📋".cyan());
    match status.as_str() {
        "draft" => {
            println!("    1. requirements.md 파일을 직접 편집하여 수정");
            println!("    2. gido reverse approve {} # 승인", name);
        }
        "reviewed" => {
            println!("    gido reverse approve {} # 승인", name);
        }
        "approved" => {
            println!(
                "    gido reverse finalize {} # 최종 확정 (일반 스펙으로 이동)",
                name
            );
        }
        _ => {}
    }

    Ok(())
}

/// 스펙 승인 핸들러
pub fn handle_approve(name: &str) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       ✅ Spec Approval".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = legacy_spec_dir_path(name)?;
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", name));
    }

    let req_path = spec_dir.join("requirements.md");
    let content = fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // 상태 업데이트
    let updated = content
        .replace("status: draft", "status: approved")
        .replace("status: reviewed", "status: approved");

    fs::write(&req_path, updated).map_err(|e| format!("파일 저장 실패: {}", e))?;

    // 메타데이터 업데이트
    update_spec_status(&spec_dir, "approved")?;

    println!("\n  {} 스펙 승인 완료: {}", "✅".green(), name);
    println!("\n  {} 다음 단계:", "📋".cyan());
    println!("    gido reverse finalize {} # 일반 스펙으로 이동", name);

    Ok(())
}

/// 스펙 최종 확정 핸들러
pub fn handle_finalize(spec_name: Option<&str>) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🎯 Spec Finalization".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let legacy_dir = legacy_specs_dir();
    let target_dir = crate::gido_paths::specs_dir();

    if let Some(name) = spec_name {
        finalize_single_spec(&legacy_dir, &target_dir, name)?;
    } else {
        // 승인된 모든 스펙 확정
        let specs: Vec<_> = fs::read_dir(&legacy_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .collect();

        let mut finalized = 0;
        for entry in specs {
            let spec_dir = entry.path();
            let name = spec_dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");

            if let Some((_, _, status)) = read_spec_summary(&spec_dir) {
                if status == "approved" {
                    match finalize_single_spec(&legacy_dir, &target_dir, name) {
                        Ok(_) => finalized += 1,
                        Err(e) => println!("  {} {} - {}", "⚠".yellow(), name, e),
                    }
                }
            }
        }

        if finalized == 0 {
            return Err(
                "확정할 승인된 스펙이 없습니다. 먼저 gido reverse approve를 실행하세요."
                    .to_string(),
            );
        }

        println!("\n  {} {} 개 스펙 확정 완료", "✅".green(), finalized);
    }

    Ok(())
}

/// 단일 스펙 확정
fn finalize_single_spec(legacy_dir: &Path, target_dir: &Path, name: &str) -> Result<(), String> {
    let source_dir = output_spec_dir_path(legacy_dir, name)?;
    let dest_dir = output_spec_dir_path(target_dir, name)?;

    if !source_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", name));
    }

    // 상태 확인
    if let Some((_, _, status)) = read_spec_summary(&source_dir) {
        if status != "approved" {
            return Err(format!(
                "승인되지 않은 스펙입니다. 먼저 gido reverse approve {}를 실행하세요.",
                name
            ));
        }
    }

    // 이동
    if dest_dir.exists() {
        // 백업
        let backup_dir = target_dir.join(format!("{}.backup", name));
        fs::rename(&dest_dir, &backup_dir).map_err(|e| format!("백업 실패: {}", e))?;
        println!("  {} 기존 스펙 백업: {}", "📦".cyan(), backup_dir.display());
    }

    fs::rename(&source_dir, &dest_dir).map_err(|e| format!("이동 실패: {}", e))?;

    // 상태 최종 업데이트
    let req_path = dest_dir.join("requirements.md");
    if let Ok(content) = fs::read_to_string(&req_path) {
        let updated = content
            .replace("status: approved", "status: finalized")
            .replace("source: auto-reverse", "source: reverse-finalized");
        let _ = fs::write(&req_path, updated);
    }

    println!(
        "  {} 스펙 확정: {} → {}",
        "✅".green(),
        name,
        dest_dir.display()
    );

    Ok(())
}
