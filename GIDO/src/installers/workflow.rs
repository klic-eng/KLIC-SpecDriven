//! 워크플로우 설치 모듈
//! ECC, GSD, Superpowers, MoAI 등 워크플로우 설치

use colored::Colorize;
use std::fs;
use std::path::Path;

use crate::utils::{copy_dir_recursive, find_gido_core_source};

/// 설치 가능 여부 체크 (깨진 심볼릭 링크 포함)
fn can_install(dst: &Path) -> bool {
    !dst.exists() && !dst.is_symlink()
}

/// Layer 0: everything-claude-code 기반 설치 (ecc/ 네임스페이스)
pub fn install_ecc(source: &Path, claude_target: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let ecc_source = source.join("sub-modules").join("workflow").join("everything-claude-code");

    if !ecc_source.exists() {
        return Err("everything-claude-code를 찾을 수 없습니다.".into());
    }

    // agents → agents/ecc/ (네임스페이스)
    let agents_src = ecc_source.join("agents");
    let agents_dst = claude_target.join("agents").join("ecc");

    if agents_src.exists() && can_install(&agents_dst) {
        copy_dir_recursive(&agents_src, &agents_dst)?;
        println!("  {} ECC 에이전트 → agents/ecc/", "✓".green());
    }

    // rules는 프로젝트 공통이므로 직접 복사 (네임스페이스 없음)
    let rules_src = ecc_source.join("rules");
    let rules_dst = claude_target.join("rules");

    if rules_src.exists() && can_install(&rules_dst) {
        copy_dir_recursive(&rules_src, &rules_dst)?;
        println!("  {} ECC 규칙 → rules/ (공통)", "✓".green());
    }

    // skills → skills/ecc/ (네임스페이스)
    let skills_src = ecc_source.join("skills");
    let skills_dst = claude_target.join("skills").join("ecc");

    if skills_src.exists() && can_install(&skills_dst) {
        copy_dir_recursive(&skills_src, &skills_dst)?;
        println!("  {} ECC 스킬 → skills/ecc/", "✓".green());
    }

    // commands → _internal/ecc (위임용)
    let commands_src = ecc_source.join("commands");
    let commands_dst = claude_target.join("commands").join("_internal").join("ecc");

    if commands_src.exists() && can_install(&commands_dst) {
        fs::create_dir_all(commands_dst.parent().unwrap())?;
        copy_dir_recursive(&commands_src, &commands_dst)?;
        println!("  {} ECC 커맨드 → _internal/ecc/ (위임용)", "✓".green());
    }

    // hooks → hooks/ecc/
    let hooks_src = ecc_source.join("hooks");
    let hooks_dst = claude_target.join("hooks").join("ecc");

    if hooks_src.exists() && can_install(&hooks_dst) {
        copy_dir_recursive(&hooks_src, &hooks_dst)?;
        println!("  {} ECC 훅 → hooks/ecc/", "✓".green());
    }

    Ok(())
}

/// GIDO 코어 (스펙 중심 개발) 설치
pub fn install_gido_core(_source: &Path, gido_target: &Path, claude_target: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let gido_core_source = find_gido_core_source()?;

    // .specs 디렉토리 생성 (GIDO 스펙 저장 위치)
    let specs_dir = gido_target.parent().unwrap().join(".specs");
    if !specs_dir.exists() && !specs_dir.is_symlink() {
        fs::create_dir_all(&specs_dir)?;
        println!("  {} .specs 디렉토리 생성", "✓".green());
    }

    // commands 복사
    let commands_src = gido_core_source.join("commands");
    if commands_src.exists() {
        let commands_dst = claude_target.join("commands").join("gido");
        if can_install(&commands_dst) {
            copy_dir_recursive(&commands_src, &commands_dst)?;
            println!("  {} GIDO 커맨드 - /gido:*", "✓".green());
        }
    }

    // templates 복사
    let templates_src = gido_core_source.join("templates");
    if templates_src.exists() {
        let templates_dst = gido_target.join("templates");
        if can_install(&templates_dst) {
            copy_dir_recursive(&templates_src, &templates_dst)?;
            println!("  {} GIDO 템플릿", "✓".green());
        }
    }

    // schemas 복사
    let schemas_src = gido_core_source.join("schemas");
    if schemas_src.exists() {
        let schemas_dst = gido_target.join("schemas");
        if can_install(&schemas_dst) {
            copy_dir_recursive(&schemas_src, &schemas_dst)?;
            println!("  {} GIDO 스키마", "✓".green());
        }
    }

    Ok(())
}

