//! Code 명령어 - 코드 관리 (new hierarchical command)
//!
//! amen → code create migration target

use clap::Subcommand;
use colored::Colorize;

/// Code 액션
#[derive(Subcommand, Clone)]
pub enum CodeAction {
    /// 스펙에서 코드 생성 (amen → code create)
    Create {
        /// 스펙 이름
        spec: String,

        /// TDD 모드 (테스트 먼저 생성)
        #[arg(long)]
        tdd: bool,

        /// 자동 반복 개선
        #[arg(long)]
        iterate: bool,

        /// 최대 반복 횟수 (기본: 3)
        #[arg(long, default_value = "3")]
        max_iterations: u32,

        /// 목표 매치율 (기본: 90)
        #[arg(long, default_value = "90")]
        target_rate: u32,

        /// 출력 디렉토리 (기본: src/)
        #[arg(short, long, default_value = "src")]
        output: String,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,

        /// 드라이런 모드
        #[arg(long)]
        dry_run: bool,
    },
    /// 코드 경로 분석
    Analyze {
        /// 분석할 코드 경로
        path: String,
    },
    /// 코드 검토
    Review {
        /// 검토 대상 (None이면 전체)
        target: Option<String>,
    },
    /// 코드 수정 (autofix → code fix)
    Fix {
        /// 스펙 이름 (없으면 전체)
        #[arg(short, long)]
        name: Option<String>,

        /// 목표 매치율
        #[arg(long)]
        until: Option<u32>,
    },
    /// 코드 품질 검사
    Quality {
        /// 검사할 코드 경로
        path: String,
    },
}

/// Code 명령어 핸들러
pub fn handle_code(action: CodeAction) -> Result<(), String> {
    match action {
        CodeAction::Create { spec, tdd, iterate, max_iterations, target_rate, output, verbose, dry_run } => {
            // TIP: Guide users to Claude Code Skills for better LLM context
            eprintln!("\n{}", "TIP: For better LLM context, use Claude Code Skill instead:".yellow());
            eprintln!("     {}\n", "/gido:code:create".cyan());
            // Call existing amen handler
            super::amen::handle_amen(super::amen::AmenArgs {
                name: spec.clone(),
                tdd,
                iterate,
                max_iterations,
                target_rate,
                output,
                verbose,
                dry_run,
                status: false,
                list: false,
            })
        }
        CodeAction::Analyze { path } => {
            println!("  코드 분석: {}", path);
            println!("  이 기능은 추후 구현 예정입니다.");
            Ok(())
        }
        CodeAction::Review { target } => {
            // TIP: Guide users to Claude Code Skills for interactive review
            eprintln!("\n{}", "TIP: For interactive review, use Claude Code Skill instead:".yellow());
            eprintln!("     {}\n", "/gido:code:review".cyan());
            match target {
                Some(t) => println!("  코드 검토: {}", t),
                None => println!("  전체 코드 검토"),
            }
            println!("  이 기능은 추후 구현 예정입니다.");
            Ok(())
        }
        CodeAction::Fix { name, until } => {
            // TIP: Guide users to Claude Code Skills for AI-powered fixes
            eprintln!("\n{}", "TIP: For AI-powered fixes, use Claude Code Skill instead:".yellow());
            eprintln!("     {}\n", "/gido:code:fix".cyan());
            super::autofix::handle_autofix(super::autofix::AutoFixAction::Fix {
                name,
                until,
                threshold: None,
                max_iterations: 5,
                evaluator: super::autofix::EvaluatorType::Gap,
                evaluator_weights: None,
                dry_run: false,
                verbose: false,
                output: None,
            })
        }
        CodeAction::Quality { path } => {
            super::quality::handle_quality(super::quality::QualityAction::Check {
                path,
                max_complexity: 10,
                verbose: false,
            })
        }
    }
}
