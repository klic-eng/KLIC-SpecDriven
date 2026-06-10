//! Git 서브모듈 설치 모듈
//! gido init 시 .gido에 서브모듈 설치

use colored::Colorize;
use std::fs;
use std::path::Path;
use std::process::Command;

/// 서브모듈 정보
pub struct SubmoduleInfo {
    pub name: &'static str,
    pub category: &'static str,
    pub repo: &'static str,
    pub branch: &'static str,
}

/// 워크플로우 서브모듈 목록
pub const WORKFLOW_SUBMODULES: &[SubmoduleInfo] = &[
    SubmoduleInfo {
        name: "everything-claude-code",
        category: "workflow",
        repo: "https://github.com/affaan-m/everything-claude-code.git",
        branch: "main",
    },
    SubmoduleInfo {
        name: "get-shit-done",
        category: "workflow",
        repo: "https://github.com/glittercowboy/get-shit-done.git",
        branch: "main",
    },
    SubmoduleInfo {
        name: "superpowers",
        category: "workflow",
        repo: "https://github.com/obra/superpowers.git",
        branch: "main",
    },
    SubmoduleInfo {
        name: "moai-adk",
        category: "workflow",
        repo: "https://github.com/modu-ai/moai-adk.git",
        branch: "main",
    },
];

/// 도구 서브모듈 목록
pub const TOOLS_SUBMODULES: &[SubmoduleInfo] = &[
    SubmoduleInfo {
        name: "agent-browser",
        category: "tools",
        repo: "https://github.com/vercel-labs/agent-browser.git",
        branch: "main",
    },
    SubmoduleInfo {
        name: "agent-skills",
        category: "tools",
        repo: "https://github.com/vercel-labs/agent-skills.git",
        branch: "main",
    },
    SubmoduleInfo {
        name: "svelte-claude-skills",
        category: "tools",
        repo: "https://github.com/spences10/svelte-claude-skills.git",
        branch: "main",
    },
    SubmoduleInfo {
        name: "ui-ux-pro-max-skill",
        category: "tools",
        repo: "https://github.com/nextlevelbuilder/ui-ux-pro-max-skill.git",
        branch: "main",
    },
];

/// 전체 서브모듈 목록 (하위 호환)
pub const SUBMODULES: &[SubmoduleInfo] = &[
    // Workflow
    SubmoduleInfo {
        name: "everything-claude-code",
        category: "workflow",
        repo: "https://github.com/affaan-m/everything-claude-code.git",
        branch: "main",
    },
    SubmoduleInfo {
        name: "get-shit-done",
        category: "workflow",
        repo: "https://github.com/glittercowboy/get-shit-done.git",
        branch: "main",
    },
    SubmoduleInfo {
        name: "superpowers",
        category: "workflow",
        repo: "https://github.com/obra/superpowers.git",
        branch: "main",
    },
    SubmoduleInfo {
        name: "moai-adk",
        category: "workflow",
        repo: "https://github.com/modu-ai/moai-adk.git",
        branch: "main",
    },
    // Tools
    SubmoduleInfo {
        name: "agent-browser",
        category: "tools",
        repo: "https://github.com/vercel-labs/agent-browser.git",
        branch: "main",
    },
    SubmoduleInfo {
        name: "agent-skills",
        category: "tools",
        repo: "https://github.com/vercel-labs/agent-skills.git",
        branch: "main",
    },
    SubmoduleInfo {
        name: "svelte-claude-skills",
        category: "tools",
        repo: "https://github.com/spences10/svelte-claude-skills.git",
        branch: "main",
    },
    SubmoduleInfo {
        name: "ui-ux-pro-max-skill",
        category: "tools",
        repo: "https://github.com/nextlevelbuilder/ui-ux-pro-max-skill.git",
        branch: "main",
    },
];

fn should_try_master(status: std::io::Result<std::process::ExitStatus>) -> bool {
    status.map_or(true, |status| !status.success())
}

/// .gido 디렉토리 구조 생성 (프로젝트 로컬)
pub fn create_gido_dev_structure(target_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let gido_dev = target_dir.join(".gido");
    create_gido_dev_structure_at(&gido_dev)
}

