//! 스킬 설치/제거 함수

use std::fs;
use std::path::{Path, PathBuf};

use super::helpers::safe_skill_child_path;
use super::registry::SkillRegistry;

/// 스킬 설치 (순수 Rust 구현 - Node.js/npm 의존성 없음)
pub fn handle_install(
    name: &str,
    global: bool,
    local: bool,
    link: bool,
    copy: bool,
    dir: Option<String>,
    agent: Option<String>,
) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       📦 스킬 설치 (GIDO Native)");
    println!("═══════════════════════════════════════════════");
    println!();

    let mut registry = SkillRegistry::load();

    // 스킬 존재 확인
    let entry = match registry.get(name) {
        Some(e) => e.clone(),
        None => {
            println!("  ❌ 등록되지 않은 스킬: {}", name);
            println!();
            println!("  💡 먼저 스킬을 등록하세요:");
            println!("     gido skill add {} --path <경로>", name);
            println!();
            println!("═══════════════════════════════════════════════");
            return Err(format!("스킬을 찾을 수 없습니다: {}", name));
        }
    };

    // 이미 설치됨
    if entry.installed {
        println!("  ⚠️  이미 설치된 스킬: {}", name);
        if let Some(loc) = &entry.install_location {
            println!("     설치 위치: {}", loc);
        }
        println!();
        println!(
            "  💡 재설치: gido skill uninstall {} && gido skill install {}",
            name, name
        );
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    // 설치 위치 결정
    let is_global = global || !local;
    let location = if is_global { "global" } else { "local" };

    // 사용자 정의 디렉토리 또는 기본 위치
    let target_dir = if let Some(custom_dir) = dir {
        PathBuf::from(custom_dir)
    } else if is_global {
        dirs::home_dir()
            .map(|h| h.join(".claude"))
            .unwrap_or_else(|| PathBuf::from(".claude"))
    } else {
        PathBuf::from(".claude")
    };

    // 설치 방법 결정 (symlink가 우선순위, copy는 명시적일 때만)
    let use_symlink = link || !copy;
    let install_method = if use_symlink { "symlink" } else { "copy" };

    println!("  📍 스킬: {} ({})", name, entry.description);
    println!("  📍 소스: {}", entry.path);
    println!("  📍 대상: {}", target_dir.display());
    println!(
        "  📍 방법: {}",
        if use_symlink {
            "symlink (심볼릭 링크)"
        } else {
            "copy (복사)"
        }
    );
    if let Some(ref a) = agent {
        println!("  📍 에이전트: {}", a);
    }
    println!();

    let src = Path::new(&entry.path);

    // Symlink 모드: skills/에 심볼릭 링크 생성 (추천 방식)
    if use_symlink {
        let skills_dest = target_dir.join("skills");
        fs::create_dir_all(&skills_dest)
            .map_err(|e| format!("skills/ 디렉토리 생성 실패: {}", e))?;

        let link_path = safe_skill_child_path(&skills_dest, name)?;

        // 기존 링크/디렉토리 제거
        if link_path.exists() || link_path.is_symlink() {
            fs::remove_file(&link_path).ok();
            fs::remove_dir_all(&link_path).ok();
        }

        // 심볼릭 링크 생성
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(src, &link_path)
                .map_err(|e| format!("심볼릭 링크 생성 실� {}: {}", link_path.display(), e))?;
        }
        #[cfg(not(unix))]
        {
            // Windows: junction 또는 directory symlink
            std::os::windows::fs::symlink_dir(src, &link_path).map_err(|e| {
                format!(
                    "디렉토리 심볼릭 링크 생성 실패 {}: {}",
                    link_path.display(),
                    e
                )
            })?;
        }

        println!("  ✅ skills/{} → {}", name, src.display());
        println!();
        println!("  💡 Symlink 모드: 원본 스킬 업데이트 시 자동 반영됩니다");
    } else {
        // Copy 모드: 기존 복사 로직 수행
        // 경로 치환용 prefix
        let path_prefix = if is_global {
            "~/.claude/"
        } else {
            "./.claude/"
        };

        // 1. commands/ 복사
        let commands_src = src.join("commands");
        if commands_src.exists() {
            let commands_dest = safe_skill_child_path(&target_dir.join("commands"), name)?;
            copy_dir_with_path_replacement(&commands_src, &commands_dest, path_prefix)?;
            println!("  ✅ commands/{} 설치됨", name);
        }

        // 2. 스킬 루트 디렉토리 복사 (get-shit-done/, superpowers/ 등)
        // 일부 스킬은 루트에 추가 디렉토리를 가짐
        let alt_root_name = entry.path.rsplit('/').next().unwrap_or(name);
        let skill_root_names = [name, alt_root_name];
        for root_name in skill_root_names {
            let skill_root_src = src.join(root_name);
            if skill_root_src.exists() && skill_root_src.is_dir() {
                let skill_root_dest = safe_skill_child_path(&target_dir, root_name)?;
                copy_dir_with_path_replacement(&skill_root_src, &skill_root_dest, path_prefix)?;
                println!("  ✅ {} 설치됨", root_name);
                break;
            }
        }

        // 3. agents/ 복사 (스킬별 prefix로 기존 파일 보존)
        let agents_src = src.join("agents");
        if agents_src.exists() {
            let agents_dest = target_dir.join("agents");
            fs::create_dir_all(&agents_dest).ok();

            // 기존 스킬 에이전트 제거 (name- prefix)
            if let Ok(entries) = fs::read_dir(&agents_dest) {
                for entry in entries.flatten() {
                    let file_name = entry.file_name().to_string_lossy().to_string();
                    if file_name.starts_with(&format!("{}-", name)) && file_name.ends_with(".md") {
                        fs::remove_file(entry.path()).ok();
                    }
                }
            }

            // 새 에이전트 복사
            if let Ok(entries) = fs::read_dir(&agents_src) {
                for entry in entries.flatten() {
                    if entry.file_name().to_string_lossy().ends_with(".md") {
                        let src_file = entry.path();
                        let dest_file = agents_dest.join(entry.file_name());
                        copy_file_with_path_replacement(&src_file, &dest_file, path_prefix)?;
                    }
                }
            }
            println!("  ✅ agents/ 설치됨");
        }

        // 4. hooks/ 복사 (번들된 JS 또는 sh 파일)
        let hooks_src = src.join("hooks");
        let hooks_dist_src = src.join("hooks").join("dist"); // 번들된 훅
        let hooks_to_copy = if hooks_dist_src.exists() {
            &hooks_dist_src
        } else {
            &hooks_src
        };

        if hooks_to_copy.exists() {
            let hooks_dest = target_dir.join("hooks");
            fs::create_dir_all(&hooks_dest).ok();

            if let Ok(entries) = fs::read_dir(hooks_to_copy) {
                for entry in entries.flatten() {
                    let file_name = entry.file_name().to_string_lossy().to_string();
                    // 스킬 관련 훅만 복사
                    if file_name.starts_with(name) || file_name.starts_with(&format!("{}-", name)) {
                        let src_file = entry.path();
                        if src_file.is_file() {
                            let dest_file = hooks_dest.join(&file_name);
                            fs::copy(&src_file, &dest_file)
                                .map_err(|e| format!("훅 복사 실패: {}", e))?;
                        }
                    }
                }
            }
            println!("  ✅ hooks/ 설치됨");
        }

        // 5. settings.json 업데이트 (훅 등록)
        let settings_path = target_dir.join("settings.json");
        update_settings_json(&settings_path, name, &target_dir)?;
        println!("  ✅ settings.json 업데이트됨");
    }

    // 레지스트리 업데이트 (공통)
    if let Some(skill) = registry.skills.get_mut(name) {
        skill.installed = true;
        skill.install_location = Some(location.to_string());
        skill.install_method = Some(install_method.to_string());
        skill.target_agent = agent;
        skill.enabled = true;
    }
    registry.save()?;

    println!();
    println!("  ✅ 스킬 설치 완료: {}", name);
    println!("     위치: {} ({})", target_dir.display(), location);
    println!("     방법: {}", install_method);
    println!();
    println!("  💡 Claude Code에서 사용:");
    println!("     /{}:help", name);
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 디렉토리 복사 (경로 치환 포함)
fn copy_dir_with_path_replacement(
    src: &Path,
    dest: &Path,
    path_prefix: &str,
) -> Result<(), String> {
    // 기존 디렉토리 제거 후 재생성
    if dest.exists() {
        fs::remove_dir_all(dest).ok();
    }
    fs::create_dir_all(dest).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    let entries = fs::read_dir(src).map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    for entry in entries.flatten() {
        let src_path = entry.path();
        let dest_path = dest.join(entry.file_name());

        if src_path.is_dir() {
            copy_dir_with_path_replacement(&src_path, &dest_path, path_prefix)?;
        } else {
            copy_file_with_path_replacement(&src_path, &dest_path, path_prefix)?;
        }
    }

    Ok(())
}

