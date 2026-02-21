//! Domain CRUD 연산
//!
//! create, list, show, delete, rename 명령어 구현

use super::helpers::{
    create_domain_dir, create_domain_metadata, load_registry, remove_domain_dir, save_registry,
    validate_id,
};
use super::types::Domain;
use colored::Colorize;

/// 도메인 생성
pub fn handle_create(id: &str, description: &str) -> Result<(), String> {
    // ID 유효성 검사
    validate_id(id)?;

    // 레지스트리 로드
    let mut registry = load_registry()?;

    // 중복 확인
    if registry.contains(id) {
        return Err(format!("도메인이 이미 존재합니다: {}", id));
    }

    // 도메인 생성
    let domain = Domain::new(id, description);

    // 디렉토리 생성
    create_domain_dir(id)?;

    // 메타데이터 파일 생성
    create_domain_metadata(&domain)?;

    // 레지스트리에 추가
    registry.add(domain);
    save_registry(&registry)?;

    println!(
        "{} 도메인을 생성했습니다: {}",
        "Created".green().bold(),
        id.cyan()
    );
    println!("  {} {}", "Description:".dimmed(), description);
    println!(
        "  {} {}/",
        "Path:".dimmed(),
        super::helpers::domain_dir(id).display()
    );

    Ok(())
}

/// 도메인 목록
pub fn handle_list(verbose: bool, json: bool) -> Result<(), String> {
    let registry = load_registry()?;

    if json {
        let output = serde_json::to_string_pretty(&registry.domains)
            .map_err(|e| format!("JSON 변환 실패: {}", e))?;
        println!("{}", output);
        return Ok(());
    }

    if registry.is_empty() {
        println!("{} 등록된 도메인이 없습니다", "Info:".yellow());
        println!(
            "  {} gido domain create <id> -d \"설명\"",
            "Create:".dimmed()
        );
        return Ok(());
    }

    println!(
        "{} 도메인 목록 ({}개)",
        "Domains".cyan().bold(),
        registry.len()
    );
    println!();

    for domain in registry.list() {
        let spec_count = domain.specs.len();
        let dep_count = domain.dependencies.len();

        if verbose {
            println!("  {} {}", "■".cyan(), domain.id.bold());
            println!("    {} {}", "Description:".dimmed(), domain.description);
            println!("    {} {}개", "Specs:".dimmed(), spec_count);
            println!("    {} {}개", "Dependencies:".dimmed(), dep_count);
            if !domain.tags.is_empty() {
                println!("    {} {}", "Tags:".dimmed(), domain.tags.join(", "));
            }
            println!("    {} {}", "Updated:".dimmed(), domain.updated_at);
            println!();
        } else {
            let tags = if domain.tags.is_empty() {
                String::new()
            } else {
                format!(" [{}]", domain.tags.join(", ").dimmed())
            };
            println!(
                "  {} {:20} {:30} (specs: {}, deps: {}){}",
                "■".cyan(),
                domain.id.bold(),
                domain.description.dimmed(),
                spec_count,
                dep_count,
                tags
            );
        }
    }

    Ok(())
}

/// 도메인 상세 정보
pub fn handle_show(id: &str) -> Result<(), String> {
    let registry = load_registry()?;

    let domain = registry
        .get(id)
        .ok_or_else(|| format!("도메인을 찾을 수 없습니다: {}", id))?;

    println!("{} {}", "Domain".cyan().bold(), domain.id.bold());
    println!();
    println!("  {} {}", "Description:".dimmed(), domain.description);
    println!("  {} {}", "Path:".dimmed(), domain.path);
    println!("  {} {}", "Created:".dimmed(), domain.created_at);
    println!("  {} {}", "Updated:".dimmed(), domain.updated_at);

    if !domain.tags.is_empty() {
        println!("  {} {}", "Tags:".dimmed(), domain.tags.join(", "));
    }

    println!();
    println!("  {} ({}개)", "Specs".yellow(), domain.specs.len());
    if domain.specs.is_empty() {
        println!("    {}", "_연결된 스펙 없음_".dimmed());
    } else {
        for spec in &domain.specs {
            println!("    {} {}", "•".cyan(), spec);
        }
    }

    println!();
    println!(
        "  {} ({}개)",
        "Dependencies".yellow(),
        domain.dependencies.len()
    );
    if domain.dependencies.is_empty() {
        println!("    {}", "_의존성 없음_".dimmed());
    } else {
        for dep in &domain.dependencies {
            let desc = dep
                .description
                .as_ref()
                .map(|s| format!(" - {}", s.dimmed()))
                .unwrap_or_default();
            println!(
                "    {} {} `{}`{}",
                dep.dependency_type.icon().cyan(),
                dep.dependency_type.as_str(),
                dep.target.bold(),
                desc
            );
        }
    }

    Ok(())
}

