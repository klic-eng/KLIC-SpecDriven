//! GIDO CLI - 스펙 주도 개발 도구
//!
//! GIDO CLI 애플리케이션의 진입점입니다.

#![allow(dead_code)]

mod cli;
mod gido_paths;
mod utils;
mod installers;
mod commands;
mod compliance;
mod analyzers;
mod reverse;
mod llm;
mod assistant;
mod i18n;

// HADA 3단계 검토
mod hada_types;
mod hada_agents;

use clap::Parser;
use cli::Cli;
use colored::Colorize;


/// String 에러를 Box<dyn Error>로 변환
fn map_string_error(e: String) -> Box<dyn std::error::Error> {
    Box::new(std::io::Error::new(std::io::ErrorKind::Other, e))
}

/// anyhow 에러를 Box<dyn Error>로 변환
fn map_anyhow_error(e: anyhow::Error) -> Box<dyn std::error::Error> {
    Box::new(std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
}

fn main() {
    // .env 파일 로드 (가장 먼저 실행)
    dotenvy::dotenv().ok();

    let cli = Cli::parse();

    // 서브커맨드 없으면 스펙 목록 보기
    let command = cli.command.unwrap_or(cli::Commands::Spec {
        action: crate::commands::spec::SpecAction::List {
            verbose: false,
        }
    });

    // Hook 커맨드는 로고 출력 안함 (JSON 출력만)
    if !matches!(command, cli::Commands::Project { action: crate::commands::project::ProjectAction::Workflow { .. } }) {
        cli::print_logo();
    }

    // Core Commands
    run_match(command);
}

/// 명령어 매칭 실행 (코드 정리를 위해 분리)
fn run_match(command: cli::Commands) {


    let result = match command {
        cli::Commands::Spec { action } => commands::spec::handle_spec(action)
            .map_err(map_string_error),

        // 갭 분석
        cli::Commands::Gap { action } => commands::gap::handle_gap(action)
            .map_err(map_string_error),

        // 리버스 엔지니어링
        cli::Commands::Reverse { action } => commands::reverse::handle_reverse(action)
            .map_err(map_string_error),

        // 영향 분석
        cli::Commands::Impact { action } => commands::impact::handle_impact(action)
            .map_err(map_string_error),

        // Amen 코드 생성
        cli::Commands::Amen { args } => commands::amen::handle_amen(args)
            .map_err(map_string_error),

        cli::Commands::Chobo { action } => commands::chobo::handle_chobo(action)
            .map_err(map_string_error),

        // 검색
        cli::Commands::Search { action } => commands::search::handle_search(action)
            .map_err(map_string_error),

        // 목록
        cli::Commands::List { action } => commands::list::handle_list(action)
            .map_err(map_string_error),

        // 내보내기
        cli::Commands::Export { action } => commands::export::handle_export(action)
            .map_err(map_string_error),

        // 자동 수정
        cli::Commands::Autofix { action } => commands::autofix::handle_autofix(action)
            .map_err(map_string_error),

        // Hooks (Claude Code 호환)
        cli::Commands::Hooks { action } => commands::hooks::handle_hooks(action)
            .map_err(map_string_error),

        // Markdown 저장소
        cli::Commands::Markdown { action } => commands::markdown::handle_markdown(action)
            .map_err(map_string_error),

        // 2단계: 새로운 계층형 명령어
        cli::Commands::Code { action } => commands::code::handle_code(action)
            .map_err(map_string_error),
        cli::Commands::Check { action } => commands::check::handle_check(action)
            .map_err(map_string_error),
        cli::Commands::Analyze { action } => commands::analyze::handle_analyze(action)
            .map_err(map_string_error),
        cli::Commands::Project { action } => commands::project::handle_project(action)
            .map_err(map_string_error),
        cli::Commands::Tools { action } => commands::tools::handle_tools(action)
            .map_err(map_string_error),
        cli::Commands::Util { action } => commands::util::handle_util(action)
            .map_err(map_string_error),

        // MUSE 시스템
        cli::Commands::Muse { action } => {
            // 비동기 명령어를 위한 런타임 생성
            let rt = tokio::runtime::Runtime::new()
                .expect("Tokio 런타임 생성 실패");
            rt.block_on(async {
                action.run().await
            }).map_err(map_string_error)
        }

        // 웹 대시보드
        cli::Commands::Web { action } => commands::web::handle_web(action)
            .map_err(map_string_error),

        // Claude Code 스킬
        cli::Commands::Claude { action } => action.execute()
            .map_err(map_anyhow_error),

        // Auth (OAuth 인증)
        cli::Commands::Auth { action } => commands::auth::handle_auth(action)
            .map_err(map_string_error),
    };

    // 에러 처리
    if let Err(e) = result {
        eprintln!("{} {}", "오류:".red().bold(), e);
        std::process::exit(1);
    }
}
