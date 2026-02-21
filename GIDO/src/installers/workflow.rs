//! 워크플로우 설치 모듈
//! GIDO 코어 설치

use colored::Colorize;
use std::fs;
use std::path::Path;

use crate::utils::{find_gido_core_source, merge_dir_recursive};

/// 설치 가능 여부 체크 (깨진 심볼릭 링크 포함)
fn can_install(dst: &Path) -> bool {
    !dst.exists() && !dst.is_symlink()
}

/// GIDO 코어 (스펙 중심 개발) 설치
/// .claude 디렉토리에는 symlink로 연결
pub fn install_gido_core(
    _source: &Path,
    gido_target: &Path,
    claude_target: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let _gido_core_source = find_gido_core_source()?;

    // specs 디렉토리 생성 (GIDO 스펙 저장 위치: .gido/specs/)
    let specs_dir = gido_target.join("specs");
    if !specs_dir.exists() && !specs_dir.is_symlink() {
        fs::create_dir_all(&specs_dir)?;
        println!("  {} .gido/specs 디렉토리 생성", "✓".green());
    }

    // .claude/commands/gido → .gido/plugins/gido/commands (symlink)
    let commands_dst = claude_target.join("commands").join("gido");
    if can_install(&commands_dst) {
        // 부모 디렉토리 생성
        if let Some(parent) = commands_dst.parent() {
            fs::create_dir_all(parent)?;
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink("../../.gido/plugins/gido/commands", &commands_dst)?;
            println!(
                "  {} commands/gido → .gido/plugins/gido/commands",
                "✓".green()
            );
        }

        #[cfg(windows)]
        {
            use std::os::windows::fs::symlink_dir;
            let target = gido_target.join("plugins").join("gido").join("commands");
            if target.exists() {
                symlink_dir(&target, &commands_dst)?;
                println!(
                    "  {} commands/gido → .gido/plugins/gido/commands",
                    "✓".green()
                );
            }
        }
    }

    // .claude/skills/gido → .gido/plugins/gido/skills (symlink)
    let skills_dst = claude_target.join("skills").join("gido");
    if can_install(&skills_dst) {
        if let Some(parent) = skills_dst.parent() {
            fs::create_dir_all(parent)?;
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink("../../.gido/plugins/gido/skills", &skills_dst)?;
            println!("  {} skills/gido → .gido/plugins/gido/skills", "✓".green());
        }

        #[cfg(windows)]
        {
            use std::os::windows::fs::symlink_dir;
            let target = gido_target.join("plugins").join("gido").join("skills");
            if target.exists() {
                symlink_dir(&target, &skills_dst)?;
                println!("  {} skills/gido → .gido/plugins/gido/skills", "✓".green());
            }
        }
    }

    // .claude/agents/gido → .gido/plugins/gido/agents (symlink)
    let agents_dst = claude_target.join("agents").join("gido");
    if can_install(&agents_dst) {
        if let Some(parent) = agents_dst.parent() {
            fs::create_dir_all(parent)?;
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink("../../.gido/plugins/gido/agents", &agents_dst)?;
            println!("  {} agents/gido → .gido/plugins/gido/agents", "✓".green());
        }

        #[cfg(windows)]
        {
            use std::os::windows::fs::symlink_dir;
            let target = gido_target.join("plugins").join("gido").join("agents");
            if target.exists() {
                symlink_dir(&target, &agents_dst)?;
                println!("  {} agents/gido → .gido/plugins/gido/agents", "✓".green());
            }
        }
    }

    // .claude/rules/gido → .gido/plugins/gido/rules (symlink)
    let rules_dst = claude_target.join("rules").join("gido");
    if can_install(&rules_dst) {
        if let Some(parent) = rules_dst.parent() {
            fs::create_dir_all(parent)?;
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink("../../.gido/plugins/gido/rules", &rules_dst)?;
            println!("  {} rules/gido → .gido/plugins/gido/rules", "✓".green());
        }

        #[cfg(windows)]
        {
            use std::os::windows::fs::symlink_dir;
            let target = gido_target.join("plugins").join("gido").join("rules");
            if target.exists() {
                symlink_dir(&target, &rules_dst)?;
                println!("  {} rules/gido → .gido/plugins/gido/rules", "✓".green());
            }
        }
    }

    // templates는 .gido에 병합
    let templates_src = gido_target.join("plugins").join("gido").join("templates");
    if templates_src.exists() {
        let templates_dst = gido_target.join("templates");
        let added = merge_dir_recursive(&templates_src, &templates_dst)?;
        if added > 0 {
            println!("  {} GIDO 템플릿 (+{}개 추가)", "✓".green(), added);
        } else {
            println!("  {} GIDO 템플릿 (최신)", "✓".green());
        }
    }

    Ok(())
}