/// 지정된 경로에 GIDO 디렉토리 구조 생성
pub fn create_gido_dev_structure_at(gido_dev: &Path) -> Result<(), Box<dyn std::error::Error>> {
    // 디렉토리 구조 생성
    let dirs = [
        "plugins/gido/commands",
        "plugins/gido/skills",
        "plugins/gido/agents",
        "plugins/gido/templates",
        "plugins/gido/rules",
        "plugins/gido/hooks",
        "specs",
        "config",
        "data",
        "artifacts",
    ];

    for dir in dirs {
        let path = gido_dev.join(dir);
        if !path.exists() {
            fs::create_dir_all(&path)?;
        }
    }

    // 프로젝트 용어사전 아티팩트 (없을 때만 생성)
    let artifacts_dir = gido_dev.join("artifacts");
    let glossary_path = artifacts_dir.join("glossary.md");
    if !glossary_path.exists() {
        let content = "---\n\
             name: glossary\n\
             type: glossary\n\
             consult_when: 스펙 작성, 코드 생성, 코드 리뷰, 브레인스토밍 시\n\
             ---\n\
             \n\
             # 용어사전\n\
             \n\
             ## 용어\n\
             \n\
             <!-- 용어 형식:\n\
             **용어명**:\n\
             정의.\n\
             _금지_: 혼란을 주는 동의어\n\
             -->\n\
             \n\
             ## 관계\n\
             \n\
             ## 혼란 기록\n";
        fs::write(&glossary_path, content)?;
    }

    println!("  {} .gido 디렉토리 구조 생성", "✓".green());
    Ok(())
}

/// 단일 서브모듈 설치 (git submodule add)
pub fn install_submodule(
    target_dir: &Path,
    info: &SubmoduleInfo,
) -> Result<(), Box<dyn std::error::Error>> {
    let submodule_path = format!(".gido/sub-modules/{}/{}", info.category, info.name);
    let full_path = target_dir.join(&submodule_path);

    // 이미 존재하면 스킵
    if full_path.exists() {
        println!("  {} {} (이미 존재)", "⊘".yellow(), info.name);
        return Ok(());
    }

    println!("  {} {} 설치 중...", "↓".cyan(), info.name);

    // git submodule add
    let status = Command::new("git")
        .current_dir(target_dir)
        .args([
            "submodule",
            "add",
            "--branch",
            info.branch,
            info.repo,
            &submodule_path,
        ])
        .status();

    match status {
        Ok(s) if s.success() => {
            println!("  {} {} 설치 완료", "✓".green(), info.name);
        }
        Ok(_) => {
            // submodule add 실패 시 git clone으로 폴백
            println!("  {} submodule 실패, clone으로 시도...", "⚠".yellow());
            clone_fallback(target_dir, info)?;
        }
        Err(e) => {
            println!("  {} {} 설치 실패: {}", "✗".red(), info.name, e);
            // clone으로 폴백
            clone_fallback(target_dir, info)?;
        }
    }

    Ok(())
}

/// git clone 폴백
fn clone_fallback(
    target_dir: &Path,
    info: &SubmoduleInfo,
) -> Result<(), Box<dyn std::error::Error>> {
    let submodule_path = target_dir
        .join(".gido/sub-modules")
        .join(info.category)
        .join(info.name);

    // placeholder repo인 경우 스킵
    if info.repo.contains("example/") {
        println!("  {} {} (placeholder repo - 스킵)", "⊘".yellow(), info.name);
        // 빈 디렉토리 생성
        std::fs::create_dir_all(&submodule_path)?;
        return Ok(());
    }

    let status = Command::new("git")
        .args([
            "clone",
            "--depth",
            "1",
            "--branch",
            info.branch,
            info.repo,
            &submodule_path.to_string_lossy(),
        ])
        .status()?;

    if status.success() {
        println!("  {} {} clone 완료", "✓".green(), info.name);
    } else {
        // 실패해도 빈 디렉토리 생성하고 계속 진행
        println!(
            "  {} {} clone 실패 (repo 확인 필요)",
            "⚠".yellow(),
            info.name
        );
        std::fs::create_dir_all(&submodule_path)?;
    }
    Ok(())
}

/// 워크플로우별 서브모듈 설치 (프로젝트 로컬)
pub fn install_workflow_submodules(
    target_dir: &Path,
    workflow: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    install_workflow_submodules_at(target_dir, workflow, true)
}

