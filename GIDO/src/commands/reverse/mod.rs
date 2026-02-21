//! Reverse Engineering - 레거시 코드 → 스펙 자동 추출
//!
//! 기존 코드베이스를 분석하여 EARS 형식의 requirements.md를 자동 생성합니다.

pub mod advanced;
pub mod binary;
pub mod helpers;
pub mod review;
pub mod scan;
pub mod types;

pub use types::ReverseAction;

use binary::handle_binary;
use helpers::handle_languages;
use review::{handle_approve, handle_finalize, handle_review};
use scan::handle_scan;

/// Reverse 명령어 핸들러
pub fn handle_reverse(action: ReverseAction) -> Result<(), String> {
    match action {
        ReverseAction::Scan {
            path,
            name,
            output,
            min_confidence,
            english,
            verbose,
            extract_only,
            merge,
            show_domains,
            detailed_confidence,
        } => handle_scan(
            &path,
            name.as_deref(),
            output.as_deref(),
            min_confidence,
            english,
            verbose,
            extract_only,
            merge,
            show_domains,
            detailed_confidence,
        ),
        ReverseAction::Binary {
            file,
            name,
            output,
            strings,
            imports,
            exports,
            sections,
            all,
            graph,
            pdf,
            verbose,
            rizin,
            no_rizin,
            cfg,
            disasm,
            hexdump,
            xrefs,
            format,
        } => handle_binary(
            &file,
            name.as_deref(),
            output.as_deref(),
            strings || all,
            imports || all,
            exports || all,
            sections || all,
            graph,
            pdf,
            verbose,
            rizin,
            no_rizin,
            cfg.as_deref(),
            disasm.as_deref(),
            hexdump.as_deref(),
            xrefs.as_deref(),
            &format,
        ),
        ReverseAction::Review { name } => handle_review(name.as_deref()),
        ReverseAction::Approve { name } => handle_approve(&name),
        ReverseAction::Finalize { name } => handle_finalize(name.as_deref()),
        ReverseAction::Languages => handle_languages(),
    }
}
