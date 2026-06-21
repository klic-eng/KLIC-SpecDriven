//! GIDO CLI - 명령줄 인터페이스 정의
//!
//! 이 모듈은 Commands enum, Cli struct, 헬퍼 함수를 포함한 모든 CLI 구조를 포함합니다.

use clap::{Parser, Subcommand};
use colored::Colorize;

// 버전 (Cargo.toml에서 가져옴)
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// 로고 (수정 금지)
pub const LOGO: &str = r#"
                                        ╔█╗
   ██████╗  ██╗ ██████╗   ██████╗      ╔█ █╗
  ██╔════╝  ██║ ██╔══██╗ ██╔═══██╗    ╔██ ██╗
  ██║  ███╗ ██║ ██║  ██║ ██║   ██║   ║███ ███║
  ██║   ██║ ██║ ██║  ██║ ██║   ██║    ║██ ██║
  ╚██████╔╝ ██║ ██████╔╝ ╚██████╔╝  ╔████ ████╗
   ╚═════╝  ╚═╝ ╚═════╝   ╚═════╝   ╚═════════╝
"#;

/// GIDO CLI arguments
#[derive(Parser)]
#[command(name = "gido")]
#[command(author = "KLIC Engineering")]
#[command(version = VERSION)]
#[command(about = "GIDO - 스펙 주도 개발 CLI")]
#[command(long_about = r#"
GIDO - Spec-Driven Development CLI

EARS + RFC 2119 표기법 기반 스펙 주도 개발 도구입니다.
TDD 방식으로 요구사항을 정의하고 코드를 생성합니다.

시작하기:
  gido                      웹 대시보드 시작
  gido spec new <name>      새 스펙 생성
  gido code create <spec>   스펙에서 코드 생성
  gido check quality <path> 코드 품질 검사

문서: https://github.com/klic-eng/gido
"#)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

/// All GIDO commands
#[derive(Subcommand)]
pub enum Commands {
    // ═══════════════════════════════════════════════════════════════════════════
    // Core Commands
    // ═══════════════════════════════════════════════════════════════════════════
    /// 스펙(기도) 관리 (생성/검증/목록/상태)
    #[command(long_about = r#"
EARS + RFC 2119 표기법을 사용한 스펙(기도)을 관리합니다.

서브커맨드:
  new <name>     새 스펙 생성
  edit <name>    스펙 편집
  validate       스펙 검증 (EARS + RFC 2119 형식)
  list           스펙 목록 조회
  status <name>  특정 스펙 상태 확인

옵션:
  --template     템플릿 지정 (api, ui, backend 등)
  --strict       엄격 모드 검증 (경고도 에러 처리)
예시:
  gido spec new user-auth              새 스펙 생성
  gido spec validate                   모든 스펙 검증
  gido spec validate user-auth         특정 스펙 검증
  gido spec list -v                    상세 목록 보기
  gido spec status user-auth           스펙 상태 확인
"#)]
    Spec {
        #[command(subcommand)]
        action: crate::commands::spec::SpecAction,
    },

    // ═══════════════════════════════════════════════════════════════════════════
    // Development Commands
    // ═══════════════════════════════════════════════════════════════════════════
    /// 코드 관리 (생성/검토/수정)
    #[command(long_about = r#"
스펙 기반 코드 생성, 검토, 수정을 수행합니다.

하위 명령어:
  create <spec>  스펙에서 코드 생성
  review        코드 검토
  fix [name]     코드 수정 (품질 이슈)

예시:
  gido code create user-auth    스펙에서 코드 생성
  gido code review              전체 코드 검토
  gido code fix user-auth       스펙 매치율 개선
"#)]
    Code {
        #[command(subcommand)]
        action: crate::commands::code::CodeAction,
    },

    /// 검사/검증 (준수/품질/보안/스펙/불변성)
    #[command(long_about = r#"
준수 검사, 코드 품질, 보안 검사, 구조적 불변성을 점검합니다.

하위 명령어:
  compliance    AI 기본법 준수 검사
  quality       코드 품질 검사
  security      보안 검사
  spec          스펙 검증
  invariants    K-INV-001~007 구조적 불변성 검사 (정규소스/SRP/원자성/멱등성/명시적실패)

예시:
  gido check compliance input.txt
  gido check quality src/
  gido check security src/
  gido check invariants src/ --ci --verbose
"#)]
    Check {
        #[command(subcommand)]
        action: crate::commands::check::CheckAction,
    },

