//! Util 명령어 - 유틸리티 (new hierarchical command)

use clap::Subcommand;

/// Util 액션
#[derive(Subcommand, Clone)]
pub enum UtilAction {
    /// 검색
    Search {
        /// 검색 키워드
        keyword: String,

        /// 특정 스펙에서만 검색
        #[arg(short, long)]
        spec: Option<String>,

        /// requirements에서 검색
        #[arg(long)]
        in_requirements: bool,

        /// design에서 검색
        #[arg(long)]
        in_design: bool,

        /// tasks에서 검색
        #[arg(long)]
        in_tasks: bool,

        /// 한국어 검색 (초성 + 형태소)
        #[arg(long)]
        korean: bool,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,
    },
    /// 목록 조회
    List {
        /// 조회 대상 (specs, mappings, etc.)
        #[arg(default_value = "specs")]
        target: String,

        /// 상세 정보 표시
        #[arg(short, long)]
        verbose: bool,
    },
    /// 내보내기
    Export {
        /// 내보낼 스펙
        spec: Option<String>,

        /// 출력 형식 (json, markdown, html, csv)
        #[arg(short, long, default_value = "markdown")]
        format: String,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,
    },
    /// 감시 모드
    Watch {
        /// 감시할 경로
        #[arg(default_value = "src")]
        path: String,

        /// 디바운스 시간 (ms)
        #[arg(long, default_value = "300")]
        debounce_ms: u64,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
}

/// Util 명령어 핸들러
pub fn handle_util(action: UtilAction) -> Result<(), String> {
    match action {
        UtilAction::Search {
            keyword,
            spec,
            in_requirements: _,
            in_design: _,
            in_tasks: _,
            korean,
            output: _,
        } => {
            // Map to Query action - basic keyword search
            super::search::handle_search(super::search::SearchAction::Query {
                keyword,
                ignore_case: true,
                regex: false,
                spec,
                context: 2,
                korean,
            })
        }
        UtilAction::List { target: _, verbose } => {
            // Map to All action
            super::list::handle_list(super::list::ListAction::All {
                verbose,
                json: false,
                status: None,
            })
        }
        UtilAction::Export {
            spec,
            format,
            output,
        } => {
            // Map to appropriate export action based on format
            match format.as_str() {
                "html" => super::export::handle_export(super::export::ExportAction::Html {
                    name: spec,
                    output,
                    theme: "light".to_string(),
                    theme_name: "default".to_string(),
                    toc: false,
                }),
                "json" => super::export::handle_export(super::export::ExportAction::Json {
                    name: spec,
                    output,
                    pretty: true,
                }),
                "csv" => super::export::handle_export(super::export::ExportAction::Csv {
                    name: spec,
                    output,
                    delimiter: ",".to_string(),
                }),
                _ => super::export::handle_export(super::export::ExportAction::Markdown {
                    name: spec.unwrap_or_else(|| "all".to_string()),
                    output,
                    toc: false,
                }),
            }
        }
        UtilAction::Watch {
            path,
            debounce_ms,
            verbose,
        } => super::watch::handle_watch(super::watch::WatchAction::Start {
            path,
            spec: None,
            auto_analyze: false,
            debounce: debounce_ms,
            verbose,
        }),
    }
}
