//! 브라우저 자동화 명령어
//! agent-browser 래핑

use clap::Subcommand;
use colored::Colorize;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::utils::find_gido_source;

/// 브라우저 액션 서브커맨드
#[derive(Subcommand)]
pub enum BrowserAction {
    /// 브라우저 열기 (Open browser)
    Open {
        /// URL to open
        url: String,
    },
    /// 페이지 스냅샷 (AI 친화적 접근성 트리)
    Snapshot,
    /// 요소 클릭
    Click {
        /// Element reference (e.g., @e2)
        element: String,
    },
    /// 텍스트 입력
    Type {
        /// Element reference
        element: String,
        /// Text to type
        text: String,
    },
    /// 스크롤
    Scroll {
        /// Direction: up, down, left, right
        direction: String,
    },
    /// 브라우저 닫기
    Close,
    /// agent-browser 설치 상태 확인
    Status,
}

/// agent-browser 경로 찾기
fn find_agent_browser() -> Result<PathBuf, Box<dyn std::error::Error>> {
    // 1. GIDO 소스에서 찾기
    if let Ok(gido_source) = find_gido_source() {
        let ab_path = gido_source
            .join("sub-modules")
            .join("tools")
            .join("agent-browser");
        if ab_path.exists() {
            return Ok(ab_path);
        }
    }

    // 2. 시스템 PATH에서 찾기
    if let Ok(output) = Command::new("which").arg("agent-browser").output() {
        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !path.is_empty() {
                return Ok(PathBuf::from(path));
            }
        }
    }

    Err("agent-browser를 찾을 수 없습니다. 설치 여부를 확인해주세요.".into())
}

/// 브라우저 액션 처리
pub fn handle_browser(action: BrowserAction) -> Result<(), Box<dyn std::error::Error>> {
    let ab_path = find_agent_browser()?;

    println!("{}", "🌐 GIDO Browser (agent-browser 래핑)".cyan().bold());
    println!();

    let args: Vec<String> = match action {
        BrowserAction::Open { url } => {
            println!("  {} URL 열기: {}", "→".cyan(), url);
            vec!["open".to_string(), url]
        }
        BrowserAction::Snapshot => {
            println!("  {} 페이지 스냅샷 생성", "→".cyan());
            vec!["snapshot".to_string()]
        }
        BrowserAction::Click { element } => {
            println!("  {} 요소 클릭: {}", "→".cyan(), element);
            vec!["click".to_string(), element]
        }
        BrowserAction::Type { element, text } => {
            println!("  {} 텍스트 입력: {} → \"{}\"", "→".cyan(), element, text);
            vec!["type".to_string(), element, text]
        }
        BrowserAction::Scroll { direction } => {
            println!("  {} 스크롤: {}", "→".cyan(), direction);
            vec!["scroll".to_string(), direction]
        }
        BrowserAction::Close => {
            println!("  {} 브라우저 닫기", "→".cyan());
            vec!["close".to_string()]
        }
        BrowserAction::Status => {
            return check_browser_status(&ab_path);
        }
    };

    // agent-browser가 Node.js 프로젝트인 경우 npx로 실행
    let status = if ab_path.join("package.json").exists() {
        Command::new("npx")
            .current_dir(&ab_path)
            .arg("agent-browser")
            .args(&args)
            .status()?
    } else if ab_path.join("Cargo.toml").exists() {
        // Rust 프로젝트인 경우 cargo run
        Command::new("cargo")
            .current_dir(&ab_path)
            .arg("run")
            .arg("--")
            .args(&args)
            .status()?
    } else {
        // 바이너리 직접 실행
        Command::new(&ab_path).args(&args).status()?
    };

    if !status.success() {
        return Err(format!("agent-browser 실행 실패: exit code {:?}", status.code()).into());
    }

    Ok(())
}

/// 브라우저 상태 확인
fn check_browser_status(ab_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", "📊 agent-browser 상태".cyan().bold());
    println!();
    println!("  {} 경로: {}", "✓".green(), ab_path.display());

    if ab_path.join("package.json").exists() {
        println!("  {} 타입: Node.js 프로젝트", "✓".green());
    } else if ab_path.join("Cargo.toml").exists() {
        println!("  {} 타입: Rust 프로젝트", "✓".green());
    } else {
        println!("  {} 타입: 바이너리", "✓".green());
    }

    println!();
    println!("{}", "사용법:".cyan());
    println!("  gido browser open <url>         - URL 열기");
    println!("  gido browser snapshot           - 페이지 스냅샷");
    println!("  gido browser click <element>    - 요소 클릭");
    println!("  gido browser type <el> <text>   - 텍스트 입력");
    println!("  gido browser scroll <dir>       - 스크롤");
    println!("  gido browser close              - 브라우저 닫기");

    Ok(())
}
