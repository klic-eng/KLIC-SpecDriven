//! GIDO CLI - 스펙 주도 개발 도구
//!
//! GIDO CLI 애플리케이션의 진입점입니다.

#![allow(dead_code)]

mod analyzers;
mod assistant;
mod cli;
mod commands;
mod compliance;
mod gido_paths;
mod i18n;
mod installers;
mod lex;
mod llm;
mod planning;
mod requirement_ids;
mod reverse;
mod utils;

// HADA 3단계 검토
mod hada_agents;
mod hada_types;

use clap::Parser;
use cli::Cli;
use colored::Colorize;
use std::future::Future;

/// String 에러를 Box<dyn Error>로 변환
fn map_string_error(e: String) -> Box<dyn std::error::Error> {
    Box::new(std::io::Error::other(e))
}

/// anyhow 에러를 Box<dyn Error>로 변환
fn map_anyhow_error(e: anyhow::Error) -> Box<dyn std::error::Error> {
    Box::new(std::io::Error::other(e))
}

fn run_async_command<F>(future: F) -> Result<(), Box<dyn std::error::Error>>
where
    F: Future<Output = Result<(), String>>,
{
    let rt = tokio::runtime::Runtime::new()
        .map_err(|e| map_string_error(format!("Tokio 런타임 생성 실패: {}", e)))?;
    rt.block_on(future).map_err(map_string_error)
}

fn main() {
    // .env 파일 로드 (가장 먼저 실행)
    dotenvy::dotenv().ok();

    let cli = Cli::parse();

    // 서브커맨드 없으면 스펙 목록 보기
    let command = cli.command.unwrap_or(cli::Commands::Spec {
        action: crate::commands::spec::SpecAction::List {
            verbose: false,
            filter: None,
        },
    });

    if should_print_logo(&command) {
        cli::print_logo();
    }

    // Core Commands
    run_match(command);
}

/// 명령어 매칭 실행 (코드 정리를 위해 분리)
fn run_match(command: cli::Commands) {
    let result = match command {
        cli::Commands::Spec { action } => {
            commands::spec::handle_spec(action).map_err(map_string_error)
        }

        // Hooks (Claude Code 호환)
        cli::Commands::Hooks { action } => {
            commands::hooks::handle_hooks(action).map_err(map_string_error)
        }

        // Markdown 저장소
        cli::Commands::Markdown { action } => {
            commands::markdown::handle_markdown(action).map_err(map_string_error)
        }

        // 계층형 명령어 (Development)
        cli::Commands::Code { action } => {
            commands::code::handle_code(action).map_err(map_string_error)
        }
        cli::Commands::Check { action } => {
            commands::check::handle_check(action).map_err(map_string_error)
        }
        cli::Commands::Analyze { action } => {
            commands::analyze::handle_analyze(action).map_err(map_string_error)
        }
        cli::Commands::Util { action } => {
            commands::util::handle_util(action).map_err(map_string_error)
        }

        // 프로젝트 관리
        cli::Commands::Project { action } => {
            commands::project::handle_project(action).map_err(map_string_error)
        }
        cli::Commands::Tools { action } => {
            commands::tools::handle_tools(action).map_err(map_string_error)
        }

        // MUSE 시스템
        cli::Commands::Muse { action } => {
            // 비동기 명령어를 위한 런타임 생성
            run_async_command(async { action.run().await })
        }

        // 웹 대시보드
        cli::Commands::Web { action } => {
            commands::web::handle_web(action).map_err(map_string_error)
        }

        // Claude Code 스킬
        cli::Commands::Claude { action } => action.execute().map_err(map_anyhow_error),

        // Auth (OAuth 인증)
        cli::Commands::Auth { action } => {
            commands::auth::handle_auth(action).map_err(map_string_error)
        }

        // Sponte (자율 실험 루프)
        cli::Commands::Sponte { action } => {
            commands::sponte::handle_sponte(action).map_err(map_string_error)
        }

        // Copula (지식 그래프)
        cli::Commands::Copula { action } => run_async_command(async { action.run().await }),

        cli::Commands::Lex { action } => {
            commands::lex::handle_lex(action).map_err(map_string_error)
        }

        // Harness: scalar-loop invariant enforcement
        cli::Commands::Harness { action } => {
            commands::harness::handle_harness(action).map_err(map_string_error)
        }
    };

    // 에러 처리
    if let Err(e) = result {
        eprintln!("{} {}", "오류:".red().bold(), e);
        std::process::exit(1);
    }
}

