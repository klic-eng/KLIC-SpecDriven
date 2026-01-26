//! 한국 AI 기본법 준수 검사 명령어
//!
//! 2026-01-22 시행 한국 AI 기본법 준수 여부를 검사합니다.

pub mod types;
pub mod check;
pub mod scan;
pub mod report;

pub use types::ComplianceAction;

use check::*;
use scan::*;
use report::*;

pub fn handle_compliance(action: ComplianceAction) -> Result<(), String> {
    match action {
        ComplianceAction::Check { file } => handle_check(&file),
        ComplianceAction::Pii { file } => handle_pii_check(&file),
        ComplianceAction::Deepfake => handle_deepfake_check(),
        ComplianceAction::Beginner => handle_beginner_check(),
        ComplianceAction::Office => handle_office_checklist(),
        ComplianceAction::Creator => handle_creator_checklist(),
        ComplianceAction::Scan { path, verbose } => handle_scan(&path, verbose),
        ComplianceAction::Project { verbose } => handle_project(verbose),
        ComplianceAction::Report { name, output } => handle_report(name, output),
    }
}