    /// 분석 (갭/영향/동기화/변경/역추적/매핑)
    #[command(long_about = r#"
갭 분석, 영향 분석, 동기화 상태를 확인합니다.

하위 명령어:
  gap           갭 분석 (스펙 vs 코드)
  impact        변경 영향 분석
  sync          동기화 상태 확인
  diff          Git 기반 변경 비교
  reverse       코드 → 스펙 추출
  mapping       스펙-코드 매핑 조회

예시:
  gido analyze gap user-auth
  gido analyze impact user-auth
  gido analyze reverse src/
  gido analyze mapping user-auth
"#)]
    Analyze {
        #[command(subcommand)]
        action: crate::commands::analyze::AnalyzeAction,
    },

    /// 유틸리티 (검색/목록/내보내기/감시)
    #[command(long_about = r#"
검색, 목록, 내보내기, 파일 감시 등 유틸리티 기능입니다.

하위 명령어:
  search        스펙 검색
  list          목록 조회 (스펙/도구/훅)
  export        내보내기
  watch         파일 변경 감시

예시:
  gido util search "authentication"
  gido util list specs
  gido util export user-auth --format html
"#)]
    Util {
        #[command(subcommand)]
        action: crate::commands::util::UtilAction,
    },

    /// 프로젝트 관리 (초기화/상태/워크플로우/인지적사고)
    #[command(long_about = r#"
프로젝트 초기화, 워크플로우, 인지적 사고, 도메인/변경 관리입니다.

하위 명령어:
  init          프로젝트 초기화
  status        프로젝트 상태 확인
  workflow      워크플로우 관리 (세션 + 병렬 에이전트)
  hada          인지적 사고
  domain        도메인 관리
  change        변경 관리

워크플로우 하위 명령어:
  start         워크플로우 세션 시작
  plan          구현 계획 수립
  feature       기능 구현 (planner → [tdd ║ security] → review)
  bugfix        버그 수정 (debug → tdd → review)
  list          워크플로우 목록

예시:
  gido project init my-app
  gido project status
  gido project workflow start

슬래시 전용:
  /gido:project:plan <spec>
  /gido:project:implement <spec>
"#)]
    Project {
        #[command(subcommand)]
        action: crate::commands::project::ProjectAction,
    },

    // ═══════════════════════════════════════════════════════════════════════════
    // AI/MLOps Commands
    // ═══════════════════════════════════════════════════════════════════════════
    /// MUSE 자기강화 학습 시스템
    #[command(long_about = r#"
MUSE (Memory-Understanding-Skill-Evolution) 패턴 생성 시스템입니다.

서브커맨드:
  list            MUSE 파일 목록
  suggest         패턴에서 제안 생성
  suggestions    대기 중인 제안 목록
  status          MUSE 상태 확인
  stats           통계 출력
  search          키워드 검색
  query           하이브리드 검색
  analyze         관찰 데이터 분석

예시:
  gido muse list                  파일 목록
  gido muse suggest               제안 생성
  gido muse suggestions           제안 목록
  gido muse status                상태 확인
  gido muse search GIDO           키워드 검색

Markdown 파일 관리:
  gido markdown read --type memory
  gido markdown append --type memory --title "제목" --content "내용"
"#)]
    Muse {
        #[command(subcommand)]
        action: crate::commands::muse::MuseCommand,
    },

    /// Markdown 저장소 관리 (MUSE SOUL/MEMORY/HEARTBEAT)
    #[command(long_about = r#"
MUSE Markdown 저장소를 관리합니다.

서브커맨드:
  init            Markdown 파일 초기화 (soul.md, memory.md, heartbeat.md)
  list            Markdown 파일 목록 조회
  read            Markdown 파일 읽기
  append          Markdown 파일에 엔트리 추가
  write           Markdown 파일 직접 쓰기

파일 타입:
  soul            어시스턴트 정체성 (SOUL.md)
  memory          영구 기억 (MEMORY.md)
  heartbeat       활동 로그 (HEARTBEAT.md)

예시:
  gido markdown init                Markdown 초기화
  gido markdown list                파일 목록
  gido markdown read --type memory  memory.md 읽기
  gido markdown append --type memory --title "제목" --content "내용"
"#)]
    Markdown {
        #[command(subcommand)]
        action: crate::commands::markdown::MarkdownAction,
    },

