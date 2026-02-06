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
}

/// Tools 명령어 핸들러
pub fn handle_tools(action: ToolsAction) -> Result<(), String> {
    match action {
        ToolsAction::List { verbose } => {
            println!("  {} 도구 목록", "🔧");
            if verbose {
                println!("  상세 모드: {}", verbose);
            }
            println!("  {} 이 기능은 기존 'gido tool list' 명령어를 사용해주세요.", "ℹ");
            Ok(())
        }
        ToolsAction::Install { name } => {
            println!("  {} 도구 설치: {}", "📦", name);
            println!("  {} 이 기능은 기존 'gido tool install' 명령어를 사용해주세요.", "ℹ");
            Ok(())
        }
        ToolsAction::Uninstall { name } => {
            println!("  {} 도구 제거: {}", "🗑️", name);
            println!("  {} 이 기능은 기존 'gido tool uninstall' 명령어를 사용해주세요.", "ℹ");
            Ok(())
        }
    }
}
