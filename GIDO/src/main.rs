//! GIDO CLI - Spec-Driven Development Tool
//!
//! Entry point for the GIDO CLI application.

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

// HADA 3단계 검토
mod hada_types;
mod hada_agents;

use clap::Parser;
use cli::Cli;
use colored::Colorize;


/// Helper to convert String error to Box<dyn Error>
fn map_string_error(e: String) -> Box<dyn std::error::Error> {
    Box::new(std::io::Error::new(std::io::ErrorKind::Other, e))
}

/// Helper to convert anyhow error to Box<dyn Error>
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

/// Run command matching (separated for better organization)
fn run_match(command: cli::Commands) {
    

    let result = match command {
        cli::Commands::Spec { action } => commands::spec::handle_spec(action)
            .map_err(map_string_error),

        // Gap Analysis
        cli::Commands::Gap { action } => commands::gap::handle_gap(action)
            .map_err(map_string_error),

        // Reverse Engineering
        cli::Commands::Reverse { action } => commands::reverse::handle_reverse(action)
            .map_err(map_string_error),

        // Impact Analysis
        cli::Commands::Impact { action } => commands::impact::handle_impact(action)
            .map_err(map_string_error),

        // Amen Code Generation
        cli::Commands::Amen { args } => commands::amen::handle_amen(args)
            .map_err(map_string_error),

        cli::Commands::Chobo { action } => commands::chobo::handle_chobo(action)
            .map_err(map_string_error),

        // Search
        cli::Commands::Search { action } => commands::search::handle_search(action)
            .map_err(map_string_error),

        // List
        cli::Commands::List { action } => commands::list::handle_list(action)
            .map_err(map_string_error),

        // Export
        cli::Commands::Export { action } => commands::export::handle_export(action)
            .map_err(map_string_error),

        // Autofix
        cli::Commands::Autofix { action } => commands::autofix::handle_autofix(action)
            .map_err(map_string_error),

        // Hooks (Claude Code 호환)
        cli::Commands::Hooks { action } => commands::hooks::handle_hooks(action)
            .map_err(map_string_error),

        // Markdown 저장소
        cli::Commands::Markdown { action } => commands::markdown::handle_markdown(action)
            .map_err(map_string_error),

        // Phase 2: New Hierarchical Commands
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

        // MUSE System
        cli::Commands::Muse { action } => {
            // Create runtime for async commands
            let rt = tokio::runtime::Runtime::new()
                .expect("Failed to create Tokio runtime");
            rt.block_on(async {
                action.run().await
            }).map_err(map_string_error)
        }

        // Web Dashboard
        cli::Commands::Web { action } => commands::web::handle_web(action)
            .map_err(map_string_error),

        // Claude Code Skills
        cli::Commands::Claude { action } => action.execute()
            .map_err(map_anyhow_error),
    };

    // Handle errors
    if let Err(e) = result {
        eprintln!("{} {}", "Error:".red().bold(), e);
        std::process::exit(1);
    }
}
