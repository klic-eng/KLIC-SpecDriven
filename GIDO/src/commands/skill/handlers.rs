//! 스킬 핸들러 함수 (설치 제외)

use std::fs;
use std::path::{Path, PathBuf};

use super::types::SkillEntry;
use super::registry::SkillRegistry;
use super::helpers::{CORE_COMMANDS, find_install_script, scan_skill_commands, extract_skill_description};

/// 스킬 추가
pub fn handle_add(name: &str, path: &str, description: Option<String>, enable: bool) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       ➕ 스킬 추가");
    println!("═══════════════════════════════════════════════");
    println!();

    // 경로 검증
    if !Path::new(path).exists() {
        println!("  ⚠️  경고: 지정된 경로가 존재하지 않습니다.");
        println!("     경로: {}", path);
        println!();
    }

    let mut registry = SkillRegistry::load();

    let entry = SkillEntry {
        path: path.to_string(),
        enabled: enable,
        installed: false,
        install_location: None,
        description: description.unwrap_or_else(|| format!("{} 스킬", name)),
        skill_type: "workflow".to_string(),
        commands: scan_skill_commands(path),
        install_script: find_install_script(path),
    };

    registry.add(name, entry)?;

    println!("  ✅ 스킬 추가 완료: {}", name);
    println!("     경로: {}", path);
    println!("     상태: {}", if enable { "활성화" } else { "비활성화" });
    println!();
    println!("  💡 활성화: gido skill enable {}", name);
    println!("  💡 실행: gido skill run {}:<command>", name);
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 삭제
pub fn handle_remove(name: &str, force: bool) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       ➖ 스킬 삭제");
    println!("═══════════════════════════════════════════════");
    println!();

    let mut registry = SkillRegistry::load();

    // 존재 확인
    if registry.get(name).is_none() {
        println!("  ❌ 존재하지 않는 스킬: {}", name);
        println!();
        println!("  💡 등록된 스킬 확인: gido skill list");
        println!();
        println!("═══════════════════════════════════════════════");
        return Err(format!("스킬을 찾을 수 없습니다: {}", name));
    }

    if !force {
        println!("  ⚠️  정말 삭제하시겠습니까? (--force 옵션 필요)");
        println!("     스킬: {}", name);
        println!();
        println!("  💡 강제 삭제: gido skill remove {} --force", name);
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    let removed = registry.remove(name)?;

    println!("  ✅ 스킬 삭제 완료: {}", name);
    println!("     경로: {}", removed.path);
    println!();
    println!("  ℹ️  파일 시스템의 실제 파일은 삭제되지 않았습니다.");
    println!("     수동 삭제: rm -rf {}", removed.path);
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 활성화
pub fn handle_enable(name: &str) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       ✅ 스킬 활성화");
    println!("═══════════════════════════════════════════════");
    println!();

    let mut registry = SkillRegistry::load();
    registry.enable(name)?;

    println!("  ✅ 스킬 활성화: {}", name);
    println!();
    println!("  💡 실행: gido skill run {}:<command>", name);
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 비활성화
pub fn handle_disable(name: &str) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       ⬜ 스킬 비활성화");
    println!("═══════════════════════════════════════════════");
    println!();

    let mut registry = SkillRegistry::load();
    registry.disable(name)?;

    println!("  ⬜ 스킬 비활성화: {}", name);
    println!();
    println!("  💡 재활성화: gido skill enable {}", name);
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 실행 (안내)
pub fn handle_run(command: &str, args: Vec<String>) -> Result<(), String> {
    // skill:command 형식 파싱
    let parts: Vec<&str> = command.splitn(2, ':').collect();
    let skill_name = parts[0];
    let cmd = if parts.len() > 1 { parts[1] } else { "" };

    println!();
    println!("═══════════════════════════════════════════════");
    println!("       🚀 GIDO Skill Router");
    println!("═══════════════════════════════════════════════");
    println!();

    // 코어 명령어 처리
    if skill_name == "core" {
        return route_to_core(cmd, &args);
    }

    let registry = SkillRegistry::load();

    // 스킬 존재 확인
    let skill = match registry.get(skill_name) {
        Some(s) => s,
        None => {
            println!("  ❌ 등록되지 않은 스킬: {}", skill_name);
            println!();
            println!("  💡 스킬 추가: gido skill add {} --path <경로>", skill_name);
            println!("  💡 등록된 스킬: gido skill list");
            println!();
            println!("═══════════════════════════════════════════════");
            return Err(format!("스킬을 찾을 수 없습니다: {}", skill_name));
        }
    };

    // 활성화 확인
    if !skill.enabled {
        println!("  ⚠️  비활성화된 스킬: {}", skill_name);
        println!("     GIDO 기본 TDD 워크플로우로 처리됩니다.");
        println!();
        println!("  💡 활성화: gido skill enable {}", skill_name);
        println!();
        return route_to_core(cmd, &args);
    }

    // 스킬 정보 표시
    println!("  📍 스킬: {} ({})", skill_name, skill.description);
    println!("  📍 경로: {}", skill.path);
    println!();

    // SKILL.md 파일 확인
    let skill_md_path = PathBuf::from(&skill.path).join("SKILL.md");
    let has_skill_md = skill_md_path.exists();

    if cmd.is_empty() {
        // 명령어가 없으면 사용 가능한 명령어 목록 표시
        println!("  📋 사용 가능한 명령어:");
        if skill.commands.is_empty() {
            println!("     (명령어 정보 없음)");
        } else {
            for c in &skill.commands {
                println!("     └─ /{}", c);
            }
        }
        println!();
        println!("  💡 명령어 실행: gido skill run {}:<command>", skill_name);
    } else {
        // 명령어가 있으면 Claude Code 실행 안내
        let args_str = if args.is_empty() {
            String::new()
        } else {
            format!(" {}", args.join(" "))
        };

        println!("  ┌─────────────────────────────────────────────┐");
        println!("  │  💡 Claude Code에서 실행하세요:             │");
        println!("  │                                             │");
        println!("  │    /{}:{}{}",
            skill_name, cmd, args_str);
        println!("  │                                             │");
        println!("  │  또는 자연어로:                             │");
        println!("  │                                             │");
        println!("  │    \"{}:{} 실행해줘\"",
            skill_name, cmd);
        println!("  │                                             │");
        println!("  └─────────────────────────────────────────────┘");
        println!();

        // SKILL.md 안내
        if has_skill_md {
            println!("  📄 스킬 문서: {}", skill_md_path.display());
        }
    }

    println!();
    println!("  ℹ️  스킬은 Claude Code 마크다운 파일 (SKILL.md)로 정의됩니다.");
    println!("     CLI에서는 실행할 수 없으며, Claude Code가 해석하여 실행합니다.");
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 코어 명령어 라우팅
pub fn route_to_core(cmd: &str, args: &[String]) -> Result<(), String> {
    if cmd.is_empty() {
        println!("  📋 Core 명령어:");
        println!();
        for (name, desc) in CORE_COMMANDS {
            println!("     {:10} - {}", name, desc);
        }
    } else {
        let found = CORE_COMMANDS.iter().find(|(name, _)| *name == cmd);
        match found {
            Some((name, desc)) => {
                println!("  ➜ gido {} 실행", name);
                println!("     {}", desc);
                if !args.is_empty() {
                    println!("     인자: {:?}", args);
                }
                println!();
                println!("  💡 직접 실행: gido {} {}", name, args.join(" "));
            }
            None => {
                println!("  ❌ 알 수 없는 core 명령: {}", cmd);
                println!();
                println!("  💡 사용 가능한 명령: gido skill run core");
            }
        }
    }

    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 목록
pub fn handle_list(enabled_only: bool, json: bool) -> Result<(), String> {
    let registry = SkillRegistry::load();

    if json {
        let output = serde_json::to_string_pretty(&registry)
            .map_err(|e| format!("JSON 변환 실패: {}", e))?;
        println!("{}", output);
        return Ok(());
    }

    println!();
    println!("═══════════════════════════════════════════════");
    println!("       📋 GIDO Skill Registry");
    println!("═══════════════════════════════════════════════");
    println!();

    // 코어 표시
    if !enabled_only {
        println!("  ✅ core (내장)");
        println!("     └─ GIDO 코어 (spec, plan, amen, gap, reverse, ...)");
        println!();
    }

    // 등록된 스킬
    let mut count = 0;
    for (name, entry) in &registry.skills {
        if enabled_only && !entry.enabled {
            continue;
        }

        let status = if entry.enabled { "✅" } else { "⬜" };
        println!("  {} {}", status, name);
        println!("     └─ {}", entry.description);
        println!("     └─ 경로: {}", entry.path);
        println!();
        count += 1;
    }

    if count == 0 && !enabled_only {
        println!("  (등록된 스킬 없음)");
        println!();
        println!("  💡 기본 스킬 초기화: gido skill init");
        println!("  💡 스킬 추가: gido skill add <name> --path <path>");
        println!();
    }

    println!("═══════════════════════════════════════════════");
    println!("  총 {} 스킬 (활성화: {})",
        registry.skills.len(),
        registry.enabled_skills().len()
    );
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 정보
pub fn handle_info(name: &str) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       ℹ️  스킬 정보");
    println!("═══════════════════════════════════════════════");
    println!();

    if name == "core" {
        println!("  📍 이름: core (내장)");
        println!("  📍 상태: ✅ 항상 활성화");
        println!("  📍 설명: GIDO 코어 명령어");
        println!();
        println!("  📋 명령어:");
        for (cmd, desc) in CORE_COMMANDS {
            println!("     {:10} - {}", cmd, desc);
        }
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    let registry = SkillRegistry::load();

    match registry.get(name) {
        Some(entry) => {
            let status = if entry.enabled { "✅ 활성화" } else { "⬜ 비활성화" };
            println!("  📍 이름: {}", name);
            println!("  📍 상태: {}", status);
            println!("  📍 설명: {}", entry.description);
            println!("  📍 경로: {}", entry.path);
            println!("  📍 타입: {}", entry.skill_type);

            // 경로 존재 확인
            let path_exists = Path::new(&entry.path).exists();
            println!("  📍 경로 존재: {}", if path_exists { "✅" } else { "❌" });

            if !entry.commands.is_empty() {
                println!();
                println!("  📋 명령어:");
                for cmd in &entry.commands {
                    println!("     └─ {}", cmd);
                }
            }
        }
        None => {
            println!("  ❌ 등록되지 않은 스킬: {}", name);
            println!();
            println!("  💡 스킬 추가: gido skill add {} --path <경로>", name);
        }
    }

    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 진단
pub fn handle_doctor() -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       🩺 GIDO Skill Router 진단");
    println!("═══════════════════════════════════════════════");
    println!();

    let registry = SkillRegistry::load();
    let registry_path = SkillRegistry::registry_path();

    // 레지스트리 파일 확인
    println!("  📁 레지스트리:");
    let exists = registry_path.exists();
    let status = if exists { "✅" } else { "❌" };
    println!("     {} {}", status, registry_path.display());
    println!();

    // 스킬 상태
    println!("  📦 등록된 스킬: {} 개", registry.skills.len());
    println!("  ✅ 활성화된 스킬: {} 개", registry.enabled_skills().len());
    println!();

    // 각 스킬 상태 상세 검사
    let mut issues: Vec<String> = Vec::new();

    if !registry.skills.is_empty() {
        println!("  📋 스킬 상태 상세:");
        println!();

        for (name, entry) in &registry.skills {
            let enabled_icon = if entry.enabled { "✅" } else { "⬜" };
            println!("  {} {} ({})", enabled_icon, name, entry.skill_type);

            // 경로 존재 확인
            let path = Path::new(&entry.path);
            let path_exists = path.exists();
            let path_icon = if path_exists { "✅" } else { "❌" };
            println!("     {} 경로: {}", path_icon, entry.path);

            if !path_exists {
                issues.push(format!("{}: 경로가 존재하지 않음", name));
            }

            // SKILL.md 확인
            if path_exists {
                let skill_md = path.join("SKILL.md");
                let skill_md_exists = skill_md.exists();
                let skill_md_icon = if skill_md_exists { "✅" } else { "⚠️" };
                println!("     {} SKILL.md: {}",
                    skill_md_icon,
                    if skill_md_exists { "존재" } else { "없음" }
                );

                if !skill_md_exists {
                    issues.push(format!("{}: SKILL.md 파일 없음", name));
                }

                // commands/ 디렉토리 확인
                let commands_dir = path.join("commands");
                if commands_dir.exists() {
                    let cmd_count = fs::read_dir(&commands_dir)
                        .map(|entries| entries.filter_map(|e| e.ok()).count())
                        .unwrap_or(0);
                    println!("     📂 commands/: {} 개", cmd_count);
                }
            }

            // 명령어 수
            if !entry.commands.is_empty() {
                println!("     📋 등록된 명령어: {} 개", entry.commands.len());
            }

            println!();
        }
    }

    // 미등록 서브모듈 탐지
    println!("  🔍 미등록 서브모듈 탐색:");
    let workflow_submod = crate::gido_paths::submodules_dir().join("workflow");
    let submodule_dirs = [
        workflow_submod.clone(),
        workflow_submod,
    ];

    let mut unregistered = Vec::new();
    for dir in submodule_dirs {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let path = entry.path().to_string_lossy().to_string();

                    // 이미 등록된 스킬인지 확인
                    let is_registered = registry.skills.values().any(|e| e.path == path);
                    if !is_registered {
                        unregistered.push((name, path));
                    }
                }
            }
        }
    }

    if unregistered.is_empty() {
        println!("     (미등록 서브모듈 없음)");
    } else {
        for (name, path) in &unregistered {
            println!("     ⚠️ {} → {}", name, path);
        }
        println!();
        println!("  💡 미등록 스킬 추가:");
        for (name, path) in &unregistered {
            // 이름 간소화 (get-shit-done → gsd 등)
            let short_name = match name.as_str() {
                "get-shit-done" => "gsd",
                "everything-claude-code" => "ecc",
                "moai-adk" => "moai",
                "superpowers" => "sp",
                _ => name.as_str(),
            };
            println!("     gido skill add {} --path {}", short_name, path);
        }
    }
    println!();

    // 문제점 요약
    if !issues.is_empty() {
        println!("  ⚠️ 발견된 문제:");
        for issue in &issues {
            println!("     └─ {}", issue);
        }
        println!();
    }

    // 권장 조치
    if !exists {
        println!("  💡 레지스트리 초기화: gido skill init");
    }
    if !unregistered.is_empty() {
        println!("  💡 모든 서브모듈 자동 등록: gido skill init --force");
    }

    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 레지스트리 초기화
pub fn handle_init(force: bool) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       🔧 스킬 레지스트리 초기화");
    println!("═══════════════════════════════════════════════");
    println!();

    let registry_path = SkillRegistry::registry_path();

    if registry_path.exists() && !force {
        println!("  ⚠️  레지스트리가 이미 존재합니다.");
        println!("     경로: {}", registry_path.display());
        println!();
        println!("  💡 덮어쓰기: gido skill init --force");
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    let mut registry = SkillRegistry::default();
    registry.init_default();
    registry.save()?;

    println!("  ✅ 레지스트리 초기화 완료");
    println!("     경로: {}", registry_path.display());
    println!();
    println!("  📋 등록된 스킬:");
    for (name, entry) in &registry.skills {
        println!("     └─ {} ({})", name, entry.description);
    }
    println!();
    println!("  💡 스킬 활성화: gido skill enable <name>");
    println!("  💡 스킬 추가: gido skill add <name> --path <path>");
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 서브모듈 자동 탐색
pub fn handle_scan(register: bool, enable: bool) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       🔍 서브모듈 자동 탐색");
    println!("═══════════════════════════════════════════════");
    println!();

    let mut registry = SkillRegistry::load();

    // 탐색 대상 디렉토리
    let submod_base = crate::gido_paths::submodules_dir();
    let scan_dirs = [
        submod_base.join("workflow"),
        submod_base.join("tools"),
        submod_base.join("integrations"),
        submod_base.join("workflow"),
        submod_base.join("tools"),
    ];

    let mut discovered: Vec<(String, String, String, bool)> = Vec::new(); // (name, path, desc, has_skill_md)

    for dir in scan_dirs {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    continue;
                }

                let dir_name = entry.file_name().to_string_lossy().to_string();
                let path = entry.path().to_string_lossy().to_string();

                // 이미 등록된 스킬인지 확인
                let is_registered = registry.skills.values().any(|e| e.path == path);
                if is_registered {
                    continue;
                }

                // 간소화된 이름 생성
                let short_name = match dir_name.as_str() {
                    "get-shit-done" => "gsd".to_string(),
                    "everything-claude-code" => "ecc".to_string(),
                    "moai-adk" => "moai".to_string(),
                    "superpowers" => "sp".to_string(),
                    "agent-browser" => "browser".to_string(),
                    _ => dir_name.replace('-', "_"),
                };

                // SKILL.md 존재 확인
                let skill_md_path = entry.path().join("SKILL.md");
                let has_skill_md = skill_md_path.exists();

                // 설명 추출 (SKILL.md 또는 README.md에서)
                let description = extract_skill_description(&entry.path());

                discovered.push((short_name, path, description, has_skill_md));
            }
        }
    }

    if discovered.is_empty() {
        println!("  ✅ 모든 서브모듈이 이미 등록되어 있습니다.");
        println!();
        println!("  💡 현재 등록된 스킬: gido skill list");
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    println!("  📦 발견된 미등록 서브모듈: {} 개", discovered.len());
    println!();

    for (name, path, desc, has_skill_md) in &discovered {
        let skill_md_icon = if *has_skill_md { "📄" } else { "⚠️" };
        println!("  {} {} ", skill_md_icon, name);
        println!("     └─ 경로: {}", path);
        println!("     └─ 설명: {}", desc);
        if !*has_skill_md {
            println!("     └─ SKILL.md: 없음 (Claude Code에서 실행 불가)");
        }
        println!();
    }

    if register {
        println!("  📝 등록 중...");
        println!();

        let mut registered_count = 0;
        for (name, path, desc, _) in &discovered {
            // 이미 같은 이름이 있는지 확인
            if registry.skills.contains_key(name) {
                println!("     ⚠️ {} 건너뜀 (이름 중복)", name);
                continue;
            }

            let entry = SkillEntry {
                path: path.clone(),
                enabled: enable,
                installed: false,
                install_location: None,
                description: desc.clone(),
                skill_type: "workflow".to_string(),
                commands: scan_skill_commands(path),
                install_script: find_install_script(path),
            };

            registry.skills.insert(name.clone(), entry);
            registered_count += 1;

            let status = if enable { "활성화" } else { "비활성화" };
            println!("     ✅ {} 등록됨 ({})", name, status);
        }

        if registered_count > 0 {
            registry.save()?;
            println!();
            println!("  ✅ {} 개 스킬 등록 완료", registered_count);
        }
    } else {
        println!("  💡 발견된 스킬 등록하기:");
        println!("     gido skill scan --register");
        println!();
        println!("  💡 등록 후 활성화:");
        println!("     gido skill scan --register --enable");
    }

    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}
