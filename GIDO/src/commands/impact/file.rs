//! 파일 변경 영향 분석

use colored::Colorize;
use std::fs;
use std::path::Path;

use super::graph::{build_dependency_graph, extract_imports};
use super::helpers::{is_real_file_path, normalize_path, path_exists_no_follow};
use super::types::DependencyGraph;

/// 파일 변경 영향 분석 핸들러
pub fn handle_file_impact(file_path: &str, reverse: bool, verbose: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📁 File Impact Analysis".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let path = Path::new(file_path);
    if !path_exists_no_follow(path) {
        return Err(format!("파일이 존재하지 않습니다: {}", file_path));
    }
    if !is_real_file_path(path) {
        return Err(format!("파일이 실제 파일이 아닙니다: {}", file_path));
    }

    println!("\n  {} 파일: {}", "📄".cyan(), file_path);
    println!(
        "  {} 모드: {}",
        "🔍".cyan(),
        if reverse {
            "역방향 (사용처)"
        } else {
            "순방향 (의존성)"
        }
    );

    // 의존성 그래프 구축
    let graph = build_dependency_graph("src", verbose)?;

    let file_key = normalize_path(file_path);

    if reverse {
        // 이 파일을 사용하는 곳
        println!("\n  {} 이 파일을 import하는 파일:", "📥".yellow());

        if let Some(dep) = graph.files.get(&file_key) {
            if dep.imported_by.is_empty() {
                println!("    (없음)");
            } else {
                for f in &dep.imported_by {
                    println!("    {} {}", "←".green(), f);
                }
            }
        } else {
            println!("    (의존성 정보 없음)");
        }
    } else {
        // 이 파일이 의존하는 것
        println!("\n  {} 이 파일이 import하는 것:", "📤".yellow());

        if let Some(dep) = graph.files.get(&file_key) {
            if dep.imports.is_empty() {
                println!("    (없음)");
            } else {
                for f in &dep.imports {
                    println!("    {} {}", "→".green(), f);
                }
            }
        } else {
            // 직접 파일 분석
            if let Ok(content) = fs::read_to_string(path) {
                let imports = extract_imports(&content, file_path);
                if imports.is_empty() {
                    println!("    (없음)");
                } else {
                    for imp in &imports {
                        println!("    {} {}", "→".green(), imp);
                    }
                }
            }
        }
    }

    // 위험도 계산
    let risk = calculate_file_risk(&graph, &file_key);
    println!("\n  {} 변경 위험도: {}%", "⚠".yellow(), risk);

    if risk >= 70 {
        println!("    {} 높은 위험도 - 신중한 테스트 필요", "🔴".red());
    } else if risk >= 40 {
        println!("    {} 중간 위험도 - 관련 테스트 실행 권장", "🟡".yellow());
    } else {
        println!("    {} 낮은 위험도", "🟢".green());
    }

    Ok(())
}

/// 파일 위험도 계산
pub fn calculate_file_risk(graph: &DependencyGraph, file_key: &str) -> u32 {
    let mut risk = 0u32;

    if let Some(dep) = graph.files.get(file_key) {
        // import하는 파일이 많을수록 위험
        risk += (dep.imported_by.len() * 15).min(60) as u32;

        // 함수가 많을수록 위험
        risk += (dep.functions.len() * 2).min(20) as u32;
    }

    risk.min(100)
}
