//! Workflow 명령어 - 워크플로우 관리 (new hierarchical command)

use clap::Subcommand;

/// Workflow 액션
#[derive(Subcommand, Clone)]
pub enum WorkflowAction {
    /// 워크플로우 시작
    Start,
    /// 계획 수립
    Plan {
        /// 스펙 이름
        spec: String,
    },
    /// 실행
    Execute {
        /// 스펙 이름
        spec: String,
    },
    /// 상태 조회
    Status {
        /// 상세 보기
        #[arg(short, long)]
        detail: bool,
    },
    /// 단계 이동
    Phase {
        /// 단계 번호 (1-9)
        number: u32,

        /// 스펙 이름
        #[arg(short, long)]
        spec: Option<String>,

        /// 상세 모드
        #[arg(short, long)]
        verbose: bool,
    },
}

/// Workflow 명령어 핸들러
pub fn handle_workflow(action: WorkflowAction) -> Result<(), String> {
    match action {
        WorkflowAction::Start => {
            super::start::handle_start()
        }
        WorkflowAction::Plan { spec } => {
            super::plan::handle_plan(super::plan::PlanAction::Start {
                name: Some(spec),
                output: None,
                non_interactive: false,
            })
        }
        WorkflowAction::Execute { spec } => {
            super::flow::handle_flow(super::flow::FlowAction::Feature {
                task: format!("implement {}", spec),
                spec: Some(spec),
                sequential: false,
                verbose: false,
            }).map_err(|e| e.to_string())
        }
        WorkflowAction::Status { detail } => {
            super::progress::handle_progress(super::progress::ProgressAction::Show { detail })
        }
        WorkflowAction::Phase { number, spec, verbose } => {
            super::phase::handle_phase(super::phase::PhaseAction::Run {
                number,
                spec,
                verbose,
            })
        }
    }
}