/// 파일 복사 (마크다운 파일은 경로 치환)
fn copy_file_with_path_replacement(
    src: &Path,
    dest: &Path,
    path_prefix: &str,
) -> Result<(), String> {
    if src.extension().and_then(|e| e.to_str()) == Some("md") {
        // 마크다운 파일: 경로 치환
        let content = fs::read_to_string(src).map_err(|e| format!("파일 읽기 실패: {}", e))?;
        let replaced = content.replace("~/.claude/", path_prefix);
        fs::write(dest, replaced).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
    } else {
        // 그 외 파일: 직접 복사
        fs::copy(src, dest).map_err(|e| format!("파일 복사 실패: {}", e))?;
    }
    Ok(())
}

/// settings.json 업데이트 (훅 등록)
fn update_settings_json(
    settings_path: &Path,
    skill_name: &str,
    claude_dir: &Path,
) -> Result<(), String> {
    let mut settings: serde_json::Value = if settings_path.exists() {
        let content = fs::read_to_string(settings_path)
            .map_err(|e| format!("settings.json 읽기 실패: {}", e))?;
        serde_json::from_str(&content).unwrap_or(serde_json::json!({}))
    } else {
        serde_json::json!({})
    };

    // hooks 섹션 초기화
    if settings.get("hooks").is_none() {
        settings["hooks"] = serde_json::json!({});
    }

    // SessionStart 훅 배열 초기화
    if settings["hooks"].get("SessionStart").is_none() {
        settings["hooks"]["SessionStart"] = serde_json::json!([]);
    }

    // 스킬별 훅 등록 (중복 방지)
    let hook_patterns = [
        format!("{}-check-update", skill_name),
        format!("{}-statusline", skill_name),
    ];

    let hooks_dir = claude_dir.join("hooks");
    for pattern in hook_patterns {
        // 훅 파일 존재 확인
        let hook_js = safe_hook_file_path(&hooks_dir, &pattern, "js")?;
        let hook_sh = safe_hook_file_path(&hooks_dir, &pattern, "sh")?;

        let hook_command = if hook_js.exists() {
            Some(format!("node \"{}\"", hook_js.display()))
        } else if hook_sh.exists() {
            Some(format!("bash \"{}\"", hook_sh.display()))
        } else {
            None
        };

        if let Some(cmd) = hook_command {
            // 이미 등록되어 있는지 확인
            let session_start = settings["hooks"]["SessionStart"].as_array_mut();
            if let Some(arr) = session_start {
                let already_exists = arr.iter().any(|entry| {
                    entry
                        .get("hooks")
                        .and_then(|h| h.as_array())
                        .map(|hooks| {
                            hooks.iter().any(|h| {
                                h.get("command")
                                    .and_then(|c| c.as_str())
                                    .map(|c| c.contains(&pattern))
                                    .unwrap_or(false)
                            })
                        })
                        .unwrap_or(false)
                });

                if !already_exists {
                    arr.push(serde_json::json!({
                        "hooks": [{
                            "type": "command",
                            "command": cmd
                        }]
                    }));
                }
            }
        }
    }

    // 파일 저장
    let content =
        serde_json::to_string_pretty(&settings).map_err(|e| format!("JSON 직렬화 실패: {}", e))?;
    fs::write(settings_path, content + "\n")
        .map_err(|e| format!("settings.json 쓰기 실패: {}", e))?;

    Ok(())
}

