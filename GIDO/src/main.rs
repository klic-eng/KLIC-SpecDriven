//! GIDO CLI - Spec-Driven Development Tool
//!
//! 모듈 구조:
//! - utils: 공통 유틸리티 함수
//! - installers: 설치 관련 모듈 (workflow, tools)
//! - commands: CLI 명령어 처리 (init, browser, tools)
//! - compliance: AI 기본법 준수 모듈 (위험도 평가, 편향성 필터, 워터마크)

use clap::{Parser, Subcommand};
use colored::Colorize;

// 버전 (Cargo.toml에서 가져옴)
const VERSION: &str = env!("CARGO_PKG_VERSION");

// 로고 (수정 금지)
const LOGO: &str = r#"
                                        ╔█╗
   ██████╗  ██╗ ██████╗   ██████╗      ╔█ █╗
  ██╔════╝  ██║ ██╔══██╗ ██╔═══██╗    ╔██ ██╗
  ██║  ███╗ ██║ ██║  ██║ ██║   ██║   ║███ ███║
  ██║   ██║ ██║ ██║  ██║ ██║   ██║    ║██ ██║
  ╚██████╔╝ ██║ ██████╔╝ ╚██████╔╝  ╔████ ████╗
   ╚═════╝  ╚═╝ ╚═════╝   ╚═════╝   ╚═════════╝
"#;

mod utils;
mod installers;
mod commands;
mod compliance;

use commands::{Workflow, InitMode, InstallScope, BrowserAction, ToolAction, UpdateAction, ChangelogAction, DepsAction, ComplianceAction, init_project, handle_browser, handle_tool, handle_update, handle_changelog, handle_deps, handle_compliance};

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
  quick        - Get Shit Done 빠른 개발
  subagent     - Superpowers 스킬 기반 개발
  auto         - MoAI 멀티 에이전트 개발

설치 범위:
  project (기본) - 프로젝트 로컬 설치 (.gido-dev/)
  global         - 글로벌 설치 (~/.gido/)
  both           - 둘 다 설치

플랫폼 (AI 코딩 어시스턴트):
  claude (기본)  - Anthropic Claude Code
  gemini         - Google Gemini CLI
  codex          - OpenAI Codex
  auto           - 기존 폴더 자동 탐색

초기화 모드:
  (기본)       - 누락된 파일만 추가 (스마트 머지)
  --force      - 백업 후 덮어쓰기
  --clean      - 기존 삭제 후 새로 설치

예시:
  gido init my-app                    Claude만 설치 (기본)
  gido init my-app -p gemini          Gemini만 설치
  gido init my-app -p claude,gemini   여러 플랫폼 설치
  gido init my-app -p auto            기존 폴더 자동 탐색
  gido init my-app -w quick           GSD 워크플로우로 생성
  gido init . --force                 기존 설정 백업 후 덮어쓰기
"#)]
    Init {
        /// 프로젝트 이름 또는 경로 ('.'이면 현재 디렉토리)
        #[arg(default_value = ".")]
        name: String,

        /// 워크플로우 선택 [spec, quick, subagent, auto]
        #[arg(short, long, value_enum, default_value = "spec")]
        workflow: Workflow,

        /// 설치 범위 [project, global, both]
        #[arg(short, long, value_enum, default_value = "project")]
        scope: InstallScope,

        /// 글로벌 설치 (--scope global의 단축)
        #[arg(long, conflicts_with = "scope")]
        global: bool,

        /// 백업 후 덮어쓰기 (.gido 존재 시)
        #[arg(long, conflicts_with = "clean")]
        force: bool,

        /// 기존 삭제 후 새로 설치 (.gido 존재 시)
        #[arg(long, conflicts_with = "force")]
        clean: bool,

        /// 플랫폼 선택 [claude, gemini, codex, auto] (쉼표로 복수 지정)
        #[arg(short, long, default_value = "claude", value_delimiter = ',')]
        platform: Vec<String>,

        /// 서브모듈 의존성 설치 (npm, pip 등)
        #[arg(long)]
        deps: bool,

        /// 의존성 설치 건너뛰기
        #[arg(long, conflicts_with = "deps")]
        no_deps: bool,

        /// 도구 설치 [all, agent-browser, agent-skills, svelte-claude-skills, ui-ux-pro-max-skill]
        #[arg(short, long, value_delimiter = ',')]
        tools: Vec<String>,

        /// 도구 설치 건너뛰기
        #[arg(long, conflicts_with = "tools")]
        no_tools: bool,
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

    /// 서브모듈 의존성 관리 (npm, pip 등)
    #[command(long_about = r#"
서브모듈의 의존성(npm, pip 등)을 관리합니다.

서브모듈별 의존성:
  get-shit-done    - npm (Node.js)
  moai-adk         - pip (Python)
  agent-browser    - npm + Playwright

예시:
  gido deps status              의존성 상태 확인
  gido deps check               패키지 매니저 확인
  gido deps install             모든 의존성 설치
  gido deps install -m moai-adk 특정 모듈만 설치
"#)]
    Deps {
        #[command(subcommand)]
        action: DepsAction,
    },

    /// 한국 AI 기본법 준수 검사 (2026-01-22 시행)
    #[command(long_about = r#"
한국 AI 기본법(2026-01-22 시행) 준수 여부를 검사합니다.

검사 항목:
  - 개인정보(PII) 포함 여부 (주민번호, 계좌번호, 비밀번호 등)
  - 딥페이크/합성 콘텐츠 위험도
  - 편향성 검사
  - AI 콘텐츠 워터마크 확인

초보자용 빠른 체크 (5가지 질문):
  1. 개인정보가 포함되어 있나요?
  2. 다른 사람의 얼굴/목소리를 사용하나요?
  3. 그 사람의 동의를 받았나요?
  4. AI로 만들었다고 표시할 건가요?
  5. 회사 업무용인가요?

예시:
  gido compliance check input.txt       전체 준법성 검사
  gido compliance pii input.txt         개인정보 검사
  gido compliance deepfake              딥페이크 위험도 평가
  gido compliance beginner              초보자용 대화형 체크
  gido compliance office                직장인 체크리스트 출력
  gido compliance creator               크리에이터 체크리스트 출력
"#)]
    Compliance {
        #[command(subcommand)]
        action: ComplianceAction,
    },
}

fn print_logo() {
    println!("{}", LOGO.cyan());
    println!("  {} {}\n", "Spec-Driven Development CLI".cyan(), format!("v{}", VERSION).yellow().bold());
}

fn main() {
    // 로고 출력
    print_logo();

    let cli = Cli::parse();

    match cli.command {
        Commands::Init { name, workflow, scope, global, force, clean, platform, deps, no_deps, tools, no_tools } => {
            let mode = if clean {
                InitMode::Clean
            } else if force {
                InitMode::Force
            } else {
                InitMode::Merge
            };
            let actual_scope = if global {
                InstallScope::Global
            } else {
                scope
            };
            // deps: true면 설치, false면 대화형, no_deps면 스킵
            let install_deps = if no_deps { Some(false) } else if deps { Some(true) } else { None };
            // tools: 지정하면 설치, no_tools면 스킵, 없으면 대화형
            let install_tools = if no_tools { Some(vec![]) } else if !tools.is_empty() { Some(tools) } else { None };
            if let Err(e) = init_project(&name, workflow, mode, actual_scope, &platform, install_deps, install_tools) {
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
        Commands::Deps { action } => {
            if let Err(e) = handle_deps(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Compliance { action } => {
            if let Err(e) = handle_compliance(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
    }
}
