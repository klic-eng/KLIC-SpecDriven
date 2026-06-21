//! 유틸리티 함수

use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};

use super::types::{GenerationPlan, GenerationResult};
use crate::commands::spec::helpers::safe_spec_dir_path;

pub fn amen_spec_dir_path(spec_name: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(&crate::gido_paths::specs_dir(), spec_name)
        .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", spec_name))
}

/// 생성 요약 출력
pub fn print_generation_summary(plan: &GenerationPlan) {
    println!("\n  {}", "생성 요약:".yellow());
    println!("    스펙: {}", plan.spec_name);
    println!(
        "    티어: {} ({})",
        plan.tier.name(),
        plan.tier.description()
    );
    println!(
        "    TDD 모드: {}",
        if plan.tdd_mode {
            "활성화"
        } else {
            "비활성화"
        }
    );
    println!("    생성 항목: {} 개", plan.items.len());

    for item in &plan.items {
        println!(
            "      {} {} → {}",
            item.code_type.icon(),
            item.code_type.description(),
            item.file_path
        );
    }
}

/// 생성 결과 출력
pub fn print_generation_result(result: &GenerationResult) {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".green()
    );
    println!("{}", "       ✅ Amen 완료".green().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".green()
    );

    println!("\n  {}", "생성 결과:".yellow());
    println!("    생성된 파일: {} 개", result.files_created.len());
    println!("    업데이트된 파일: {} 개", result.files_updated.len());
    println!("    테스트 파일: {} 개", result.tests_created);

    if result.iterations > 1 {
        println!("    반복 횟수: {} 회", result.iterations);
    }

    if result.match_rate_after > 0.0 {
        println!("\n  {}", "매치율:".yellow());
        if result.match_rate_before > 0.0 {
            println!("    이전: {}%", result.match_rate_before as u32);
        }
        println!("    현재: {}%", colorize_rate(result.match_rate_after));
    }

    println!("\n  {}", "다음 단계:".yellow());
    println!(
        "    1. {} - 갭 분석",
        format!("gido analyze gap {}", result.spec_name).cyan()
    );
    println!("    2. {} - 테스트 실행", "cargo test".cyan());
    println!(
        "    3. {} - 상태 확인",
        format!("gido spec status {}", result.spec_name).cyan()
    );
}

/// tasks.md 업데이트
pub fn update_tasks_file(spec_dir: &Path, result: &GenerationResult) -> Result<(), String> {
    let tasks_path = spec_dir.join("tasks.md");

    if !tasks_path.exists() {
        return Ok(());
    }

    let content = fs::read_to_string(&tasks_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // 진행률 업데이트
    let updated = content
        .replace("status: pending", "status: in_progress")
        .replace(
            "completed: 0",
            &format!("completed: {}", result.files_created.len()),
        )
        .replace(
            "percentage: 0",
            &format!("percentage: {}", (result.match_rate_after as u32).min(100)),
        );

    fs::write(&tasks_path, updated).map_err(|e| format!("파일 쓰기 실패: {}", e))?;

    Ok(())
}

/// 매치율 컬러링
pub fn colorize_rate(rate: f64) -> colored::ColoredString {
    let rate_str = format!("{}", rate as u32);
    if rate >= 90.0 {
        rate_str.green()
    } else if rate >= 70.0 {
        rate_str.yellow()
    } else {
        rate_str.red()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amen_spec_dir_path_rejects_traversal_names() {
        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(amen_spec_dir_path(spec_name).is_err());
        }
    }
}