/// 도메인 삭제
pub fn handle_delete(id: &str, force: bool) -> Result<(), String> {
    let mut registry = load_registry()?;

    let domain = registry
        .get(id)
        .ok_or_else(|| format!("도메인을 찾을 수 없습니다: {}", id))?;

    // 연결된 스펙이 있으면 경고
    if !domain.specs.is_empty() && !force {
        println!(
            "{} 도메인에 {}개의 스펙이 연결되어 있습니다:",
            "Warning:".yellow(),
            domain.specs.len()
        );
        for spec in &domain.specs {
            println!("    {} {}", "•".yellow(), spec);
        }
        println!();
        println!(
            "  {} --force 옵션으로 강제 삭제할 수 있습니다",
            "Hint:".dimmed()
        );
        return Err("연결된 스펙이 있어 삭제할 수 없습니다".to_string());
    }

    // 다른 도메인이 이 도메인에 의존하는지 확인
    let dependents: Vec<_> = registry
        .list()
        .iter()
        .filter(|d| d.id != id && d.dependencies.iter().any(|dep| dep.target == id))
        .map(|d| d.id.clone())
        .collect();

    if !dependents.is_empty() && !force {
        println!(
            "{} 다음 도메인이 이 도메인에 의존합니다:",
            "Warning:".yellow()
        );
        for dep_id in &dependents {
            println!("    {} {}", "•".yellow(), dep_id);
        }
        println!();
        println!(
            "  {} --force 옵션으로 강제 삭제할 수 있습니다",
            "Hint:".dimmed()
        );
        return Err("다른 도메인이 의존하고 있어 삭제할 수 없습니다".to_string());
    }

    // 디렉토리 삭제
    remove_domain_dir(id)?;

    // 레지스트리에서 제거
    registry.remove(id);
    save_registry(&registry)?;

    println!("{} 도메인을 삭제했습니다: {}", "Deleted".red().bold(), id);

    Ok(())
}

/// 도메인 이름 변경
pub fn handle_rename(old_id: &str, new_id: &str) -> Result<(), String> {
    // 새 ID 유효성 검사
    validate_id(new_id)?;

    let mut registry = load_registry()?;

    // 기존 도메인 확인
    if !registry.contains(old_id) {
        return Err(format!("도메인을 찾을 수 없습니다: {}", old_id));
    }

    // 새 ID 중복 확인
    if registry.contains(new_id) {
        return Err(format!("도메인이 이미 존재합니다: {}", new_id));
    }

    // 도메인 가져오기
    let mut domain = registry
        .remove(old_id)
        .ok_or_else(|| format!("도메인을 찾을 수 없습니다: {}", old_id))?;

    // ID와 경로 업데이트
    domain.id = new_id.to_string();
    domain.path = super::helpers::domain_dir(new_id)
        .to_string_lossy()
        .to_string();
    domain.updated_at = chrono::Utc::now().to_rfc3339();

    // 디렉토리 이름 변경
    let old_dir = super::helpers::domain_dir(old_id);
    let new_dir = super::helpers::domain_dir(new_id);
    if old_dir.exists() {
        std::fs::rename(&old_dir, &new_dir)
            .map_err(|e| format!("디렉토리 이름 변경 실패: {}", e))?;
    } else {
        super::helpers::create_domain_dir(new_id)?;
    }

    // 메타데이터 업데이트
    create_domain_metadata(&domain)?;

    // 다른 도메인의 의존성 업데이트
    for other_domain in registry.domains.values_mut() {
        for dep in &mut other_domain.dependencies {
            if dep.target == old_id {
                dep.target = new_id.to_string();
            }
        }
    }

    // 레지스트리에 추가
    registry.add(domain);
    save_registry(&registry)?;

    println!(
        "{} 도메인 이름을 변경했습니다: {} → {}",
        "Renamed".green().bold(),
        old_id.dimmed(),
        new_id.cyan()
    );

    Ok(())
}
