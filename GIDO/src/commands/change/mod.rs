//! Change Proposal 관리 명령어
//!
//! 스펙 변경을 체계적으로 제안/검토/적용하는 워크플로우

use clap::Subcommand;

pub mod types;
pub mod helpers;
pub mod crud;
pub mod workflow;
pub mod delta;
pub mod archive;

/// Change 액션
#[derive(Subcommand, Clone)]
pub enum ChangeAction {
    /// 새 변경 제안 생성
    Create {
        /// 변경 제목
        title: String,
        /// 영향받는 스펙 ID 목록
        #[arg(long, value_delimiter = ',')]
        specs: Vec<String>,
        /// 변경 이유
        #[arg(long)]
        reason: String,
        /// 상세 설명
        #[arg(short, long)]
        description: Option<String>,
    },

    /// 변경 제안 목록
    List {
        /// 상태 필터 (draft, proposed, approved, applied, archived, rejected)
        #[arg(long)]
        status: Option<String>,
        /// 모든 상태 포함 (archived, rejected 포함)
        #[arg(long)]
        all: bool,
        /// JSON 출력
        #[arg(long)]
        json: bool,
    },

    /// 변경 제안 상세
    Show {
        /// 변경 ID (CHG-001)
        id: String,
        /// 전체 상세 정보 (델타 내용, 상태 이력 포함)
        #[arg(long)]
        full: bool,
    },

    /// 상태 변경
    Status {
        /// 변경 ID
        id: String,
        /// 새 상태 (proposed, approved, rejected)
        new_status: String,
        /// 상태 변경 메시지
        #[arg(short, long)]
        message: Option<String>,
    },

    /// 변경 적용
    Apply {
        /// 변경 ID
        id: String,
        /// 드라이런 (실제 변경 없이 미리보기)
        #[arg(long)]
        dry_run: bool,
        /// 상태 확인 없이 강제 적용
        #[arg(long)]
        force: bool,
    },

    /// 아카이브
    Archive {
        /// 변경 ID
        id: String,
    },

    /// 변경 검증
    Validate {
        /// 변경 ID
        id: String,
    },

    /// 차이 보기
    Diff {
        /// 변경 ID
        id: String,
        /// 출력 포맷 (unified, side-by-side)
        #[arg(long, default_value = "unified")]
        format: String,
    },

    /// 변경 수정
    Edit {
        /// 변경 ID
        id: String,
        /// 추가할 스펙 ID
        #[arg(long, value_delimiter = ',')]
        add_spec: Vec<String>,
        /// 제거할 스펙 ID
        #[arg(long, value_delimiter = ',')]
        remove_spec: Vec<String>,
        /// 설명 업데이트
        #[arg(short, long)]
        description: Option<String>,
        /// 영향도 업데이트
        #[arg(long)]
        impact: Option<String>,
    },
}

/// Change 명령어 핸들러
pub fn handle_change(action: ChangeAction) -> Result<(), String> {
    match action {
        ChangeAction::Create { title, specs, reason, description } => {
            crud::handle_create(&title, &specs, &reason, description)?;
            Ok(())
        }
        ChangeAction::List { status, all, json } => {
            crud::handle_list(status, all, json)
        }
        ChangeAction::Show { id, full } => {
            crud::handle_show(&id, full)
        }
        ChangeAction::Status { id, new_status, message } => {
            workflow::handle_status(&id, &new_status, message)
        }
        ChangeAction::Apply { id, dry_run, force } => {
            archive::handle_apply(&id, dry_run, force)
        }
        ChangeAction::Archive { id } => {
            archive::handle_archive(&id)
        }
        ChangeAction::Validate { id } => {
            archive::handle_validate(&id)
        }
        ChangeAction::Diff { id, format } => {
            delta::handle_diff(&id, &format)
        }
        ChangeAction::Edit { id, add_spec, remove_spec, description, impact } => {
            workflow::handle_edit(&id, &add_spec, &remove_spec, description, impact)
        }
    }
}
