//! 서브모듈 의존성 설치 모듈
//! bun, pip, cargo 등 패키지 매니저별 설치 처리

use colored::Colorize;
use dialoguer::{theme::ColorfulTheme, Confirm};
use std::path::Path;
use std::process::Command;

/// 의존성 타입
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepsType {
    None,   // 설치 불필요
    Bun,    // package.json
    Python, // pyproject.toml, requirements.txt
    Cargo,  // Cargo.toml
    Mixed,  // 복합 (bun + cargo 등)
}

/// 서브모듈 의존성 정보
pub struct SubmoduleDeps {
    pub name: &'static str,
    pub deps_type: DepsType,
    pub global_install: Option<&'static str>, // 글로벌 설치 명령어
    pub local_install: Option<&'static str>,  // 로컬 설치 명령어
    pub post_install: Option<&'static str>,   // 설치 후 추가 명령
}

/// 서브모듈별 의존성 정의
pub const SUBMODULE_DEPS: &[SubmoduleDeps] = &[
    SubmoduleDeps {
        name: "everything-claude-code",
        deps_type: DepsType::None,
        global_install: None,
        local_install: None,
        post_install: None,
    },
    SubmoduleDeps {
        name: "get-shit-done",
        deps_type: DepsType::Bun,
        global_install: Some("bun install -g get-shit-done-cc"),
        local_install: Some("bun install"),
        post_install: None,
    },
    SubmoduleDeps {
        name: "superpowers",
        deps_type: DepsType::None,
        global_install: None,
        local_install: None,
        post_install: None,
    },
    SubmoduleDeps {
        name: "moai-adk",
        deps_type: DepsType::Python,
        global_install: Some("pip install moai-adk"),
        local_install: Some("pip install -e ."),
        post_install: None,
    },
    SubmoduleDeps {
        name: "agent-browser",
        deps_type: DepsType::Mixed,
        global_install: Some("bun install -g agent-browser"),
        local_install: Some("bun install"),
        post_install: Some("bunx playwright install chromium"),
    },
];

/// 서브모듈 의존성 정보 조회
pub fn get_deps_info(name: &str) -> Option<&'static SubmoduleDeps> {
    SUBMODULE_DEPS.iter().find(|d| d.name == name)
}

/// 의존성 설치 필요 여부 확인
pub fn needs_install(name: &str) -> bool {
    get_deps_info(name)
        .map(|d| d.deps_type != DepsType::None)
        .unwrap_or(false)
}

