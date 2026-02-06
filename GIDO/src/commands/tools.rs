//! Tools 명령어 - 도구 관리 (new hierarchical command)

use clap::Subcommand;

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
    match action {
        ToolsAction::List { verbose } => {
            // Delegate to legacy tool handler
            super::tool::handle_tool(super::tool::ToolAction::List { verbose })
        }
        ToolsAction::Install { name } => {
            // Delegate to legacy tool handler
            super::tool::handle_tool(super::tool::ToolAction::Install { name })
        }
        ToolsAction::Uninstall { name } => {
            // Note: ToolAction uses "Remove", ToolsAction uses "Uninstall"
            // Map to Remove action
            super::tool::handle_tool(super::tool::ToolAction::Remove { name })
        }
        ToolsAction::Web { action } => {
            super::web::handle_web(action)
        }
    }
}
