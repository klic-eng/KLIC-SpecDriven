//! Tools 명령어 - 도구 관리

use clap::Subcommand;
use colored::Colorize;

/// Tools 액션
#[derive(Subcommand, Clone)]
pub enum ToolsAction {
    /// 도구 목록 조회
    List {
        /// 상세 정보 표시
        #[arg(short, long)]
        verbose: bool,
    },
    /// 도구 설치
    Install {
        /// 도구 이름
        name: String,
    },
    /// 도구 제거
    Uninstall {
        /// 도구 이름
        name: String,
    },
    /// 웹 대시보드 서버
    Web {
        #[command(subcommand)]
        action: super::web::WebAction,
    },
}

/// Tools 명령어 핸들러
pub fn handle_tools(action: ToolsAction) -> Result<(), String> {
    use crate::installers::tools as tool_installer;

    match action {
        ToolsAction::List { verbose } => {
            println!("  {} 설치된 도구 목록", "Tools".cyan());
            match tool_installer::list_installed_tools() {
                Ok(tools) => {
                    if tools.is_empty() {
                        println!("  {} 설치된 도구가 없습니다", "Info".blue());
                    } else {
                        for tool in tools {
                            println!("  - {}", tool);
                            if verbose {
                                if let Some(path) = tool_installer::get_tool_path(&tool) {
                                    println!("    경로: {}", path.display());
                                }
                            }
                        }
                    }
                }
                Err(e) => return Err(format!("도구 목록 조회 실패: {}", e)),
            }
            Ok(())
        }
        ToolsAction::Install { name } => {
            println!("  {} 도구 설치: {}", "Installing".cyan(), name);
            tool_installer::install_tool(&name).map_err(|e| format!("도구 설치 실패: {}", e))
        }
        ToolsAction::Uninstall { name } => {
            println!("  {} 도구 제거: {}", "Removing".yellow(), name);
            println!("  {} 이 기능은 추후 구현 예정입니다", "Info".blue());
            Ok(())
        }
        ToolsAction::Web { action } => super::web::handle_web(action),
    }
}
