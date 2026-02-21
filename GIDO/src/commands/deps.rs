//! 의존성 관리 명령어
//! gido deps 명령어 처리

use clap::Subcommand;
use colored::Colorize;
use std::path::Path;
use std::process::Command;

use crate::installers::{install_submodule_deps, DepsType, SubmoduleDeps, SUBMODULE_DEPS};

/// deps 서브커맨드
#[derive(Subcommand)]
pub enum DepsAction {
    /// 의존성 설치 상태 확인
    Status,
    /// 의존성 설치
    Install {
        /// 특정 서브모듈만 설치
        #[arg(short, long)]
        module: Option<String>,

        /// 글로벌 설치
        #[arg(long)]
        global: bool,
    },
    /// 패키지 매니저 확인 및 설치 안내
    Check,
    /// 모든 의존성 제거
    Clean,
}

/// deps 명령어 핸들러
pub fn handle_deps(action: DepsAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        DepsAction::Status => show_deps_status(),
        DepsAction::Install { module, global } => install_deps(module, global),
        DepsAction::Check => check_package_managers(),
        DepsAction::Clean => clean_deps(),
    }
}

/// 의존성 상태 표시
fn show_deps_status() -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", "📊 서브모듈 의존성 상태".cyan().bold());
    println!();

    // 패키지 매니저 상태
    println!("{}", "패키지 매니저:".yellow());
    let npm_ok = check_cmd("npm");
    let pip_ok = check_cmd("pip") || check_cmd("uv");
    let cargo_ok = check_cmd("cargo");

    println!(
        "  {} npm:   {}",
        status_icon(npm_ok),
        if npm_ok {
            "설치됨".green()
        } else {
            "미설치".red()
        }
    );
    println!(
        "  {} pip:   {}",
        status_icon(pip_ok),
        if pip_ok {
            "설치됨".green()
        } else {
            "미설치".red()
        }
    );
    println!(
        "  {} cargo: {}",
        status_icon(cargo_ok),
        if cargo_ok {
            "설치됨".green()
        } else {
            "미설치".red()
        }
    );
    println!();

    // 서브모듈 상태
    println!("{}", "서브모듈 의존성:".yellow());
    println!();
    println!(
        "  {:25} {:10} {:15} {:10}",
        "서브모듈", "타입", "설치 명령어", "상태"
    );
    println!(
        "  {:25} {:10} {:15} {:10}",
        "-".repeat(25),
        "-".repeat(10),
        "-".repeat(15),
        "-".repeat(10)
    );

    let gido_dev = find_gido_dev()?;

    for deps in SUBMODULE_DEPS {
        let type_str = match deps.deps_type {
            DepsType::None => "없음".dimmed().to_string(),
            DepsType::Npm => "npm".cyan().to_string(),
            DepsType::Python => "pip".yellow().to_string(),
            DepsType::Cargo => "cargo".red().to_string(),
            DepsType::Mixed => "복합".magenta().to_string(),
        };

        let cmd = match deps.deps_type {
            DepsType::None => "-",
            DepsType::Npm => "npm install",
            DepsType::Python => "pip install",
            DepsType::Cargo => "cargo build",
            DepsType::Mixed => "npm + more",
        };

        // 설치 상태 확인
        let installed = check_module_installed(&gido_dev, deps);
        let status = if deps.deps_type == DepsType::None {
            "-".dimmed().to_string()
        } else if installed {
            "✓ 설치됨".green().to_string()
        } else {
            "✗ 미설치".red().to_string()
        };

        println!("  {:25} {:10} {:15} {}", deps.name, type_str, cmd, status);
    }

    println!();
    println!("{}", "명령어:".yellow());
    println!("  {} - 의존성 설치", "gido deps install".cyan());
    println!("  {} - 패키지 매니저 확인", "gido deps check".cyan());

    Ok(())
}