/// GSD (get-shit-done) 설치 (gsd/ 네임스페이스, prefix 제거)
pub fn install_gsd(source: &Path, _gido_target: &Path, claude_target: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let gsd_source = source.join("sub-modules").join("workflow").join("get-shit-done");

    if !gsd_source.exists() {
        println!("  {} GSD 소스를 찾을 수 없습니다", "⊘".yellow());
        return Ok(());
    }

    // agents → agents/gsd/ (gsd- prefix 제거)
    let agents_src = gsd_source.join("agents");
    let agents_dst = claude_target.join("agents").join("gsd");

    if agents_src.exists() && can_install(&agents_dst) {
        fs::create_dir_all(&agents_dst)?;
        let mut count = 0;
        for entry in fs::read_dir(&agents_src)? {
            let entry = entry?;
            let src_path = entry.path();
            if src_path.is_file() {
                let file_name = entry.file_name().to_string_lossy().to_string();
                let new_name = file_name.strip_prefix("gsd-").unwrap_or(&file_name);
                let dst_path = agents_dst.join(new_name);
                if can_install(&dst_path) {
                    fs::copy(&src_path, &dst_path)?;
                    count += 1;
                }
            }
        }
        println!("  {} GSD 에이전트 ({}개) → agents/gsd/", "✓".green(), count);
    }

    // commands/gsd → commands/_internal/gsd (위임용)
    let commands_src = gsd_source.join("commands").join("gsd");
    let commands_dst = claude_target.join("commands").join("_internal").join("gsd");

    if commands_src.exists() && can_install(&commands_dst) {
        fs::create_dir_all(commands_dst.parent().unwrap())?;
        copy_dir_recursive(&commands_src, &commands_dst)?;
        println!("  {} GSD 커맨드 → _internal/gsd/ (위임용)", "✓".green());
    }

    // hooks → hooks/gsd/
    let hooks_src = gsd_source.join("hooks");
    let hooks_dst = claude_target.join("hooks").join("gsd");

    if hooks_src.exists() && can_install(&hooks_dst) {
        copy_dir_recursive(&hooks_src, &hooks_dst)?;
        println!("  {} GSD 훅 → hooks/gsd/", "✓".green());
    }

    Ok(())
}

/// Superpowers 설치 (sp/ 네임스페이스)
pub fn install_superpowers(source: &Path, _gido_target: &Path, claude_target: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let sp_source = source.join("sub-modules").join("workflow").join("superpowers");

    if !sp_source.exists() {
        println!("  {} Superpowers 소스를 찾을 수 없습니다", "⊘".yellow());
        return Ok(());
    }

    // agents → agents/sp/
    let agents_src = sp_source.join("agents");
    let agents_dst = claude_target.join("agents").join("sp");

    if agents_src.exists() && can_install(&agents_dst) {
        copy_dir_recursive(&agents_src, &agents_dst)?;
        println!("  {} Superpowers 에이전트 → agents/sp/", "✓".green());
    }

    // skills → skills/sp/
    let skills_src = sp_source.join("skills");
    let skills_dst = claude_target.join("skills").join("sp");

    if skills_src.exists() && can_install(&skills_dst) {
        copy_dir_recursive(&skills_src, &skills_dst)?;
        println!("  {} Superpowers 스킬 (14개) → skills/sp/", "✓".green());
    }

    // commands → commands/_internal/sp/ (내부용)
    let commands_src = sp_source.join("commands");
    let commands_dst = claude_target.join("commands").join("_internal").join("sp");

    if commands_src.exists() && can_install(&commands_dst) {
        fs::create_dir_all(commands_dst.parent().unwrap())?;
        copy_dir_recursive(&commands_src, &commands_dst)?;
        println!("  {} Superpowers 커맨드 → _internal/sp/ (위임용)", "✓".green());
    }

    // hooks → hooks/sp/
    let hooks_src = sp_source.join("hooks");
    let hooks_dst = claude_target.join("hooks").join("sp");

    if hooks_src.exists() && can_install(&hooks_dst) {
        copy_dir_recursive(&hooks_src, &hooks_dst)?;
        println!("  {} Superpowers 훅 → hooks/sp/", "✓".green());
    }

    Ok(())
}

/// MoAI-ADK 설치
pub fn install_moai(source: &Path, gido_target: &Path, claude_target: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let moai_source = source.join("sub-modules").join("workflow").join("moai-adk");

    if !moai_source.exists() {
        println!("  {} MoAI-ADK 소스를 찾을 수 없습니다", "⊘".yellow());
        return Ok(());
    }

    // .moai 디렉토리 구조 생성
    let moai_dir = gido_target.parent().unwrap().join(".moai");
    if !moai_dir.exists() && !moai_dir.is_symlink() {
        fs::create_dir_all(&moai_dir)?;
        fs::create_dir_all(moai_dir.join("specs"))?;
        fs::create_dir_all(moai_dir.join("config"))?;
        println!("  {} .moai 디렉토리 구조 생성", "✓".green());
    }

    // agents → agents/moai/
    let agents_src = moai_source.join(".claude").join("agents").join("moai");
    let agents_dst = claude_target.join("agents").join("moai");

    if agents_src.exists() && can_install(&agents_dst) {
        copy_dir_recursive(&agents_src, &agents_dst)?;
        println!("  {} MoAI 에이전트 (19개) → agents/moai/", "✓".green());
    }

    // commands/moai → commands/_internal/moai (위임용)
    let commands_src = moai_source.join(".claude").join("commands").join("moai");
    let commands_dst = claude_target.join("commands").join("_internal").join("moai");

    if commands_src.exists() && can_install(&commands_dst) {
        fs::create_dir_all(commands_dst.parent().unwrap())?;
        copy_dir_recursive(&commands_src, &commands_dst)?;
        println!("  {} MoAI 커맨드 (9개) → _internal/moai/ (위임용)", "✓".green());
    }

    // hooks → hooks/moai/
    let hooks_src = moai_source.join(".claude").join("hooks").join("moai");
    let hooks_dst = claude_target.join("hooks").join("moai");

    if hooks_src.exists() && can_install(&hooks_dst) {
        copy_dir_recursive(&hooks_src, &hooks_dst)?;
        println!("  {} MoAI 훅 → hooks/moai/", "✓".green());
    }

    Ok(())
}
