//! Project 명령어 - 프로젝트 관리 (new hierarchical command)
//!
//! 프로젝트 초기화, 상태 조회, 워크플로우, 인지적 사고, 도메인/변경 관리를 포함합니다.

use clap::Subcommand;

/// Project 액션
#[derive(Subcommand, Clone)]
pub enum ProjectAction {
    /// 프로젝트 초기화
    Init {
        /// 프로젝트 이름 또는 경로
        #[arg(default_value = ".")]
        name: String,

        /// 설치 범위
        #[arg(short, long, value_enum)]
        scope: Option<super::InstallScope>,

        /// 글로벌 설치
        #[arg(long)]
        global: bool,

        /// 백업 후 덮어쓰기
        #[arg(long, conflicts_with = "clean")]
        force: bool,

        /// 기존 삭제 후 새로 설치
        #[arg(long, conflicts_with = "force")]
        clean: bool,

        /// 플랫폼 선택
        #[arg(short, long, default_value = "claude", value_delimiter = ',')]
        platform: Vec<String>,

        /// 개발 모드
        #[arg(long)]
        dev: bool,
    },
    /// 프로젝트 상태 조회
    Status,
    /// 워크플로우 관리 (세션 + 병렬 에이전트 오케스트레이션)
    Workflow {
        #[command(subcommand)]
        action: super::WorkflowAction,
    },
    /// 인지적 사고 (Hada - 생각하는 AI)
    Hada {
        #[command(subcommand)]
        action: super::HadaAction,
    },
    /// 도메인 관리
    Domain {
        #[command(subcommand)]
        action: super::DomainAction,
    },
    /// 변경 관리
    Change {
        #[command(subcommand)]
        action: super::ChangeAction,
    },
}

/// Project 명령어 핸들러
pub fn handle_project(action: ProjectAction) -> Result<(), String> {
    match action {
        ProjectAction::Init { name, scope, global, force, clean, platform, dev } => {
            // Determine scope
            let final_scope = if global {
                super::InstallScope::Global
            } else if let Some(s) = scope {
                s
            } else {
                super::InstallScope::Project
            };

            // Determine mode
            let mode = if force {
                super::InitMode::Force
            } else if clean {
                super::InitMode::Clean
            } else {
                super::InitMode::Merge
            };

            super::init_project(&name, mode, final_scope, &platform, dev)
                .map_err(|e| e.to_string())
        }
        ProjectAction::Status => {
            super::status::handle_status()
        }
        ProjectAction::Workflow { action } => {
            super::handle_workflow(action)
        }
        ProjectAction::Hada { action } => {
            super::handle_hada(action)
        }
        ProjectAction::Domain { action } => {
            super::domain::handle_domain(action)
        }
        ProjectAction::Change { action } => {
            super::change::handle_change(action)
        }
    }
}
