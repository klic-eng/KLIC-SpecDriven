//! Domain 컨텍스트 관리
//!
//! 활성 도메인 전환, 컨텍스트 표시

use super::helpers::{load_context, load_registry, save_context};
use colored::Colorize;

/// 활성 도메인 전환
pub fn handle_switch(domain_ids: &[String], clear: bool) -> Result<(), String> {
    let registry = load_registry()?;
    let mut context = load_context()?;

    if clear {
        context.clear();
        save_context(&context)?;
        println!(
            "{} 활성 도메인 컨텍스트를 초기화했습니다",
            "Cleared".green().bold()
        );
        return Ok(());
    }

    // 도메인 존재 확인
    let mut not_found = Vec::new();
    let mut valid_ids = Vec::new();

    for id in domain_ids {
        if registry.contains(id) {
            valid_ids.push(id.clone());
        } else {
            not_found.push(id.clone());
        }
    }

    if !not_found.is_empty() {
        println!("{} 도메인을 찾을 수 없습니다:", "Warning:".yellow());
        for id in &not_found {
            println!("    {} {}", "✗".red(), id);
        }
    }

    if valid_ids.is_empty() {
        return Err("유효한 도메인이 없습니다".to_string());
    }

    // 컨텍스트 설정
    context.set_active(valid_ids.clone());
    save_context(&context)?;

    println!("{} 활성 도메인을 전환했습니다:", "Switched".green().bold());
    for id in &valid_ids {
        println!("    {} {}", "✓".green(), id.cyan());
    }

    Ok(())
}

/// 현재 컨텍스트 표시
pub fn handle_context() -> Result<(), String> {
    let context = load_context()?;
    let registry = load_registry()?;

    println!("{}", "Domain Context".cyan().bold());
    println!();

    if context.active_domains.is_empty() && context.read_only_domains.is_empty() {
        println!(
            "  {} 활성 도메인이 설정되어 있지 않습니다",
            "Info:".yellow()
        );
        println!();
        println!(
            "  {} gido domain switch <domain...>",
            "Set active:".dimmed()
        );
        return Ok(());
    }

    // 활성 도메인
    if !context.active_domains.is_empty() {
        println!(
            "  {} ({}개)",
            "Active Domains".yellow(),
            context.active_domains.len()
        );
        for id in &context.active_domains {
            let desc = registry
                .get(id)
                .map(|d| d.description.clone())
                .unwrap_or_else(|| "(삭제됨)".to_string());
            println!("    {} {} - {}", "✓".green(), id.cyan(), desc.dimmed());
        }
    }

    // 읽기 전용 도메인
    if !context.read_only_domains.is_empty() {
        println!();
        println!(
            "  {} ({}개)",
            "Read-Only Domains".yellow(),
            context.read_only_domains.len()
        );
        for id in &context.read_only_domains {
            let desc = registry
                .get(id)
                .map(|d| d.description.clone())
                .unwrap_or_else(|| "(삭제됨)".to_string());
            println!("    {} {} - {}", "○".blue(), id.cyan(), desc.dimmed());
        }
    }

    // 컨텍스트 내 스펙 목록
    println!();
    println!("  {} ", "Specs in Context".yellow());

    let mut all_specs = Vec::new();
    for id in &context.active_domains {
        if let Some(domain) = registry.get(id) {
            for spec in &domain.specs {
                if !all_specs.contains(spec) {
                    all_specs.push(spec.clone());
                }
            }
        }
    }

    if all_specs.is_empty() {
        println!("    {}", "_컨텍스트 내 스펙 없음_".dimmed());
    } else {
        all_specs.sort();
        for spec in &all_specs {
            println!("    {} {}", "•".cyan(), spec);
        }
    }

    Ok(())
}
