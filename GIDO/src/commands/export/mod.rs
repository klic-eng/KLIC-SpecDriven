//! Export - 스펙 내보내기 모듈
//!
//! 스펙을 다양한 형식으로 내보냅니다.
//! GIDO Style ID: G-FUN-*, G-OPS-*, G-BIZ-*, G-DAT-*
//! EARS 형식: WHEN [조건] THE SYSTEM SHALL [행동] (MUST/SHOULD/MAY)
//!
//! 서브커맨드:
//! - html: HTML 형식 (pulldown-cmark 기반, Mermaid.js 지원)
//! - json: JSON 형식
//! - markdown: Markdown 병합
//! - csv: CSV 요구사항 목록

use clap::Subcommand;

pub mod types;
pub mod theme;
pub mod helpers;
pub mod html;
pub mod json;
pub mod markdown;
pub mod csv;

/// Export 액션
#[derive(Subcommand, Clone)]
pub enum ExportAction {
    /// HTML로 내보내기
    Html {
        /// 스펙 이름 (없으면 전체)
        name: Option<String>,

        /// 출력 파일/디렉토리
        #[arg(short, long)]
        output: Option<String>,

        /// 색상 모드 (light, dark)
        #[arg(long, default_value = "light")]
        theme: String,

        /// 테마 이름 (.gido/themes/ 디렉토리에서 로드)
        #[arg(long, default_value = "default")]
        theme_name: String,

        /// TOC 포함
        #[arg(long)]
        toc: bool,
    },
    /// JSON으로 내보내기
    Json {
        /// 스펙 이름 (없으면 전체)
        name: Option<String>,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,

        /// 들여쓰기 (pretty print)
        #[arg(long)]
        pretty: bool,
    },
    /// Markdown 병합
    Markdown {
        /// 스펙 이름
        name: String,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,

        /// TOC (목차) 포함
        #[arg(long)]
        toc: bool,
    },
    /// CSV 요구사항 목록
    Csv {
        /// 스펙 이름 (없으면 전체)
        name: Option<String>,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,

        /// 구분자 (기본: ,)
        #[arg(long, default_value = ",")]
        delimiter: String,
    },
}

/// Export 명령어 핸들러
pub fn handle_export(action: ExportAction) -> Result<(), String> {
    match action {
        ExportAction::Html { name, output, theme, theme_name, toc } => {
            html::handle_html(name.as_deref(), output.as_deref(), &theme, &theme_name, toc)
        }
        ExportAction::Json { name, output, pretty } => {
            json::handle_json(name.as_deref(), output.as_deref(), pretty)
        }
        ExportAction::Markdown { name, output, toc } => {
            markdown::handle_markdown(&name, output.as_deref(), toc)
        }
        ExportAction::Csv { name, output, delimiter } => {
            csv::handle_csv(name.as_deref(), output.as_deref(), &delimiter)
        }
    }
}
