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

use clap::Parser;
use cli::Cli;
use colored::Colorize;

use commands::*;

/// Helper to convert String error to Box<dyn Error>
fn map_string_error(e: String) -> Box<dyn std::error::Error> {
    Box::new(std::io::Error::new(std::io::ErrorKind::Other, e))
}

fn main() {
    let cli = Cli::parse();

    // 서브커맨드 없으면 웹 대시보드 자동 시작 (포그라운드)
    let command = cli.command.unwrap_or(cli::Commands::Web {
        action: commands::web::WebAction::Start {
            port: 5555,
            host: "127.0.0.1".to_string(),
            open: true,
            background: false,
        }
    });

    // Hook 커맨드는 로고 출력 안함 (JSON 출력만)
    if !matches!(command, cli::Commands::Hook { .. }) {
        cli::print_logo();
    }

    // Core Commands
    run_match(command);
}

/// Run command matching (separated for better organization)
fn run_match(command: cli::Commands) {
    use utils::warn_deprecated;

    let result = match command {
        cli::Commands::Init { name, scope, global, force, clean, platform, dev } => {
            let mode = if clean {
                commands::init::InitMode::Clean
            } else if force {
                commands::init::InitMode::Force
            } else {
                commands::init::InitMode::Merge
            };
            let actual_scope = if global {
                commands::init::InstallScope::Global
            } else if let Some(s) = scope {
                s
            } else {
                commands::init::prompt_scope_selection()
            };
            commands::init::init_project(&name, mode, actual_scope, &platform, dev)
        }

        cli::Commands::Browser { action } => commands::browser::handle_browser(action),
        cli::Commands::Tool { action } => commands::tool::handle_tool(action)
            .map_err(map_string_error),
        cli::Commands::Update { action } => commands::update::handle_update(action),
        cli::Commands::Changelog { action } => commands::update::handle_changelog(action),
        cli::Commands::Deps { action } => commands::deps::handle_deps(action),

        cli::Commands::Compliance { action } => {
            warn_deprecated("gido compliance", "gido check compliance");
            commands::compliance::handle_compliance(action).map_err(map_string_error)
        }

        cli::Commands::Spec { action } => commands::spec::handle_spec(action)
            .map_err(map_string_error),
        cli::Commands::Status => commands::status::handle_status()
            .map_err(map_string_error),
        cli::Commands::Start => commands::start::handle_start()
            .map_err(map_string_error),
        cli::Commands::Hook { action } => commands::hook::handle_hook(action),

        cli::Commands::Gap { action } => {
            warn_deprecated("gido gap", "gido analyze gap");
            commands::gap::handle_gap(action).map_err(map_string_error)
        }

        cli::Commands::Reverse { action } => {
            warn_deprecated("gido reverse", "gido analyze reverse");
            commands::reverse::handle_reverse(action).map_err(map_string_error)
        }

        cli::Commands::Impact { action } => {
            warn_deprecated("gido impact", "gido analyze impact");
            commands::impact::handle_impact(action).map_err(map_string_error)
        }

        cli::Commands::Watch { action } => commands::watch::handle_watch(action)
            .map_err(map_string_error),
        cli::Commands::Ci { action } => commands::ci::handle_ci(action)
            .map_err(map_string_error),
        cli::Commands::Lsp { action } => commands::lsp::handle_lsp(action)
            .map_err(map_string_error),

        cli::Commands::Amen(args) => {
            warn_deprecated("gido amen", "gido code create");
            commands::amen::handle_amen(args).map_err(map_string_error)
        }

        cli::Commands::Skill(args) => commands::skill::handle_skill(args)
            .map_err(map_string_error),

        // Domain & Change
        cli::Commands::Domain { action } => commands::domain::handle_domain(action)
            .map_err(map_string_error),
        cli::Commands::Change { action } => commands::change::handle_change(action)
            .map_err(map_string_error),

        // Phase 2: Plugin → CLI 동기화
        cli::Commands::Plan { action } => commands::plan::handle_plan(action)
            .map_err(map_string_error),
        cli::Commands::Validate { action } => commands::validate::handle_validate(action)
            .map_err(map_string_error),
        cli::Commands::Progress { action } => commands::progress::handle_progress(action)
            .map_err(map_string_error),
        cli::Commands::Dev { action } => commands::dev::handle_dev(action)
            .map_err(map_string_error),
        cli::Commands::Fix { action } => commands::fix::handle_fix(action)
            .map_err(map_string_error),
        cli::Commands::Idea { action } => commands::idea::handle_idea(action)
            .map_err(map_string_error),

        cli::Commands::Quality { action } => {
            warn_deprecated("gido quality", "gido check quality");
            commands::quality::handle_quality(action).map_err(map_string_error)
        }

        cli::Commands::Phase { action } => commands::phase::handle_phase(action)
            .map_err(map_string_error),
        cli::Commands::Chobo { action } => commands::chobo::handle_chobo(action)
            .map_err(map_string_error),

        // Phase 3: sdd-tool 유틸리티
        cli::Commands::Sync { action } => {
            warn_deprecated("gido sync", "gido analyze sync");
            commands::sync::handle_sync(action).map_err(map_string_error)
        }

        cli::Commands::Diff { action } => {
            warn_deprecated("gido diff", "gido analyze diff");
            commands::diff::handle_diff(action).map_err(map_string_error)
        }

        cli::Commands::Search { action } => {
            warn_deprecated("gido search", "gido util search");
            commands::search::handle_search(action).map_err(map_string_error)
        }

        cli::Commands::List { action } => {
            warn_deprecated("gido list", "gido util list");
            commands::list::handle_list(action).map_err(map_string_error)
        }

        cli::Commands::Export { action } => {
            warn_deprecated("gido export", "gido util export");
            commands::export::handle_export(action).map_err(map_string_error)
        }

        cli::Commands::Template { action } => commands::template::handle_template(action)
            .map_err(map_string_error),

        cli::Commands::Autofix { action } => {
            warn_deprecated("gido autofix", "gido code fix");
            commands::autofix::handle_autofix(action).map_err(map_string_error)
        }

        cli::Commands::Mapping { action } => commands::mapping::handle_mapping(action)
            .map_err(map_string_error),

        // Phase Web
        cli::Commands::Web { action } => commands::web::handle_web(action)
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
    };

    // Handle errors
    if let Err(e) = result {
        eprintln!("{} {}", "Error:".red().bold(), e);
        std::process::exit(1);
    }
}