fn safe_hook_file_path(
    hooks_dir: &Path,
    pattern: &str,
    extension: &str,
) -> Result<PathBuf, String> {
    if pattern.is_empty()
        || pattern == "."
        || pattern == ".."
        || pattern.contains('/')
        || pattern.contains('\\')
        || pattern.contains("..")
        || pattern.chars().any(char::is_control)
        || !matches!(extension, "js" | "sh")
    {
        return Err(format!(
            "유효하지 않은 훅 파일명입니다: {}.{}",
            pattern, extension
        ));
    }

    Ok(hooks_dir.join(format!("{}.{}", pattern, extension)))
}

/// 스킬 제거
pub fn handle_uninstall(name: &str, force: bool) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       🗑️  스킬 제거");
    println!("═══════════════════════════════════════════════");
    println!();

    let mut registry = SkillRegistry::load();

    // 스킬 존재 확인
    let entry = match registry.get(name) {
        Some(e) => e.clone(),
        None => {
            println!("  ❌ 등록되지 않은 스킬: {}", name);
            println!();
            println!("═══════════════════════════════════════════════");
            return Err(format!("스킬을 찾을 수 없습니다: {}", name));
        }
    };

    // 설치 안됨
    if !entry.installed {
        println!("  ⚠️  설치되지 않은 스킬: {}", name);
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    // 확인
    if !force {
        println!("  ⚠️  정말 제거하시겠습니까?");
        println!("     스킬: {}", name);
        if let Some(loc) = &entry.install_location {
            println!("     위치: {}", loc);
        }
        println!();
        println!("  💡 강제 제거: gido skill uninstall {} --force", name);
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    // 제거할 디렉토리 결정
    let target_dir = match entry.install_location.as_deref() {
        Some("global") => dirs::home_dir()
            .map(|h| h.join(".claude"))
            .unwrap_or_else(|| PathBuf::from(".claude")),
        _ => PathBuf::from(".claude"),
    };

    println!("  📍 스킬: {} ({})", name, entry.description);
    println!("  📍 위치: {}", target_dir.display());
    println!();

    // 스킬 관련 파일/디렉토리 제거
    let paths_to_remove = [
        safe_skill_child_path(&target_dir.join("commands"), name)?,
        safe_skill_child_path(&target_dir.join("skills"), name)?,
        safe_skill_child_path(&target_dir, name)?, // get-shit-done 같은 루트 디렉토리
    ];

    let mut removed = 0;
    for path in paths_to_remove {
        if path.exists() {
            match fs::remove_dir_all(&path) {
                Ok(()) => {
                    println!("  ✅ 제거됨: {}", path.display());
                    removed += 1;
                }
                Err(e) => {
                    println!("  ⚠️  제거 실패: {} ({})", path.display(), e);
                }
            }
        }
    }

    // agents에서 스킬 관련 파일 제거
    let agents_dir = target_dir.join("agents");
    if agents_dir.exists() {
        if let Ok(entries) = fs::read_dir(&agents_dir) {
            for entry in entries.flatten() {
                let file_name = entry.file_name().to_string_lossy().to_string();
                if file_name.starts_with(&format!("{}-", name))
                    || file_name.starts_with(&format!("{}_", name))
                {
                    if let Err(e) = fs::remove_file(entry.path()) {
                        println!("  ⚠️  에이전트 제거 실패: {} ({})", file_name, e);
                    } else {
                        println!("  ✅ 에이전트 제거됨: {}", file_name);
                        removed += 1;
                    }
                }
            }
        }
    }

    // 레지스트리 업데이트
    if let Some(skill) = registry.skills.get_mut(name) {
        skill.installed = false;
        skill.install_location = None;
        skill.install_method = None;
        skill.target_agent = None;
        skill.enabled = false;
    }
    registry.save()?;

    println!();
    if removed > 0 {
        println!("  ✅ 스킬 제거 완료: {} ({} 항목)", name, removed);
    } else {
        println!("  ⚠️  제거할 파일을 찾지 못했습니다.");
        println!("     수동으로 확인하세요: {}", target_dir.display());
    }
    println!();
    println!("  ℹ️  레지스트리에서 스킬은 유지됩니다.");
    println!("     완전 삭제: gido skill remove {} --force", name);
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_hook_file_path_rejects_path_like_patterns() {
        let hooks_dir = Path::new("/tmp/hooks");

        for pattern in [
            "",
            ".",
            "..",
            "../outside",
            "nested/hook",
            r"nested\hook",
            "a..b",
        ] {
            assert!(safe_hook_file_path(hooks_dir, pattern, "js").is_err());
            assert!(safe_hook_file_path(hooks_dir, pattern, "sh").is_err());
        }
        assert!(safe_hook_file_path(hooks_dir, "skill-hook", "py").is_err());
    }

    #[test]
    fn safe_hook_file_path_accepts_js_and_sh_hooks() {
        let hooks_dir = Path::new("/tmp/hooks");

        assert_eq!(
            safe_hook_file_path(hooks_dir, "skill-statusline", "js").expect("safe hook"),
            hooks_dir.join("skill-statusline.js")
        );
        assert_eq!(
            safe_hook_file_path(hooks_dir, "skill-statusline", "sh").expect("safe hook"),
            hooks_dir.join("skill-statusline.sh")
        );
    }
}
