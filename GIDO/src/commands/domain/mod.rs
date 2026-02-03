//! Domain 관리 명령어
//!
//! 스펙을 논리적 도메인으로 그룹화하고 의존성 그래프를 관리합니다.

use clap::Subcommand;

pub mod types;
pub mod helpers;
pub mod crud;
pub mod links;
pub mod graph;
pub mod context;

/// Domain 액션
#[derive(Subcommand, Clone)]
pub enum DomainAction {
    /// 새 도메인 생성
    Create {
        /// 도메인 ID (영문, 숫자, 하이픈)
        id: String,
        /// 도메인 설명
        #[arg(short, long)]
        description: String,
    },

    /// 도메인 목록 조회
    List {
        /// 상세 정보 표시
        #[arg(short, long)]
        verbose: bool,
        /// JSON 출력
        #[arg(long)]
        json: bool,
    },

    /// 도메인 상세 정보
    Show {
        /// 도메인 ID
        id: String,
    },

    /// 도메인 삭제
    Delete {
        /// 도메인 ID
        id: String,
        /// 연결된 스펙이 있어도 강제 삭제
        #[arg(long)]
        force: bool,
    },

    /// 도메인 이름 변경
    Rename {
        /// 기존 도메인 ID
        old: String,
        /// 새 도메인 ID
        new: String,
    },

    /// 스펙을 도메인에 연결
    Link {
        /// 도메인 ID
        domain: String,
        /// 연결할 스펙 ID 목록
        #[arg(required = true)]
        specs: Vec<String>,
    },

    /// 스펙 연결 해제
    Unlink {
        /// 도메인 ID
        domain: String,
        /// 해제할 스펙 ID 목록
        #[arg(required = true)]
        specs: Vec<String>,
    },

    /// 도메인 의존성 추가
    Depends {
        /// 소스 도메인 ID (의존하는 쪽)
        source: String,
        /// 타겟 도메인 ID (의존 대상)
        target: String,
        /// 의존성 타입 [uses, extends, implements]
        #[arg(short = 't', long, default_value = "uses")]
        dep_type: String,
        /// 의존성 설명
        #[arg(short, long)]
        description: Option<String>,
    },

    /// 도메인 의존성 제거
    Undepends {
        /// 소스 도메인 ID
        source: String,
        /// 타겟 도메인 ID
        target: String,
    },

    /// 의존성 그래프 생성
    Graph {
        /// 출력 포맷 [mermaid, dot, json]
        #[arg(short, long, default_value = "mermaid")]
        format: String,
        /// 출력 파일 (미지정 시 stdout)
        #[arg(short, long)]
        output: Option<String>,
    },

    /// 도메인 구조 검증 (사이클, 고아 스펙 등)
    Validate,

    /// 활성 도메인 전환
    Switch {
        /// 활성화할 도메인 ID 목록
        domains: Vec<String>,
        /// 컨텍스트 초기화
        #[arg(long)]
        clear: bool,
    },

    /// 현재 컨텍스트 표시
    Context,
}

/// Domain 명령어 핸들러
pub fn handle_domain(action: DomainAction) -> Result<(), String> {
    match action {
        DomainAction::Create { id, description } => {
            crud::handle_create(&id, &description)
        }
        DomainAction::List { verbose, json } => {
            crud::handle_list(verbose, json)
        }
        DomainAction::Show { id } => {
            crud::handle_show(&id)
        }
        DomainAction::Delete { id, force } => {
            crud::handle_delete(&id, force)
        }
        DomainAction::Rename { old, new } => {
            crud::handle_rename(&old, &new)
        }
        DomainAction::Link { domain, specs } => {
            links::handle_link(&domain, &specs)
        }
        DomainAction::Unlink { domain, specs } => {
            links::handle_unlink(&domain, &specs)
        }
        DomainAction::Depends { source, target, dep_type, description } => {
            links::handle_depends(&source, &target, &dep_type, description)
        }
        DomainAction::Undepends { source, target } => {
            links::handle_remove_dependency(&source, &target)
        }
        DomainAction::Graph { format, output } => {
            graph::handle_graph(&format, output.as_deref())
        }
        DomainAction::Validate => {
            graph::handle_validate()
        }
        DomainAction::Switch { domains, clear } => {
            context::handle_switch(&domains, clear)
        }
        DomainAction::Context => {
            context::handle_context()
        }
    }
}
