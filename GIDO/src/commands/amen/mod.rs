//! Amen - 스펙 기반 코드 생성
//!
//! requirements.md를 기반으로 TDD 방식의 코드를 생성합니다.
//! 갭 분석 결과에 따라 자동 반복 개선을 수행할 수 있습니다.

pub mod gap;
pub mod generate;
pub mod helpers;
pub mod plan;
pub mod status;
pub mod types;
pub mod validate;

pub use types::AmenArgs;

use colored::Colorize;

use crate::utils::detect_project_tier;
use gap::{create_iteration_plan, run_gap_analysis};
use generate::execute_generation;
use helpers::{
    amen_spec_dir_path, colorize_rate, print_generation_result, print_generation_summary,
    update_tasks_file,
};
use plan::create_generation_plan;
use status::{handle_list, handle_status};
use validate::validate_spec_for_generation;

/// Amen 명령어 핸들러
pub fn handle_amen(args: AmenArgs) -> Result<(), String> {
    // Deprecation warning
    eprintln!("\n{}", "⚠️  DEPRECATION WARNING".yellow().bold());
    eprintln!(
        "{}",
        "   This command has been moved to Claude Code Skills.".yellow()
    );
    eprintln!("\n   Use instead:");
    eprintln!("     {}", "/gido:code:create".cyan());
    eprintln!("\n   Benefits:");
    eprintln!("     - Full LLM context for better code generation");
    eprintln!("     - Interactive TDD workflow");
    eprintln!("     - Better error handling");
    eprintln!("\n   See: .gido/plugins/gido/skills/gido:code:create.md\n");

    if args.status {
        return handle_status(&args.name);
    }

    if args.list {
        return handle_list(Some(&args.name));
    }

    handle_generate(
        &args.name,
        args.tdd,
        args.iterate,
        args.max_iterations,
        args.target_rate,
        &args.output,
        args.verbose,
        args.dry_run,
    )
}

/// 코드 생성 핸들러
#[allow(clippy::too_many_arguments)]
fn handle_generate(
    spec_name: &str,
    tdd: bool,
    iterate: bool,
    max_iterations: u32,
    target_rate: u32,
    output_dir: &str,
    verbose: bool,
    dry_run: bool,
) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!(
        "{}",
        format!("       🙏 Amen: {} 코드 생성", spec_name)
            .cyan()
            .bold()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // 1. 스펙 확인
    let spec_dir = amen_spec_dir_path(spec_name)?;
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", spec_name));
    }

    let req_path = spec_dir.join("requirements.md");
    if !req_path.exists() {
        return Err(format!(
            "requirements.md가 없습니다. gido spec new {}를 먼저 실행하세요.",
            spec_name
        ));
    }

    // 2. 스펙 검증
    println!("\n  {} 스펙 검증 중...", "🔍".cyan());
    let validation_result = validate_spec_for_generation(&req_path)?;
    if !validation_result.is_valid {
        println!("    {} 스펙 검증 실패", "✗".red());
        for error in &validation_result.errors {
            println!("      - {}", error.red());
        }
        return Err("스펙 검증 실패. gido spec validate를 실행하세요.".to_string());
    }
    println!(
        "    {} 스펙 검증 통과 (점수: {})",
        "✓".green(),
        validation_result.score
    );

    // 3. 프로젝트 언어 티어 감지
    let tier = detect_project_tier(output_dir);
    let tdd_guideline = tier.tdd_guideline();
    println!(
        "    {} 프로젝트 티어: {} ({})",
        "🔤".cyan(),
        tier.name(),
        tier.description()
    );
    println!(
        "    {} TDD 레벨: {} (커버리지 {}%)",
        "🧪".cyan(),
        tdd_guideline.level.name(),
        tdd_guideline.coverage_target
    );

    // 4. 생성 계획 수립
    println!("\n  {} 생성 계획 수립 중...", "📋".cyan());
    let plan = create_generation_plan(spec_name, &req_path, tier, tdd)?;

    if plan.items.is_empty() {
        println!("    {} 생성할 항목이 없습니다.", "⚠".yellow());
        return Ok(());
    }

    println!("    {} 생성 항목: {} 개", "✓".green(), plan.items.len());

    if verbose || dry_run {
        println!("\n    {}", "생성 계획:".yellow());
        for item in &plan.items {
            println!(
                "      {} {} → {}",
                item.code_type.icon(),
                item.code_type.description(),
                item.file_path.dimmed()
            );
            if verbose {
                println!(
                    "        {} ({})",
                    item.description.dimmed(),
                    item.requirement_ids.join(", ").dimmed()
                );
            }
        }
    }

    // 5. 드라이런 모드
    if dry_run {
        println!(
            "\n  {} 드라이런 모드 - 실제 파일은 생성되지 않습니다.",
            "ℹ".blue()
        );
        print_generation_summary(&plan);
        return Ok(());
    }

    // 6. 코드 생성 실행
    println!("\n  {} 코드 생성 중...", "⚙️".cyan());
    let mut result = execute_generation(&plan, output_dir, verbose)?;

    // 7. 갭 분석 (iterate 모드)
    if iterate {
        println!("\n  {} 자동 반복 개선 모드", "🔄".cyan());

        let mut current_iteration = 1;
        while current_iteration <= max_iterations {
            println!(
                "\n    [{}/{}] 갭 분석 중...",
                current_iteration, max_iterations
            );

            // 갭 분석 실행
            let gap_result = run_gap_analysis(spec_name)?;
            result.match_rate_after = gap_result.match_rate;

            println!("      매치율: {}%", colorize_rate(gap_result.match_rate));

            if gap_result.match_rate >= target_rate as f64 {
                println!("      {} 목표 매치율 달성!", "✓".green());
                break;
            }

            if gap_result.missing_requirements.is_empty() {
                println!("      {} 추가 생성할 항목 없음", "ℹ".blue());
                break;
            }

            // 추가 코드 생성
            println!(
                "      누락 요구사항: {} 건",
                gap_result.missing_requirements.len()
            );
            let additional_plan = create_iteration_plan(spec_name, &gap_result, tier)?;

            if additional_plan.items.is_empty() {
                break;
            }

            let iteration_result = execute_generation(&additional_plan, output_dir, verbose)?;
            result.files_created.extend(iteration_result.files_created);
            result.files_updated.extend(iteration_result.files_updated);
            result.tests_created += iteration_result.tests_created;
            result.iterations = current_iteration;

            current_iteration += 1;
        }
    } else {
        // 단일 갭 분석
        let gap_result = run_gap_analysis(spec_name)?;
        result.match_rate_after = gap_result.match_rate;
    }

    // 8. 결과 출력
    print_generation_result(&result);

    // 9. tasks.md 업데이트
    update_tasks_file(&spec_dir, &result)?;

    Ok(())
}