/// 패키지 매니저 존재 확인
pub fn check_package_manager(manager: &str) -> bool {
    Command::new(manager)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// bun 설치
fn install_bun(path: &Path, global: bool) -> Result<(), Box<dyn std::error::Error>> {
    if !check_package_manager("bun") {
        return Err(
            "bun이 설치되어 있지 않습니다. curl -fsSL https://bun.sh/install | bash".into(),
        );
    }

    if global {
        // 글로벌 설치
        let status = Command::new("bun")
            .args(["install", "-g", "."])
            .current_dir(path)
            .status()?;

        if !status.success() {
            return Err("bun 글로벌 설치 실패".into());
        }
    } else {
        // 로컬 설치
        let status = Command::new("bun")
            .arg("install")
            .current_dir(path)
            .status()?;

        if !status.success() {
            return Err("bun install 실패".into());
        }
    }

    Ok(())
}

/// pip 설치
fn install_pip(path: &Path, global: bool) -> Result<(), Box<dyn std::error::Error>> {
    // uv 우선, 없으면 pip
    let (cmd, args) = if check_package_manager("uv") {
        if global {
            ("uv", vec!["pip", "install", "."])
        } else {
            ("uv", vec!["pip", "install", "-e", "."])
        }
    } else if check_package_manager("pip") {
        if global {
            ("pip", vec!["install", "."])
        } else {
            ("pip", vec!["install", "-e", "."])
        }
    } else {
        return Err("pip 또는 uv가 설치되어 있지 않습니다.".into());
    };

    let status = Command::new(cmd).args(&args).current_dir(path).status()?;

    if !status.success() {
        return Err(format!("{} install 실패", cmd).into());
    }

    Ok(())
}

/// Playwright 설치 (agent-browser용)
fn install_playwright(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    println!("    {} Playwright 브라우저 설치 중...", "↓".cyan());

    let status = Command::new("bunx")
        .args(["playwright", "install", "chromium"])
        .current_dir(path)
        .status()?;

    if !status.success() {
        println!(
            "    {} Playwright 설치 실패 (나중에 수동 설치 필요)",
            "⚠".yellow()
        );
    }

    Ok(())
}

/// 서브모듈 의존성 설치
pub fn install_submodule_deps(
    submodule_path: &Path,
    name: &str,
    global: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let deps = match get_deps_info(name) {
        Some(d) => d,
        None => {
            println!("  {} {} (의존성 정보 없음)", "⊘".yellow(), name);
            return Ok(());
        }
    };

    if deps.deps_type == DepsType::None {
        return Ok(());
    }

    println!("  {} {} 의존성 설치 중...", "↓".cyan(), name);

    match deps.deps_type {
        DepsType::Bun => {
            install_bun(submodule_path, global)?;
        }
        DepsType::Python => {
            install_pip(submodule_path, global)?;
        }
        DepsType::Cargo => {
            // Cargo는 빌드 시 자동 처리
            println!("    {} Cargo 의존성은 빌드 시 자동 처리", "ℹ".blue());
        }
        DepsType::Mixed => {
            // npm 먼저
            install_bun(submodule_path, global)?;
            // 후처리 (Playwright 등)
            if deps.post_install.is_some() {
                install_playwright(submodule_path)?;
            }
        }
        DepsType::None => {}
    }

    println!("  {} {} 의존성 설치 완료", "✓".green(), name);
    Ok(())
}

/// 모든 서브모듈 의존성 설치 (선택적)
pub fn install_all_deps(
    base_path: &Path,
    global: bool,
    interactive: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    println!();
    println!("{}", "📦 서브모듈 의존성 설치".cyan().bold());

    for deps in SUBMODULE_DEPS {
        if deps.deps_type == DepsType::None {
            continue;
        }

        let submodule_path = base_path
            .join("sub-modules")
            .join(get_category(deps.name))
            .join(deps.name);

        if !submodule_path.exists() {
            println!("  {} {} (미설치)", "⊘".yellow(), deps.name);
            continue;
        }

        if interactive {
            println!();
            println!("  {} {} 의존성 설치", "?".cyan(), deps.name);
            println!("    타입: {:?}", deps.deps_type);
            if let Some(cmd) = install_command_for_scope(deps, global) {
                println!("    명령어: {}", cmd);
            }

            let proceed = Confirm::with_theme(&ColorfulTheme::default())
                .with_prompt(format!("{} 의존성을 설치할까요?", deps.name))
                .default(true)
                .interact()?;

            if !proceed {
                println!("  {} {} 의존성 설치 건너뜀", "⊘".yellow(), deps.name);
                continue;
            }
        }

        install_submodule_deps(&submodule_path, deps.name, global)?;
    }

    Ok(())
}

fn install_command_for_scope(deps: &SubmoduleDeps, global: bool) -> Option<&'static str> {
    if global {
        deps.global_install
    } else {
        deps.local_install
    }
}

/// 서브모듈 카테고리 조회
fn get_category(name: &str) -> &'static str {
    match name {
        "everything-claude-code" | "get-shit-done" | "superpowers" | "moai-adk" => "workflow",
        "agent-browser" => "tools",
        _ => "workflow",
    }
}

/// 설치 상태 요약 출력
pub fn print_deps_summary() {
    println!();
    println!("{}", "📊 서브모듈 의존성 요약".cyan().bold());
    println!();
    println!("  {:25} {:10} {:30}", "서브모듈", "타입", "설치 명령어");
    println!(
        "  {:25} {:10} {:30}",
        "-".repeat(25),
        "-".repeat(10),
        "-".repeat(30)
    );

    for deps in SUBMODULE_DEPS {
        let type_str = match deps.deps_type {
            DepsType::None => "없음".dimmed().to_string(),
            DepsType::Bun => "bun".cyan().to_string(),
            DepsType::Python => "pip".yellow().to_string(),
            DepsType::Cargo => "cargo".red().to_string(),
            DepsType::Mixed => "복합".magenta().to_string(),
        };

        let cmd = deps.global_install.unwrap_or("-");

        println!("  {:25} {:10} {}", deps.name, type_str, cmd);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deps(name: &str) -> &'static SubmoduleDeps {
        get_deps_info(name).expect("known submodule deps")
    }

    #[test]
    fn install_command_for_scope_selects_global_command() {
        assert_eq!(
            install_command_for_scope(deps("moai-adk"), true),
            Some("pip install moai-adk")
        );
    }

    #[test]
    fn install_command_for_scope_selects_local_command() {
        assert_eq!(
            install_command_for_scope(deps("moai-adk"), false),
            Some("pip install -e .")
        );
    }

    #[test]
    fn get_category_routes_agent_browser_to_tools() {
        assert_eq!(get_category("agent-browser"), "tools");
        assert_eq!(get_category("moai-adk"), "workflow");
    }
}
