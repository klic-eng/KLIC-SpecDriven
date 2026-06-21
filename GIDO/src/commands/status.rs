//! 프로젝트 상태 명령어
//!
//! GIDO 프로젝트의 전체 상태를 확인합니다.

use colored::Colorize;
use std::fs;
use std::path::PathBuf;

/// 프로젝트 상태 핸들러
pub fn handle_status() -> Result<(), String> {
    // Skill tip for detailed status
    eprintln!(
        "\n{}",
        "TIP: For detailed status, use Skill instead:".yellow()
    );
    eprintln!("     {}\n", "/gido:project:status".cyan());

    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📊 GIDO 프로젝트 상태".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // 1. GIDO 설정 확인
    check_gido_setup()?;

    // 2. 스펙 상태 확인
    check_specs_status()?;

    // 3. 워크플로우 상태 확인
    check_workflow_status()?;

    // 4. 다음 단계 제안
    suggest_next_steps()?;

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    Ok(())
}

/// GIDO 설정 확인
fn check_gido_setup() -> Result<(), String> {
    println!("\n  {}", "📁 GIDO 설정".yellow().bold());

    let gido = crate::gido_paths::gido_dir();
    let specs = crate::gido_paths::specs_dir();
    let claude = PathBuf::from(".claude");

    // .gido 확인
    let has_gido = if gido.exists() {
        println!("    {} .gido/ (프로젝트 설정)", "✅".green());
        true
    } else {
        println!("    {} GIDO 설정 없음", "❌".red());
        println!("      → {} 로 초기화하세요", "gido init".cyan());
        false
    };

    // .gido/specs 확인
    if specs.exists() {
        let spec_count = fs::read_dir(&specs)
            .map(|entries| {
                entries
                    .filter(|e| e.as_ref().map(|e| e.path().is_dir()).unwrap_or(false))
                    .count()
            })
            .unwrap_or(0);
        println!("    {} .gido/specs/ ({} 스펙)", "✅".green(), spec_count);
    } else {
        println!("    {} .gido/specs/ (스펙 없음)", "⚪".dimmed());
    }

    // .claude 확인
    if claude.exists() {
        let commands_dir = claude.join("commands");
        let cmd_count = if commands_dir.exists() {
            fs::read_dir(&commands_dir)
                .map(|entries| entries.filter(|e| e.is_ok()).count())
                .unwrap_or(0)
        } else {
            0
        };
        println!("    {} .claude/ ({} 커맨드)", "✅".green(), cmd_count);
    } else {
        println!("    {} .claude/ (Claude Code 연동 없음)", "⚪".dimmed());
    }

    // preferences.toml 확인 (config/ 디렉토리 또는 레거시)
    let prefs_config = crate::gido_paths::config_dir().join("preferences.toml");
    let prefs_legacy = crate::gido_paths::gido_dir().join("preferences.toml");
    if prefs_config.exists() || prefs_legacy.exists() {
        println!("    {} preferences.toml", "✅".green());
    }

    // constitution.toml 확인
    if crate::gido_paths::constitution_toml().exists() {
        println!("    {} constitution.toml", "✅".green());
    }

    if !has_gido {
        return Err("GIDO 프로젝트가 아닙니다.".to_string());
    }

    Ok(())
}

