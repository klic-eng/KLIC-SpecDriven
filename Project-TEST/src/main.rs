//! GIDO CLI - Spec-Driven Development Tool
//!
//! 모듈 구조:
//! - utils: 공통 유틸리티 함수
//! - installers: 설치 관련 모듈 (workflow, tools)
//! - commands: CLI 명령어 처리 (init, browser, tools)

use clap::{Parser, Subcommand};
use colored::Colorize;

// 로고 (수정 금지)
const LOGO: &str = r#"
   ██████╗  ██╗ ██████╗   ██████╗
  ██╔════╝  ██║ ██╔══██╗ ██╔═══██╗
  ██║  ███╗ ██║ ██║  ██║ ██║   ██║
  ██║   ██║ ██║ ██║  ██║ ██║   ██║
  ╚██████╔╝ ██║ ██████╔╝ ╚██████╔╝
   ╚═════╝  ╚═╝ ╚═════╝   ╚═════╝

  Spec-Driven Development CLI
"#;

mod utils;
mod installers;
mod commands;

use commands::{Workflow, BrowserAction, ToolAction, UpdateAction, ChangelogAction, init_project, handle_browser, handle_tool, handle_update, handle_changelog};

#[derive(Parser)]
#[command(name = "gido")]
#[command(author = "KLIC Engineering")]
#[command(version = "0.1.0")]
#[command(about = "GIDO - Spec-Driven Development CLI")]
#[command(long_about = r#"
GIDO - Spec-Driven Development CLI

EARS + RFC 2119 표기법을 사용한 명세 기반 개발 도구입니다.
21가지 질문으로 요구사항을 정의하고, TDD 방식으로 코드를 생성합니다.

사용 예시:
  gido init my-project          새 프로젝트 생성
  gido init . --workflow gsd    현재 디렉토리에 GSD 워크플로우로 초기화
  gido tool list                설치된 도구 목록 확인
  gido browser start            AI 브라우저 자동화 시작
  gido update all               모든 서브모듈 업데이트

자세한 정보: https://github.com/klic-sdd/gido
"#)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 새 프로젝트 초기화
    #[command(long_about = r#"
새 GIDO 프로젝트를 초기화합니다.

.gido/ 디렉토리와 기본 설정 파일들을 생성합니다.
워크플로우 옵션으로 개발 방식을 선택할 수 있습니다.

워크플로우 종류:
  spec (기본)  - EARS + RFC 2119 명세 기반 개발
  gsd          - Get Shit Done 빠른 개발
  moai         - MoAI 멀티 에이전트 개발
  sp           - Superpowers 스킬 기반 개발

예시:
  gido init my-app              my-app 디렉토리에 프로젝트 생성
  gido init .                   현재 디렉토리에 초기화
  gido init my-app -w gsd       GSD 워크플로우로 생성
"#)]
    Init {
        /// 프로젝트 이름 또는 경로 ('.'이면 현재 디렉토리)
        #[arg(default_value = ".")]
        name: String,

        /// 워크플로우 선택 [spec, gsd, moai, sp]
        #[arg(short, long, value_enum, default_value = "spec")]
        workflow: Workflow,
    },

    /// AI 브라우저 자동화 (Playwright 기반)
    #[command(long_about = r#"
AI 기반 브라우저 자동화 도구입니다.

agent-browser를 래핑하여 웹 테스트, 스크래핑, 자동화 작업을 수행합니다.

예시:
  gido browser start            브라우저 세션 시작
  gido browser stop             브라우저 세션 종료
  gido browser status           현재 상태 확인
"#)]
    Browser {
        #[command(subcommand)]
        action: BrowserAction,
    },

    /// 외부 도구 관리 (설치/제거/목록)
    #[command(long_about = r#"
GIDO에서 사용하는 외부 도구들을 관리합니다.

설치 가능한 도구:
  agent-browser    - AI 브라우저 자동화
  toon-rs          - 토큰 최적화 압축 라이브러리

예시:
  gido tool list                설치된 도구 목록
  gido tool install agent-browser   도구 설치
  gido tool remove agent-browser    도구 제거
"#)]
    Tool {
        #[command(subcommand)]
        action: ToolAction,
    },

    /// Git 서브모듈 업데이트
    #[command(long_about = r#"
GIDO 워크플로우 서브모듈을 최신 버전으로 업데이트합니다.

예시:
  gido update all               모든 서브모듈 업데이트
  gido update gsd               GSD 워크플로우만 업데이트
  gido update moai              MoAI 워크플로우만 업데이트
"#)]
    Update {
        #[command(subcommand)]
        action: UpdateAction,
    },

    /// 버전별 변경사항 조회
    #[command(long_about = r#"
GIDO 버전별 변경사항(CHANGELOG)을 조회합니다.

예시:
  gido changelog show           전체 변경사항 보기
  gido changelog latest         최신 버전 변경사항만 보기
"#)]
    Changelog {
        #[command(subcommand)]
        action: ChangelogAction,
    },
}

fn print_logo() {
    println!("{}", LOGO.cyan());
}

fn main() {
    // 로고 출력
    print_logo();

    let cli = Cli::parse();

    match cli.command {
        Commands::Init { name, workflow } => {
            if let Err(e) = init_project(&name, workflow) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Browser { action } => {
            if let Err(e) = handle_browser(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Tool { action } => {
            if let Err(e) = handle_tool(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Update { action } => {
            if let Err(e) = handle_update(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Changelog { action } => {
            if let Err(e) = handle_changelog(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
    }
}
