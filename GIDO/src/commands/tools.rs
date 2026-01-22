//! 도구 관리 명령어
//! gido tool 명령어 처리

use clap::Subcommand;
use colored::Colorize;
use std::fs;

use crate::utils::find_gido_source;
use crate::installers::{available_tools, print_tools_status, install_tool, uninstall_tool, install_tool_from_url, install_tool_from_url_with_category};

/// 도구 액션 서브커맨드
#[derive(Subcommand)]
pub enum ToolAction {
    /// 도구 설치 (git submodule add)
    Install {
        /// 설치할 도구 이름 (등록된 도구) 또는 --url 사용
        #[arg(required_unless_present = "url")]
        name: Option<String>,

        /// GitHub 레포지토리 URL (직접 설치)
        #[arg(long)]
        url: Option<String>,

        /// URL 설치 시 사용할 도구 이름 (생략 시 URL에서 추출)
        #[arg(long, requires = "url")]
        alias: Option<String>,

        /// 설치 카테고리 (tools, workflow, integrations, templates)
        #[arg(long, short, requires = "url")]
        category: Option<String>,
    },
    /// 도구 제거
    Remove {
        /// 제거할 도구 이름
        name: String,
    },
    /// 설치된 도구 목록
    List,
    /// 설치 가능한 도구 목록
    Available,
}

/// 도구 명령어 처리
pub fn handle_tool(action: ToolAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        ToolAction::Install { name, url, alias, category } => {
            if let Some(repo_url) = url {
                // URL 직접 설치
                let tool_name = alias.or_else(|| extract_name_from_url(&repo_url));
                let tool_name = tool_name.ok_or("URL에서 도구 이름을 추출할 수 없습니다. --alias 옵션을 사용하세요.")?;

                if let Some(cat) = category {
                    // 카테고리 지정된 경우 바로 설치
                    install_tool_from_url_with_category(&tool_name, &repo_url, &cat)?;
                } else {
                    // 대화형 카테고리 선택
                    install_tool_from_url(&tool_name, &repo_url)?;
                }
            } else if let Some(tool_name) = name {
                // 등록된 도구 설치
                install_tool(&tool_name)?;
            } else {
                return Err("도구 이름 또는 --url을 지정해주세요.".into());
            }
        }
        ToolAction::Remove { name } => {
            uninstall_tool(&name)?;
        }
        ToolAction::List => {
            list_tools()?;
        }
        ToolAction::Available => {
            show_available_tools()?;
        }
    }
    Ok(())
}

/// 설치된 도구 및 워크플로우 목록 표시
fn list_tools() -> Result<(), Box<dyn std::error::Error>> {
    // 도구 상태 출력 (installers/tools.rs 활용)
    print_tools_status()?;

    // 워크플로우 목록도 표시
    println!();
    println!("{}", "Workflows:".cyan());

    let gido_source = find_gido_source()?;
    let workflow_dir = gido_source.join("sub-modules").join("workflow");

    if workflow_dir.exists() {
        for entry in fs::read_dir(&workflow_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() && path.file_name().map(|n| n != ".git").unwrap_or(false) {
                let name = path.file_name().unwrap().to_string_lossy();
                println!("  {} {}", "✓".green(), name);
            }
        }
    }

    Ok(())
}

/// 사용 가능한 도구 목록 출력
fn show_available_tools() -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", "📦 설치 가능한 도구".cyan().bold());
    println!();

    for tool in available_tools() {
        println!("  {} {} - {}", "○".dimmed(), tool.name, tool.description.dimmed());
        println!("    {}: {}", "레포지토리".dimmed(), tool.repo);
    }

    println!();
    println!("{}", "설치 방법:".cyan());
    println!("  gido tool install <name>                         - 등록된 도구 설치");
    println!("  gido tool install --url <github-url>             - URL에서 직접 설치 (대화형 카테고리 선택)");
    println!("  gido tool install --url <url> -c tools           - 카테고리 지정 설치");
    println!("  gido tool install --url <url> --alias <name>     - 커스텀 이름으로 설치");
    println!("  gido tool remove <name>                          - 도구 제거");
    println!();
    println!("{}", "카테고리:".cyan());
    println!("  tools        - CLI 도구, 유틸리티");
    println!("  workflow     - 개발 워크플로우 (GSD, MoAI 등)");
    println!("  integrations - 외부 서비스 연동");
    println!("  templates    - 프로젝트 템플릿");

    Ok(())
}

/// URL에서 도구 이름 추출 (마지막 path segment)
fn extract_name_from_url(url: &str) -> Option<String> {
    // https://github.com/owner/repo-name → repo-name
    // https://github.com/owner/repo-name.git → repo-name
    url.trim_end_matches('/')
        .trim_end_matches(".git")
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}