/// 스펙 상태 확인
fn check_specs_status() -> Result<(), String> {
    println!("\n  {}", "📜 스펙(기도) 상태".yellow().bold());

    let specs_dir = crate::gido_paths::specs_dir();
    if !specs_dir.exists() {
        println!("    {} 등록된 스펙 없음", "⚪".dimmed());
        println!("      → {} 로 새 스펙 생성", "gido spec new <name>".cyan());
        return Ok(());
    }

    let specs: Vec<_> = fs::read_dir(&specs_dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .collect();

    if specs.is_empty() {
        println!("    {} 등록된 스펙 없음", "⚪".dimmed());
        return Ok(());
    }

    let mut draft_count = 0;
    let mut active_count = 0;
    let mut completed_count = 0;

    for entry in &specs {
        let path = entry.path();
        let req_path = path.join("requirements.md");

        if req_path.exists() {
            if let Ok(content) = fs::read_to_string(&req_path) {
                let status = content
                    .lines()
                    .find(|l| l.starts_with("status:"))
                    .and_then(|l| l.split(':').nth(1))
                    .map(|s| s.trim())
                    .unwrap_or("draft");

                match status {
                    "draft" => draft_count += 1,
                    "active" | "in_progress" => active_count += 1,
                    "completed" | "done" => completed_count += 1,
                    _ => draft_count += 1,
                }
            }
        }
    }

    let total = specs.len();
    println!("    총 {} 개 스펙:", total.to_string().cyan());
    println!("      {} Draft: {} 개", "📝".dimmed(), draft_count);
    println!("      {} Active: {} 개", "🔄".yellow(), active_count);
    println!("      {} Completed: {} 개", "✅".green(), completed_count);

    // 최근 스펙 5개 표시
    println!("\n    {}", "최근 스펙:".dimmed());
    for (i, entry) in specs.iter().take(5).enumerate() {
        let path = entry.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        let tasks_path = path.join("tasks.md");

        // 진행률 계산
        let progress = if tasks_path.exists() {
            if let Ok(content) = fs::read_to_string(&tasks_path) {
                let total = content.matches("- [ ]").count() + content.matches("- [x]").count();
                let done = content.matches("- [x]").count();
                (done * 100).checked_div(total).unwrap_or(0)
            } else {
                0
            }
        } else {
            0
        };

        let status_icon = if progress >= 100 {
            "✅"
        } else if progress > 0 {
            "🔄"
        } else {
            "📝"
        };

        println!("      {}. {} {} ({}%)", i + 1, status_icon, name, progress);
    }

    Ok(())
}

/// 워크플로우 상태 확인
fn check_workflow_status() -> Result<(), String> {
    println!("\n  {}", "⚙️ 워크플로우".yellow().bold());

    // preferences.toml에서 워크플로우 설정 읽기
    let prefs_paths = [
        crate::gido_paths::config_dir().join("preferences.toml"),
        crate::gido_paths::gido_dir().join("preferences.toml"), // 레거시
    ];

    let mut workflow_found = false;

    for prefs_path in &prefs_paths {
        if prefs_path.exists() {
            if let Ok(content) = fs::read_to_string(prefs_path) {
                // 간단한 TOML 파싱
                let delegation = content
                    .lines()
                    .find(|l| l.trim().starts_with("delegation"))
                    .and_then(|l| l.split('=').nth(1))
                    .map(|v| v.trim() == "true")
                    .unwrap_or(true);

                let gsd = content
                    .lines()
                    .find(|l| l.trim().starts_with("gsd"))
                    .and_then(|l| l.split('=').nth(1))
                    .map(|v| v.trim() == "true")
                    .unwrap_or(false);

                let superpowers = content
                    .lines()
                    .find(|l| l.trim().starts_with("superpowers"))
                    .and_then(|l| l.split('=').nth(1))
                    .map(|v| v.trim() == "true")
                    .unwrap_or(false);

                let moai = content
                    .lines()
                    .find(|l| l.trim().starts_with("moai"))
                    .and_then(|l| l.split('=').nth(1))
                    .map(|v| v.trim() == "true")
                    .unwrap_or(false);

                println!(
                    "    위임: {}",
                    if delegation {
                        "활성화".green()
                    } else {
                        "비활성화".dimmed()
                    }
                );
                println!("    {} GSD (빠른 반복)", if gsd { "✅" } else { "⚪" });
                println!(
                    "    {} Superpowers (서브에이전트)",
                    if superpowers { "✅" } else { "⚪" }
                );
                println!("    {} MoAI (완전 자동화)", if moai { "✅" } else { "⚪" });

                workflow_found = true;
                break;
            }
        }
    }

    if !workflow_found {
        println!("    {} GIDO 기본 TDD 워크플로우 사용", "✅".green());
    }

    // 서브모듈 상태 확인
    let submodules_base = crate::gido_paths::submodules_dir().join("workflow");
    let submodule_entries = [
        ("get-shit-done", "GSD"),
        ("superpowers", "Superpowers"),
        ("moai-adk", "MoAI"),
        ("everything-claude-code", "ECC"),
    ];

    let mut installed_count = 0;
    for (name, _label) in &submodule_entries {
        if submodules_base.join(name).exists() {
            installed_count += 1;
        }
    }

    if installed_count > 0 {
        println!("\n    설치된 서브모듈: {}/4", installed_count);
    }

    Ok(())
}

/// 다음 단계 제안
fn suggest_next_steps() -> Result<(), String> {
    println!("\n  {}", "💡 다음 단계".yellow().bold());

    let specs_dir = crate::gido_paths::specs_dir();
    let has_specs = specs_dir.exists()
        && fs::read_dir(&specs_dir)
            .map(|mut entries| entries.next().is_some())
            .unwrap_or(false);

    if !has_specs {
        println!("    1. {} - 새 스펙 생성", "gido spec new <name>".cyan());
    } else {
        // 검증 안된 스펙 찾기
        let mut needs_validation = false;
        if let Ok(entries) = fs::read_dir(&specs_dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let req_path = entry.path().join("requirements.md");
                if req_path.exists() {
                    if let Ok(content) = fs::read_to_string(&req_path) {
                        let status = content
                            .lines()
                            .find(|l| l.starts_with("status:"))
                            .and_then(|l| l.split(':').nth(1))
                            .map(|s| s.trim())
                            .unwrap_or("draft");
                        if status == "draft" {
                            needs_validation = true;
                            break;
                        }
                    }
                }
            }
        }

        for (index, (command, description)) in
            next_step_commands(needs_validation).iter().enumerate()
        {
            println!("    {}. {} - {}", index + 1, command.cyan(), description);
        }
    }

    println!("    {} - 도움말", "gido help".cyan());

    Ok(())
}

fn next_step_commands(needs_validation: bool) -> Vec<(&'static str, &'static str)> {
    if needs_validation {
        vec![
            ("gido spec validate", "스펙 검증"),
            ("/gido:project:plan <spec>", "구현 계획 수립"),
        ]
    } else {
        vec![
            ("gido code create <spec>", "TDD 구현 시작"),
            ("gido spec new <name>", "새 스펙 생성"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::next_step_commands;

    #[test]
    fn next_step_commands_use_current_cli_surface() {
        let validation_commands: Vec<_> = next_step_commands(true)
            .into_iter()
            .map(|(command, _)| command)
            .collect();
        let implementation_commands: Vec<_> = next_step_commands(false)
            .into_iter()
            .map(|(command, _)| command)
            .collect();

        assert_eq!(
            validation_commands,
            vec!["gido spec validate", "/gido:project:plan <spec>"]
        );
        assert_eq!(
            implementation_commands,
            vec!["gido code create <spec>", "gido spec new <name>"]
        );
        assert!(!validation_commands.contains(&"gido plan"));
        assert!(!implementation_commands.contains(&"gido amen"));
    }
}
