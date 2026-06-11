//! 스펙 목록 및 상태 조회

use super::helpers::{get_specs_base_dir, list_available_templates, safe_spec_dir_path};
use colored::Colorize;
use regex::Regex;
use std::fs;

/// 스펙 목록 조회
pub fn handle_list(verbose: bool, filter: Option<&str>) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📚 스펙(기도) 목록".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let specs_dir = get_specs_base_dir();
    if !specs_dir.exists() {
        println!("\n  {} 스펙 디렉토리가 없습니다.", "⚠".yellow());
        println!(
            "  {} 로 새 스펙을 생성하세요.",
            "gido spec new <name>".cyan()
        );
        return Ok(());
    }

    // 사용 가능한 템플릿 안내
    let templates = list_available_templates();
    if !templates.is_empty() {
        println!(
            "\n  {} 참고용 템플릿: {}",
            "📋".dimmed(),
            templates.join(", ").dimmed()
        );
    }

    // 재귀적으로 스펙 수집 (서브폴더 포함)
    let mut specs: Vec<(std::path::PathBuf, String)> = Vec::new();
    collect_specs_recursive(&specs_dir, &specs_dir, &mut specs);

    if specs.is_empty() {
        println!("\n  {} 등록된 스펙이 없습니다.", "⚠".yellow());
        return Ok(());
    }

    println!("\n  총 {} 개 스펙\n", specs.len().to_string().cyan());

    // Filter specs if filter is provided
    let filtered_specs: Vec<_> = if let Some(keyword) = filter {
        specs
            .into_iter()
            .filter(|(_, name)| name.to_lowercase().contains(&keyword.to_lowercase()))
            .collect()
    } else {
        specs
    };

    if filtered_specs.is_empty() {
        if let Some(filter) = filter {
            println!("  {} '{}' 검색 결과 없음", "⚠".yellow(), filter);
            return Ok(());
        }
    }

    for (path, name) in &filtered_specs {
        let req_path = path.join("requirements.md");
        let has_req = req_path.exists();
        let has_design = path.join("design.md").exists();
        let has_tasks = path.join("tasks.md").exists();

        let status_icon = if has_req && has_design && has_tasks {
            "✅".green()
        } else if has_req {
            "📝".yellow()
        } else {
            "❌".red()
        };

        println!("  {} {}", status_icon, name.bold());

        if verbose {
            // 상태 읽기
            if has_req {
                if let Ok(content) = fs::read_to_string(&req_path) {
                    // frontmatter에서 status 추출
                    let status = content
                        .lines()
                        .find(|l| l.starts_with("status:"))
                        .and_then(|l| l.split(':').nth(1))
                        .map(|s| s.trim())
                        .unwrap_or("unknown");
                    println!("      상태: {}", status);

                    // 요구사항 수 카운트 (YAML frontmatter 우선)
                    let (must_count, should_count, may_count) =
                        count_requirements_from_yaml(&content);
                    let req_count = must_count + should_count + may_count;
                    println!(
                        "      요구사항: {} 건 (MUST: {}, SHOULD: {}, MAY: {})",
                        req_count, must_count, should_count, may_count
                    );
                }
            }
            println!(
                "      파일: {} {} {}",
                if has_req {
                    "requirements.md".dimmed()
                } else {
                    "".dimmed()
                },
                if has_design {
                    "design.md".dimmed()
                } else {
                    "".dimmed()
                },
                if has_tasks {
                    "tasks.md".dimmed()
                } else {
                    "".dimmed()
                }
            );
        }
    }

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    Ok(())
}

/// 스펙 상태 조회
pub fn handle_status(name: &str) -> Result<(), String> {
    let base_dir = get_specs_base_dir();
    let spec_dir = safe_spec_dir_path(&base_dir, name)?;

    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", name));
    }

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", format!("       📜 스펙 상태: {}", name).cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let req_path = spec_dir.join("requirements.md");
    let design_path = spec_dir.join("design.md");
    let tasks_path = spec_dir.join("tasks.md");

    // 파일 상태
    println!("\n  {}", "파일 상태:".yellow());
    println!(
        "    {} requirements.md",
        if req_path.exists() { "✅" } else { "❌" }
    );
    println!(
        "    {} design.md",
        if design_path.exists() { "✅" } else { "❌" }
    );
    println!(
        "    {} tasks.md",
        if tasks_path.exists() { "✅" } else { "❌" }
    );

    // 요구사항 분석
    if req_path.exists() {
        let content = fs::read_to_string(&req_path).map_err(|e| e.to_string())?;

        let (must_count, should_count, may_count) = count_requirements_from_yaml(&content);
        let total = must_count + should_count + may_count;

        println!("\n  {}", "요구사항 분석:".yellow());
        println!("    총 요구사항: {} 건", total);
        println!("    🟢 MUST/SHALL: {} 건", must_count);
        println!("    🔵 SHOULD: {} 건", should_count);
        println!("    🟡 MAY: {} 건", may_count);
    }

    // 태스크 진행률
    if tasks_path.exists() {
        let content = fs::read_to_string(&tasks_path).map_err(|e| e.to_string())?;

        let total_tasks = content.matches("- [ ]").count() + content.matches("- [x]").count();
        let completed_tasks = content.matches("- [x]").count();
        let progress = if total_tasks > 0 {
            completed_tasks * 100 / total_tasks
        } else {
            0
        };

        println!("\n  {}", "태스크 진행:".yellow());
        println!(
            "    진행률: {}% ({}/{})",
            progress, completed_tasks, total_tasks
        );

        // 프로그레스 바
        let bar_width = 30;
        let filled = (progress * bar_width / 100) as usize;
        let empty = bar_width - filled;
        let bar = format!("[{}{}]", "█".repeat(filled), "░".repeat(empty));
        println!(
            "    {}",
            if progress >= 80 {
                bar.green()
            } else if progress >= 50 {
                bar.yellow()
            } else {
                bar.red()
            }
        );
    }

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    Ok(())
}