/// 지정된 경로에 워크플로우 서브모듈 설치
pub fn install_workflow_submodules_at(
    base_dir: &Path,
    workflow: &str,
    use_submodule: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let modules_to_install: Vec<&SubmoduleInfo> = match workflow {
        "spec" => {
            // GIDO 기본: ECC만 필수
            WORKFLOW_SUBMODULES
                .iter()
                .filter(|m| m.name == "everything-claude-code")
                .collect()
        }
        "quick" => {
            // GSD: ECC + GSD
            WORKFLOW_SUBMODULES
                .iter()
                .filter(|m| m.name == "everything-claude-code" || m.name == "get-shit-done")
                .collect()
        }
        "subagent" => {
            // Superpowers: ECC + Superpowers
            WORKFLOW_SUBMODULES
                .iter()
                .filter(|m| m.name == "everything-claude-code" || m.name == "superpowers")
                .collect()
        }
        "auto" => {
            // MoAI: ECC + MoAI
            WORKFLOW_SUBMODULES
                .iter()
                .filter(|m| m.name == "everything-claude-code" || m.name == "moai-adk")
                .collect()
        }
        "all" => {
            // 전체 워크플로우
            WORKFLOW_SUBMODULES.iter().collect()
        }
        _ => WORKFLOW_SUBMODULES
            .iter()
            .filter(|m| m.name == "everything-claude-code")
            .collect(),
    };

    for info in modules_to_install {
        if use_submodule {
            install_submodule(base_dir, info)?;
        } else {
            // 글로벌 설치: git clone 사용
            install_submodule_clone(base_dir, info)?;
        }
    }

    Ok(())
}

/// 도구 서브모듈 설치 (프로젝트 로컬)
pub fn install_tools_submodules(
    target_dir: &Path,
    tools: &[&str],
) -> Result<(), Box<dyn std::error::Error>> {
    install_tools_submodules_at(target_dir, tools, true)
}

/// 지정된 경로에 도구 서브모듈 설치
pub fn install_tools_submodules_at(
    base_dir: &Path,
    tools: &[&str],
    use_submodule: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let modules_to_install: Vec<&SubmoduleInfo> = if tools.is_empty() || tools.contains(&"all") {
        // 전체 도구 설치
        TOOLS_SUBMODULES.iter().collect()
    } else {
        // 선택된 도구만 설치
        TOOLS_SUBMODULES
            .iter()
            .filter(|m| tools.contains(&m.name))
            .collect()
    };

    if modules_to_install.is_empty() {
        println!("  {} 설치할 도구가 없습니다", "ℹ".blue());
        return Ok(());
    }

    for info in modules_to_install {
        if use_submodule {
            install_submodule(base_dir, info)?;
        } else {
            install_submodule_clone(base_dir, info)?;
        }
    }

    Ok(())
}

/// 사용 가능한 도구 목록 출력
pub fn list_available_tools() {
    println!("{}", "📦 사용 가능한 도구:".cyan().bold());
    println!();
    for info in TOOLS_SUBMODULES {
        println!("  {} {} - {}", "•".dimmed(), info.name.cyan(), info.repo);
    }
}

/// 서브모듈을 git clone으로 설치 (글로벌용)
fn install_submodule_clone(
    base_dir: &Path,
    info: &SubmoduleInfo,
) -> Result<(), Box<dyn std::error::Error>> {
    let submodule_path = base_dir
        .join("sub-modules")
        .join(info.category)
        .join(info.name);

    // 이미 존재하면 스킵
    if submodule_path.exists() {
        println!("  {} {} (이미 존재)", "⊘".yellow(), info.name);
        return Ok(());
    }

    println!("  {} {} 설치 중...", "↓".cyan(), info.name);

    // 부모 디렉토리 생성
    if let Some(parent) = submodule_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let status = Command::new("git")
        .args([
            "clone",
            "--depth",
            "1",
            "--branch",
            info.branch,
            info.repo,
            &submodule_path.to_string_lossy(),
        ])
        .status()?;

    if status.success() {
        println!("  {} {} 설치 완료", "✓".green(), info.name);
        Ok(())
    } else {
        println!(
            "  {} {} 설치 실패 (repo 확인 필요)",
            "⚠".yellow(),
            info.name
        );
        Ok(()) // 실패해도 계속 진행
    }
}