    /// Claude Code 스킬 명령어
    #[command(long_about = r#"
Claude Code와 통합되는 MUSE 스킬 명령어입니다.

서브커맨드:
  muse <cmd> [args]    MUSE 스킬 명령 실행
  inject-context      컨텍스트 주입

MUSE 명령어:
  (empty)              대시보드 표시
  patterns [kw]        패턴 검색
  instincts [dom]      본능 목록
  memory [query]       메모리 검색
  search <q> [mode]    하이브리드 검색
  evolve --domain <d>  진화 제안

예시:
  gido claude muse ""               대시보드
  gido claude muse patterns TDD     패턴 검색
  gido claude inject-context --query TDD
"#)]
    Claude {
        #[command(subcommand)]
        action: crate::commands::claude::ClaudeCommand,
    },

    /// OAuth 인증 관리 (로그인/로그아웃/상태)
    #[command(long_about = r#"
OAuth 인증을 관리합니다.

서브커맨드:
  login <provider>     OAuth 로그인 (브라우저 PKCE)
  logout <provider>    로그아웃 (토큰 삭제)
  status               인증 상태 확인

옵션:
  --device             Device Code 방식 (헤드리스 환경)

지원 제공자:
  openai               OpenAI ChatGPT Plus/Pro

예시:
  gido auth login openai              브라우저 로그인
  gido auth login openai --device     Device Code 로그인
  gido auth logout openai             로그아웃
  gido auth status                    상태 확인
"#)]
    Auth {
        #[command(subcommand)]
        action: crate::commands::auth::AuthAction,
    },

    /// Lex enforcement commands
    #[command(long_about = r#"
Lex enforcement commands.

서브커맨드:
  check [spec]    Run temporary lex enforcement checks

옵션:
  --staged        Limit checks to staged files

예시:
  gido lex check
  gido lex check user-auth --staged
"#)]
    Lex {
        #[command(subcommand)]
        action: crate::commands::lex::LexAction,
    },

    // ═══════════════════════════════════════════════════════════════════════════
    // System Commands
    // ═══════════════════════════════════════════════════════════════════════════
    /// 웹 대시보드 서버
    #[command(long_about = r#"
GIDO 웹 대시보드를 시작합니다. React SPA와 REST API를 제공합니다.

서브커맨드:
  start          웹 대시보드 서버 시작 (기본)
  stop           서버 중지
  status         서버 상태 확인

옵션:
  --port <n>     포트 번호 (기본: 5555)
  --host <addr>  바인딩 주소 (기본: 127.0.0.1)
  --open         브라우저 자동 열기

예시:
  gido web start                웹 대시보드 시작
  gido web start --port 3000    포트 3000 사용
  gido web start --open         브라우저 자동 열기
  gido web stop                 서버 중지
"#)]
    Web {
        #[command(subcommand)]
        action: crate::commands::web::WebAction,
    },

    /// Hooks 관리 (Claude Code 이벤트 후킹)
    #[command(long_about = r#"
Claude Code 호환 이벤트 후킹(Hooks)을 관리합니다.

서브커맨드:
  list            등록된 훅 목록 조회
  register        훅 등록 (JSON 파일 또는 대화형)
  run <id>        훅 실행 (테스트)
  remove <id>     훅 삭제
  trigger <event> 이벤트 트리거

지원 이벤트:
  UserPromptSubmit    사용자 프롬프트 제출 전
  PreToolUse         도구 사용 전
  PostToolUse        도구 사용 후
  Stop               세션 종료 시

예시:
  gido hooks list                    등록된 훅 목록
  gido hooks register --file hook.json  JSON 파일로 등록
  gido hooks run lint --event PreToolUse   훅 테스트 실행
  gido hooks remove lint                훅 삭제
"#)]
    Hooks {
        #[command(subcommand)]
        action: crate::commands::hooks::HooksAction,
    },