/// 의존성 설치
fn install_deps(module: Option<String>, global: bool) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", "📦 의존성 설치".cyan().bold());
    println!();

    // 패키지 매니저 확인
    if !check_cmd("npm") && !check_cmd("pip") {
        println!("{}", "⚠ 패키지 매니저가 설치되어 있지 않습니다.".yellow());
        println!("  먼저 {} 실행하세요.", "gido deps check".cyan());
        return Ok(());
    }

    let gido_dev = find_gido_dev()?;

    if let Some(name) = module {
        // 특정 모듈만 설치
        let deps = SUBMODULE_DEPS.iter().find(|d| d.name == name);
        match deps {
            Some(d) if d.deps_type != DepsType::None => {
                let path = get_submodule_path(&gido_dev, d);
                if path.exists() {
                    install_submodule_deps(&path, d.name, global)?;
                } else {
                    println!(
                        "  {} {} 서브모듈이 설치되어 있지 않습니다",
                        "⚠".yellow(),
                        name
                    );
                    println!("    먼저 {} 실행하세요", "gido update".cyan());
                }
            }
            Some(_) => {
                println!("  {} {} 의존성 설치가 필요하지 않습니다", "ℹ".blue(), name);
            }
            None => {
                println!("  {} {} 알 수 없는 서브모듈", "✗".red(), name);
            }
        }
    } else {
        // 모든 모듈 설치
        for deps in SUBMODULE_DEPS {
            if deps.deps_type == DepsType::None {
                continue;
            }

            let path = get_submodule_path(&gido_dev, deps);
            if path.exists() {
                install_submodule_deps(&path, deps.name, global)?;
            } else {
                println!("  {} {} (서브모듈 미설치)", "⊘".yellow(), deps.name);
            }
        }
    }

    println!();
    println!("{}", "✨ 의존성 설치 완료!".green().bold());

    Ok(())
}

/// 패키지 매니저 확인 및 설치 안내
fn check_package_managers() -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", "🔍 패키지 매니저 확인".cyan().bold());
    println!();

    // Node.js / npm
    println!("{}", "Node.js / npm:".yellow());
    if check_cmd("npm") {
        let version = get_cmd_version("npm", &["--version"]);
        println!("  {} npm {} 설치됨", "✓".green(), version);
    } else {
        println!("  {} npm 미설치", "✗".red());
        println!();
        println!("  {}", "설치 방법:".cyan());

        #[cfg(target_os = "macos")]
        {
            println!("    brew install node");
            println!("    # 또는");
            println!("    curl -fsSL https://fnm.vercel.app/install | bash");
            println!("    fnm install --lts");
        }

        #[cfg(target_os = "linux")]
        {
            println!("    # Ubuntu/Debian");
            println!("    curl -fsSL https://deb.nodesource.com/setup_lts.x | sudo -E bash -");
            println!("    sudo apt-get install -y nodejs");
            println!();
            println!("    # 또는 fnm (추천)");
            println!("    curl -fsSL https://fnm.vercel.app/install | bash");
            println!("    fnm install --lts");
        }

        #[cfg(target_os = "windows")]
        {
            println!("    winget install OpenJS.NodeJS.LTS");
            println!("    # 또는 https://nodejs.org 에서 다운로드");
        }
    }
    println!();

    // Python / pip
    println!("{}", "Python / pip:".yellow());
    let has_uv = check_cmd("uv");
    let has_pip = check_cmd("pip") || check_cmd("pip3");

    if has_uv {
        let version = get_cmd_version("uv", &["--version"]);
        println!("  {} uv {} 설치됨 (추천)", "✓".green(), version);
    }

    if has_pip {
        let version = get_cmd_version("pip", &["--version"]);
        println!(
            "  {} pip {} 설치됨",
            "✓".green(),
            version.split_whitespace().next().unwrap_or(&version)
        );
    }

    if !has_uv && !has_pip {
        println!("  {} pip/uv 미설치", "✗".red());
        println!();
        println!("  {}", "설치 방법:".cyan());

        #[cfg(target_os = "macos")]
        {
            println!("    # uv 설치 (추천 - 빠름)");
            println!("    curl -LsSf https://astral.sh/uv/install.sh | sh");
            println!();
            println!("    # 또는 pip");
            println!("    brew install python");
        }

        #[cfg(target_os = "linux")]
        {
            println!("    # uv 설치 (추천 - 빠름)");
            println!("    curl -LsSf https://astral.sh/uv/install.sh | sh");
            println!();
            println!("    # 또는 pip");
            println!("    sudo apt-get install python3-pip");
        }

        #[cfg(target_os = "windows")]
        {
            println!("    # uv 설치 (추천)");
            println!("    powershell -c \"irm https://astral.sh/uv/install.ps1 | iex\"");
            println!();
            println!("    # 또는 Python 설치 시 pip 포함");
            println!("    winget install Python.Python.3.12");
        }
    }
    println!();

    // Cargo (Rust)
    println!("{}", "Rust / Cargo:".yellow());
    if check_cmd("cargo") {
        let version = get_cmd_version("cargo", &["--version"]);
        println!(
            "  {} cargo {} 설치됨",
            "✓".green(),
            version.replace("cargo ", "")
        );
    } else {
        println!("  {} cargo 미설치 (선택사항)", "⊘".yellow());
        println!();
        println!("  {}", "설치 방법 (agent-browser 빌드 시 필요):".cyan());
        println!("    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh");
    }
    println!();

    // 요약
    let npm_ok = check_cmd("npm");
    let pip_ok = has_uv || has_pip;

    if npm_ok && pip_ok {
        println!(
            "{}",
            "✨ 모든 필수 패키지 매니저가 설치되어 있습니다!"
                .green()
                .bold()
        );
        println!("  이제 {} 실행 가능", "gido deps install".cyan());
    } else {
        println!("{}", "⚠ 일부 패키지 매니저가 필요합니다.".yellow());
        println!("  위 안내에 따라 설치 후 다시 확인하세요.");
    }

    Ok(())
}

