//! Chobo - 초보자를 위한 간소화 PDCA 방법론
//!
//! ## 명령어
//!
//! 미러링 (gido spec과 동일):
//! - `gido chobo new {name}`      - chobo 스펙 생성
//! - `gido chobo list`            - chobo 프로젝트 목록
//! - `gido chobo status {name}`   - 상태 확인
//! - `gido chobo validate {name}` - 검증
//! - `gido chobo export {name}`   - 내보내기
//! - `gido chobo scan`            - chobo 폴더 스캔
//!
//! Chobo 전용:
//! - `gido chobo next {name}`     - 다음 PDCA 단계 안내
//! - `gido chobo guide`           - 워크플로우 가이드
//! - `gido chobo archive {name}`  - 완료 프로젝트 보관
//! - `gido chobo convert {name}`  - 정식 스펙으로 승격

use clap::Subcommand;

pub mod new;
mod list;
mod status;
pub mod validate;
mod export;
mod scan;
mod next;
mod guide;
mod archive;
mod convert;

/// Chobo 서브커맨드
#[derive(Subcommand, Clone)]
pub enum ChoboAction {
    /// 새 chobo 스펙 생성
    New {
        /// 프로젝트명
        name: String,
    },
    /// chobo 프로젝트 목록
    List {
        /// 상세 정보 표시
        #[arg(short, long)]
        verbose: bool,
    },
    /// chobo 스펙 상태 확인
    Status {
        /// 프로젝트명
        name: String,
    },
    /// chobo 스펙 검증
    Validate {
        /// 프로젝트명 (없으면 전체)
        name: Option<String>,
        /// 엄격 모드
        #[arg(long)]
        strict: bool,
    },
    /// chobo 스펙 내보내기
    Export {
        /// 프로젝트명
        name: String,
        /// 출력 형식 (html, json, md)
        #[arg(short, long, default_value = "html")]
        format: String,
        /// 출력 경로
        #[arg(short, long)]
        output: Option<String>,
    },
    /// chobo 폴더 스캔
    Scan,
    /// 다음 PDCA 단계 안내
    Next {
        /// 프로젝트명
        name: String,
    },
    /// PDCA 워크플로우 가이드
    Guide,
    /// 완료 프로젝트 보관
    Archive {
        /// 프로젝트명
        name: String,
        /// 강제 보관 (미완료여도)
        #[arg(short, long)]
        force: bool,
    },
    /// 정식 스펙으로 승격
    Convert {
        /// 프로젝트명
        name: String,
    },
}

/// chobo 명령어 핸들러
pub fn handle_chobo(action: ChoboAction) -> Result<(), String> {
    match action {
        ChoboAction::New { name } => new::handle_new(&name),
        ChoboAction::List { verbose } => list::handle_list(verbose),
        ChoboAction::Status { name } => status::handle_status(&name),
        ChoboAction::Validate { name, strict } => validate::handle_validate(name.as_deref(), strict),
        ChoboAction::Export { name, format, output } => export::handle_export(&name, &format, output.as_deref()),
        ChoboAction::Scan => scan::handle_scan(),
        ChoboAction::Next { name } => next::handle_next(&name),
        ChoboAction::Guide => guide::handle_guide(),
        ChoboAction::Archive { name, force } => archive::handle_archive(&name, force),
        ChoboAction::Convert { name } => convert::handle_convert(&name),
    }
}

/// Chobo 기본 경로
pub fn chobo_base_dir() -> std::path::PathBuf {
    crate::gido_paths::specs_dir().join("chobo")
}

pub fn chobo_archive_dir() -> std::path::PathBuf {
    crate::gido_paths::specs_dir().join("chobo").join("_archive")
}