/// 서브모듈 업데이트
pub fn update_submodule(
    target_dir: &Path,
    category: &str,
    name: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let submodule_path = target_dir
        .join(".gido/sub-modules")
        .join(category)
        .join(name);

    if !submodule_path.exists() {
        return Err(format!("서브모듈을 찾을 수 없습니다: {}/{}", category, name).into());
    }

    println!("{}", format!("🔄 {} 업데이트 중...", name).cyan());

    // git pull
    let status = Command::new("git")
        .current_dir(&submodule_path)
        .args(["pull", "origin", "main"])
        .status();

    if should_try_master(status) {
        // main 실패 시 master 시도
        Command::new("git")
            .current_dir(&submodule_path)
            .args(["pull", "origin", "master"])
            .status()?;
    }

    println!("  {} {} 업데이트 완료", "✓".green(), name);
    Ok(())
}

/// 모든 서브모듈 초기화 (git submodule update --init)
pub fn init_all_submodules(target_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", "📦 서브모듈 초기화 중...".cyan());

    let status = Command::new("git")
        .current_dir(target_dir)
        .args(["submodule", "update", "--init", "--recursive"])
        .status()?;

    if status.success() {
        println!("  {} 서브모듈 초기화 완료", "✓".green());
    } else {
        println!(
            "  {} 서브모듈 초기화 실패 (새 프로젝트일 수 있음)",
            "⚠".yellow()
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn should_try_master_when_main_pull_cannot_spawn() {
        let status = Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "git not found",
        ));

        assert!(should_try_master(status));
    }

    #[test]
    fn test_create_gido_dev_structure_creates_artifacts_dir() {
        let tmp = tempfile::tempdir().expect("tempdir 생성 실패");
        let gido_dev = tmp.path().join(".gido");

        create_gido_dev_structure_at(&gido_dev).expect("구조 생성 실패");

        assert!(
            gido_dev.join("artifacts").exists(),
            "artifacts 디렉토리가 생성되어야 함"
        );
        assert!(
            gido_dev.join("specs").exists(),
            "specs 디렉토리가 생성되어야 함"
        );
        assert!(
            gido_dev.join("config").exists(),
            "config 디렉토리가 생성되어야 함"
        );
        assert!(
            gido_dev.join("data").exists(),
            "data 디렉토리가 생성되어야 함"
        );
    }

    #[test]
    fn test_glossary_created_with_frontmatter() {
        let tmp = tempfile::tempdir().expect("tempdir 생성 실패");
        let gido_dev = tmp.path().join(".gido");

        create_gido_dev_structure_at(&gido_dev).expect("구조 생성 실패");

        let glossary_path = gido_dev.join("artifacts/glossary.md");
        assert!(
            glossary_path.exists(),
            "artifacts/glossary.md가 생성되어야 함"
        );

        let content = fs::read_to_string(&glossary_path).expect("glossary 읽기 실패");

        assert!(content.contains("name: glossary"), "name 필드 필요");
        assert!(content.contains("type: glossary"), "type 필드 필요");
        assert!(content.contains("consult_when:"), "consult_when 필드 필요");
    }

    #[test]
    fn test_glossary_not_overwritten_if_exists() {
        let tmp = tempfile::tempdir().expect("tempdir 생성 실패");
        let gido_dev = tmp.path().join(".gido");
        fs::create_dir_all(gido_dev.join("artifacts")).unwrap();

        let existing =
            "---\nname: glossary\ntype: glossary\nconsult_when: always\n---\n\n기존 용어";
        fs::write(gido_dev.join("artifacts/glossary.md"), existing).unwrap();

        create_gido_dev_structure_at(&gido_dev).expect("구조 생성 실패");

        let after = fs::read_to_string(gido_dev.join("artifacts/glossary.md")).unwrap();
        assert!(after.contains("기존 용어"), "기존 내용이 보존되어야 함");
    }

    #[test]
    fn test_glossary_frontmatter_valid_yaml() {
        let tmp = tempfile::tempdir().expect("tempdir 생성 실패");
        let gido_dev = tmp.path().join(".gido");

        create_gido_dev_structure_at(&gido_dev).expect("구조 생성 실패");

        let content = fs::read_to_string(gido_dev.join("artifacts/glossary.md")).unwrap();

        let parts: Vec<&str> = content.splitn(3, "---").collect();
        assert!(parts.len() >= 3, "frontmatter가 ---로 구분되어야 함");

        let yaml_str = parts[1];
        assert!(yaml_str.contains("name:"), "name 필드 필요");
        assert!(yaml_str.contains("type:"), "type 필드 필요");
        assert!(yaml_str.contains("consult_when:"), "consult_when 필드 필요");
    }
}