/// 의존성 제거
fn clean_deps() -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", "🧹 의존성 정리".cyan().bold());
    println!();
    println!("  {} 이 기능은 아직 구현되지 않았습니다.", "ℹ".blue());
    println!("  수동으로 node_modules/, .venv/ 등을 삭제하세요.");
    Ok(())
}

// ========================================
// 헬퍼 함수
// ========================================

fn check_cmd(cmd: &str) -> bool {
    Command::new(cmd)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn get_cmd_version(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".to_string())
}

fn status_icon(ok: bool) -> colored::ColoredString {
    if ok {
        "✓".green()
    } else {
        "✗".red()
    }
}

fn find_gido_dev() -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    // gido_paths를 통해 .gido 찾기
    let gido_dev = crate::gido_paths::gido_dir();

    if gido_dev.exists() {
        return Ok(gido_dev);
    }

    // 홈 디렉토리에서 찾기
    if let Some(home) = dirs::home_dir() {
        let global_gido = home.join(".gido");
        if global_gido.exists() {
            return Ok(global_gido);
        }
    }

    Err("GIDO 설치를 찾을 수 없습니다. 먼저 gido init을 실행하세요.".into())
}

fn get_submodule_path(gido_dev: &Path, deps: &SubmoduleDeps) -> std::path::PathBuf {
    let category = match deps.name {
        "agent-browser" => "tools",
        _ => "workflow",
    };

    gido_dev.join("sub-modules").join(category).join(deps.name)
}

fn check_module_installed(gido_dev: &Path, deps: &SubmoduleDeps) -> bool {
    let path = get_submodule_path(gido_dev, deps);

    if !path.exists() {
        return false;
    }

    match deps.deps_type {
        DepsType::Npm => path.join("node_modules").exists(),
        DepsType::Python => {
            path.join(".venv").exists() ||
            path.join("__pycache__").exists() ||
            // 글로벌 설치 확인
            check_cmd("moai") // moai-adk의 경우
        }
        DepsType::Mixed => path.join("node_modules").exists(),
        _ => true,
    }
}