/// YAML frontmatter에서 요구사항 수 카운트 (MUST, SHOULD, MAY)
fn count_requirements_from_yaml(content: &str) -> (usize, usize, usize) {
    let mut must_count = 0;
    let mut should_count = 0;
    let mut may_count = 0;

    // YAML frontmatter에서 priority: MUST/SHOULD/MAY 패턴 찾기
    // 패턴: priority: MUST, priority: SHOULD, priority: MAY
    if let Ok(re) = Regex::new(r"priority:\s*(MUST|SHALL|SHOULD|MAY)") {
        for cap in re.captures_iter(content) {
            if let Some(priority) = cap.get(1) {
                match priority.as_str() {
                    "MUST" | "SHALL" => must_count += 1,
                    "SHOULD" => should_count += 1,
                    "MAY" => may_count += 1,
                    _ => {}
                }
            }
        }
    }

    // YAML 파싱 실패 시 fallback: 본문에서 이모지 패턴 카운트
    if must_count == 0 && should_count == 0 && may_count == 0 {
        // 🟢 **[G-SFR-xxx]** MVP ... MUST
        must_count = content.matches("🟢").count() + content.matches("✅").count();
        should_count = content.matches("🔵").count();
        may_count = content.matches("🟡").count();
    }

    (must_count, should_count, may_count)
}

/// 재귀적으로 서브폴더에서 스펙 검색 (requirements.md가 있는 디렉토리를 스펙으로 인식)
fn collect_specs_recursive(
    base_dir: &std::path::Path,
    current_dir: &std::path::Path,
    specs: &mut Vec<(std::path::PathBuf, String)>,
) {
    if let Ok(entries) = fs::read_dir(current_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let req_path = path.join("requirements.md");

                if req_path.exists() {
                    // requirements.md가 있으면 스펙으로 인식
                    // name은 base_dir 기준 상대 경로 (예: edu-homepage-platform/phase-1-auth)
                    let name = path
                        .strip_prefix(base_dir)
                        .map(|p| p.to_string_lossy().to_string().replace('\\', "/"))
                        .unwrap_or_else(|_| entry.file_name().to_string_lossy().to_string());

                    specs.push((path.clone(), name));
                }

                // 서브폴더도 계속 탐색
                collect_specs_recursive(base_dir, &path, specs);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_requirements_must_and_shall() {
        let content = r#"
priority: MUST
priority: MUST
priority: SHALL
"#;
        let (must, should, may) = count_requirements_from_yaml(content);
        assert_eq!(must, 3); // MUST와 SHALL 모두 must로 카운트
        assert_eq!(should, 0);
        assert_eq!(may, 0);
    }

    #[test]
    fn test_count_requirements_should() {
        let content = "priority: SHOULD\npriority: SHOULD";
        let (must, should, may) = count_requirements_from_yaml(content);
        assert_eq!(must, 0);
        assert_eq!(should, 2);
        assert_eq!(may, 0);
    }

    #[test]
    fn test_count_requirements_may() {
        let content = "priority: MAY";
        let (must, should, may) = count_requirements_from_yaml(content);
        assert_eq!(must, 0);
        assert_eq!(should, 0);
        assert_eq!(may, 1);
    }

    #[test]
    fn test_count_requirements_emoji_fallback() {
        // YAML 패턴이 없으면 이모지로 fallback
        let content = "🟢 REQ-001\n🟢 REQ-002\n🔵 REQ-003\n🟡 REQ-004";
        let (must, should, may) = count_requirements_from_yaml(content);
        assert_eq!(must, 2); // 🟢
        assert_eq!(should, 1); // 🔵
        assert_eq!(may, 1); // 🟡
    }

    #[test]
    fn test_count_requirements_empty() {
        let content = "일반 텍스트입니다. 요구사항이 없습니다.";
        let (must, should, may) = count_requirements_from_yaml(content);
        assert_eq!(must + should + may, 0);
    }
}