    /// 자율 실험 루프 엔진 (spec/code + policy setup)
    #[command(long_about = r#"Sponte: 자율 실험 루프 엔진

Karpathy autoresearch + AgentIR 추론 기반 자율 개선 루프.
spec 트랙 (요구사항 품질 최적화), code 트랙 (코드 메트릭 최적화)을 지원한다.
policy 트랙은 현재 setup만 지원하며, run은 아직 지원되지 않는다.

사용법:
  gido sponte setup --track code      # 코드 트랙 셋업
  gido sponte setup --track spec      # 스펙 트랙 셋업
  gido sponte setup --track policy    # 정책 트랙 셋업
  gido sponte run --track code        # 실험 사이클 시작"#)]
    Sponte {
        #[command(subcommand)]
        action: crate::commands::sponte::SponteAction,
    },

    /// 도구 관리
    #[command(long_about = r#"
외부 도구 설치/관리를 수행합니다.

하위 명령어:
  list          설치된 도구 목록
  install       도구 설치
  uninstall     도구 제거

예시:
  gido tools list
  gido tools install agent-browser
"#)]
    Tools {
        #[command(subcommand)]
        action: crate::commands::tools::ToolsAction,
    },

    /// Copula 지식 그래프 (Knowledge Graph)
    #[command(long_about = r#"
Copula: 지식 축적 엔진

프로젝트의 스펙, 코드, 의사결정, 규칙 등을 지식 그래프로 축적하고 검색합니다.

사용법:
  gido copula search <query>    지식 검색
  gido copula health            건강 점수 확인
  gido copula stats             통계 정보
  gido copula index             인덱싱 실행
"#)]
    Copula {
        #[command(subcommand)]
        action: crate::commands::copula::CopulaAction,
    },

    /// Harness: scalar-loop invariant enforcement
    #[command(long_about = r#"
Harness: 코드 레벨 불변량 강제

scalar-loop 인사이트 기반 — sealed file SHA-256 pinning, precondition gate, scope enforcement.

사용법:
  gido harness check [--config <path>]   전제조건 게이트 실행
  gido harness seal <files...>           파일 SHA-256 실링
  gido harness verify                    실링 무결성 검증
  gido harness results                   결과 TSV 조회
"#)]
    Harness {
        #[command(subcommand)]
        action: crate::commands::harness::HarnessAction,
    },
}

/// GIDO 로고와 버전 출력
pub fn print_logo() {
    println!("{}", LOGO.cyan());
    println!(
        "  {} {}\n",
        "스펙 주도 개발 CLI".cyan(),
        format!("v{}", VERSION).yellow().bold()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_muse_list_command() {
        let cli = Cli::parse_from(["gido", "muse", "list"]);

        match cli.command {
            Some(Commands::Muse {
                action: crate::commands::muse::MuseCommand::List { .. },
            }) => {}
            _ => panic!("expected muse list command"),
        }
    }

    #[test]
    fn parses_analyze_mapping_legacy_spec_option() {
        let cli = Cli::parse_from(["gido", "analyze", "mapping", "--spec", "user-auth"]);

        match cli.command {
            Some(Commands::Analyze {
                action:
                    crate::commands::analyze::AnalyzeAction::Mapping {
                        action: None,
                        spec: Some(spec),
                        ..
                    },
            }) => assert_eq!(spec, "user-auth"),
            _ => panic!("expected legacy analyze mapping --spec command"),
        }
    }

    #[test]
    fn parses_analyze_mapping_legacy_bare_spec() {
        let cli = Cli::parse_from(["gido", "analyze", "mapping", "user-auth"]);

        match cli.command {
            Some(Commands::Analyze {
                action:
                    crate::commands::analyze::AnalyzeAction::Mapping {
                        action: None,
                        spec_arg: Some(spec),
                        ..
                    },
            }) => assert_eq!(spec, "user-auth"),
            _ => panic!("expected legacy analyze mapping bare spec command"),
        }
    }

    #[test]
    fn parses_analyze_mapping_show_subcommand() {
        let cli = Cli::parse_from(["gido", "analyze", "mapping", "show", "user-auth"]);

        match cli.command {
            Some(Commands::Analyze {
                action:
                    crate::commands::analyze::AnalyzeAction::Mapping {
                        action: Some(crate::commands::mapping::MappingAction::Show { spec_id }),
                        ..
                    },
            }) => assert_eq!(spec_id, "user-auth"),
            _ => panic!("expected analyze mapping show command"),
        }
    }
}
