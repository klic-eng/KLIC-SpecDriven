//! Domain 링크 연산
//!
//! link, unlink, depends 명령어 구현

use super::helpers::{create_domain_metadata, load_registry, save_registry, spec_exists};
use super::types::DependencyType;
use colored::Colorize;

/// 스펙을 도메인에 연결
pub fn handle_link(domain_id: &str, spec_ids: &[String]) -> Result<(), String> {
    let mut registry = load_registry()?;

    let domain = registry
        .get_mut(domain_id)
        .ok_or_else(|| format!("도메인을 찾을 수 없습니다: {}", domain_id))?;

    let mut linked = Vec::new();
    let mut already_linked = Vec::new();
    let mut not_found = Vec::new();

    for spec_id in spec_ids {
        // 스펙 존재 확인
        if !spec_exists(spec_id) {
            not_found.push(spec_id.clone());
            continue;
        }

        // 이미 연결되어 있는지 확인
        if domain.specs.contains(spec_id) {
            already_linked.push(spec_id.clone());
            continue;
        }

        // 연결
        domain.link_spec(spec_id);
        linked.push(spec_id.clone());
    }

    // 메타데이터 업데이트
    if !linked.is_empty() {
        create_domain_metadata(domain)?;
        save_registry(&registry)?;
    }

    // 결과 출력
    if !linked.is_empty() {
        println!("{} 스펙을 도메인에 연결했습니다:", "Linked".green().bold());
        for spec in &linked {
            println!("    {} {} → {}", "✓".green(), spec, domain_id.cyan());
        }
    }

    if !already_linked.is_empty() {
        println!("{} 이미 연결된 스펙:", "Info:".yellow());
        for spec in &already_linked {
            println!("    {} {}", "•".yellow(), spec);
        }
    }

    if !not_found.is_empty() {
        println!("{} 스펙을 찾을 수 없습니다:", "Warning:".red());
        for spec in &not_found {
            println!("    {} {}", "✗".red(), spec);
        }
    }

    Ok(())
}

/// 스펙 연결 해제
pub fn handle_unlink(domain_id: &str, spec_ids: &[String]) -> Result<(), String> {
    let mut registry = load_registry()?;

    let domain = registry
        .get_mut(domain_id)
        .ok_or_else(|| format!("도메인을 찾을 수 없습니다: {}", domain_id))?;

    let mut unlinked = Vec::new();
    let mut not_linked = Vec::new();

    for spec_id in spec_ids {
        if domain.unlink_spec(spec_id) {
            unlinked.push(spec_id.clone());
        } else {
            not_linked.push(spec_id.clone());
        }
    }

    // 메타데이터 업데이트
    if !unlinked.is_empty() {
        create_domain_metadata(domain)?;
        save_registry(&registry)?;
    }

    // 결과 출력
    if !unlinked.is_empty() {
        println!("{} 스펙 연결을 해제했습니다:", "Unlinked".green().bold());
        for spec in &unlinked {
            println!("    {} {} ✗ {}", "✓".green(), spec, domain_id.dimmed());
        }
    }

    if !not_linked.is_empty() {
        println!("{} 연결되어 있지 않은 스펙:", "Info:".yellow());
        for spec in &not_linked {
            println!("    {} {}", "•".yellow(), spec);
        }
    }

    Ok(())
}

/// 도메인 의존성 추가
pub fn handle_depends(
    source_id: &str,
    target_id: &str,
    dep_type_str: &str,
    description: Option<String>,
) -> Result<(), String> {
    // 의존성 타입 파싱
    let dep_type = DependencyType::from_str(dep_type_str).ok_or_else(|| {
        format!(
            "잘못된 의존성 타입: {} (uses, extends, implements 중 하나)",
            dep_type_str
        )
    })?;

    let mut registry = load_registry()?;

    // 소스 도메인 확인
    if !registry.contains(source_id) {
        return Err(format!("소스 도메인을 찾을 수 없습니다: {}", source_id));
    }

    // 타겟 도메인 확인
    if !registry.contains(target_id) {
        return Err(format!("타겟 도메인을 찾을 수 없습니다: {}", target_id));
    }

    // 자기 자신에 대한 의존성 금지
    if source_id == target_id {
        return Err("자기 자신에 대한 의존성은 허용되지 않습니다".to_string());
    }

    // 의존성 추가
    let domain = registry
        .get_mut(source_id)
        .ok_or_else(|| format!("소스 도메인을 찾을 수 없습니다: {}", source_id))?;
    domain.add_dependency(target_id, dep_type.clone(), description.clone());

    // 메타데이터 업데이트
    create_domain_metadata(domain)?;
    save_registry(&registry)?;

    println!(
        "{} 의존성을 추가했습니다: {} {} {}",
        "Added".green().bold(),
        source_id.cyan(),
        dep_type.icon().yellow(),
        target_id.cyan()
    );

    if let Some(desc) = description {
        println!("    {} {}", "Description:".dimmed(), desc);
    }

    // 사이클 경고
    if let Ok(result) = super::graph::detect_cycles(&registry) {
        if result.has_cycle {
            println!();
            println!(
                "{} 의존성 사이클이 감지되었습니다!",
                "Warning:".yellow().bold()
            );
            for cycle in &result.cycles {
                println!("    {} {}", "Cycle:".red(), cycle.join(" → "));
            }
        }
    }

    Ok(())
}

/// 도메인 의존성 제거
pub fn handle_remove_dependency(source_id: &str, target_id: &str) -> Result<(), String> {
    let mut registry = load_registry()?;

    let domain = registry
        .get_mut(source_id)
        .ok_or_else(|| format!("도메인을 찾을 수 없습니다: {}", source_id))?;

    if domain.remove_dependency(target_id) {
        create_domain_metadata(domain)?;
        save_registry(&registry)?;
        println!(
            "{} 의존성을 제거했습니다: {} → {}",
            "Removed".green().bold(),
            source_id.cyan(),
            target_id.dimmed()
        );
    } else {
        println!(
            "{} 의존성이 존재하지 않습니다: {} → {}",
            "Info:".yellow(),
            source_id,
            target_id
        );
    }

    Ok(())
}
