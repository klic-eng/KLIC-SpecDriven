//! Tool 명령어 - 도구 설치/관리 (legacy flat command)

use clap::Subcommand;
use colored::Colorize;

/// Tool 액션 (legacy)
#[derive(Subcommand, Clone)]
pub enum ToolAction {
    /// 설치된 도구 목록
    List {
        /// 상세 정보
        #[arg(short, long)]
        verbose: bool,
    },
    /// 도구 설치
    Install {
        /// 도구 이름
        name: String,
    },
    /// 도구 제거
    Remove {
        /// 도구 이름
        name: String,
    },
}

/// Tool 명령어 핸들러
pub fn handle_tool(action: ToolAction) -> Result<(), String> {
    use crate::installers::tools as tool_installer;

    match action {
        ToolAction::List { verbose } => {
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
        ToolAction::Install { name } => {
            println!("  {} 도구 설치: {}", "Installing".cyan(), name);
            tool_installer::install_tool(&name)
                .map_err(|e| format!("도구 설치 실패: {}", e))
        }
        ToolAction::Remove { name } => {
            println!("  {} 도구 제거: {}", "Removing".yellow(), name);
            println!("  {} 이 기능은 추후 구현 예정입니다", "Info".blue());
            Ok(())
        }
    }
}