fn should_print_logo(command: &cli::Commands) -> bool {
    match command {
        cli::Commands::Project {
            action: crate::commands::project::ProjectAction::Workflow { .. },
        } => false,
        cli::Commands::Analyze {
            action: crate::commands::analyze::AnalyzeAction::Discover { json: true, .. },
        } => false,
        cli::Commands::Analyze {
            action: crate::commands::analyze::AnalyzeAction::Gap { json: true, .. },
        } => false,
        cli::Commands::Analyze {
            action: crate::commands::analyze::AnalyzeAction::Mapping { format, .. },
        } if format == "json" => false,
        cli::Commands::Muse {
            action: crate::commands::muse::MuseCommand::Analyze { json: true, .. },
        } => false,
        cli::Commands::Copula {
            action:
                crate::commands::copula::CopulaAction::Search { json: true, .. }
                | crate::commands::copula::CopulaAction::Health { json: true }
                | crate::commands::copula::CopulaAction::Stats { json: true }
                | crate::commands::copula::CopulaAction::Index { json: true }
                | crate::commands::copula::CopulaAction::Gaps { json: true }
                | crate::commands::copula::CopulaAction::Analysis { json: true }
                | crate::commands::copula::CopulaAction::Export { json: true, .. }
                | crate::commands::copula::CopulaAction::Diff { json: true }
                | crate::commands::copula::CopulaAction::Explain { json: true, .. },
        } => false,
        cli::Commands::Sponte {
            action: crate::commands::sponte::SponteAction::Report { jsonl: true, .. },
        } => false,
        cli::Commands::Check {
            action:
                crate::commands::check::CheckAction::Gate {
                    action: crate::commands::quality_gates::GateAction::Check { json: true, .. },
                },
        } => false,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_async_command_returns_success() {
        let result = run_async_command(async { Ok(()) });

        assert!(result.is_ok());
    }

    #[test]
    fn run_async_command_maps_async_errors() {
        let result = run_async_command(async { Err("boom".to_string()) });

        assert!(result.is_err());
    }

    #[test]
    fn should_not_print_logo_for_copula_json() {
        let command = cli::Commands::Copula {
            action: crate::commands::copula::CopulaAction::Health { json: true },
        };

        assert!(!should_print_logo(&command));
    }

    #[test]
    fn should_not_print_logo_for_analyze_mapping_json() {
        let command = cli::Commands::Analyze {
            action: crate::commands::analyze::AnalyzeAction::Mapping {
                action: None,
                spec_arg: None,
                spec: Some("workplatform-backend".to_string()),
                code: None,
                requirement: None,
                format: "json".to_string(),
                output: None,
            },
        };

        assert!(!should_print_logo(&command));
    }

    #[test]
    fn should_not_print_logo_for_sponte_jsonl_report() {
        let command = cli::Commands::Sponte {
            action: crate::commands::sponte::SponteAction::Report {
                track: None,
                project: None,
                jsonl: true,
            },
        };

        assert!(!should_print_logo(&command));
    }

    #[test]
    fn should_not_print_logo_for_quality_gate_json() {
        let command = cli::Commands::Check {
            action: crate::commands::check::CheckAction::Gate {
                action: crate::commands::quality_gates::GateAction::Check {
                    path: ".".to_string(),
                    strict: false,
                    min_trust: None,
                    min_coverage: None,
                    max_critical: None,
                    max_high: None,
                    json: true,
                    continue_on_fail: false,
                },
            },
        };

        assert!(!should_print_logo(&command));
    }

    #[test]
    fn should_not_print_logo_for_analyze_gap_json() {
        let command = cli::Commands::Analyze {
            action: crate::commands::analyze::AnalyzeAction::Gap {
                spec: "demo".to_string(),
                output: None,
                verbose: false,
                flat: false,
                json: true,
            },
        };

        assert!(!should_print_logo(&command));
    }

    #[test]
    fn should_not_print_logo_for_muse_analyze_json() {
        let command = cli::Commands::Muse {
            action: crate::commands::muse::MuseCommand::Analyze {
                confidence: 0.5,
                jaccard: 0.3,
                support: 2,
                json: true,
            },
        };

        assert!(!should_print_logo(&command));
    }
}
