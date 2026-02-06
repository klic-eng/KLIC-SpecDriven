//! GIDO CLI - Spec-Driven Development Tool
//!
//! 모듈 구조:
//! - utils: 공통 유틸리티 함수
//! - installers: 설치 관련 모듈 (workflow, tools)
//! - commands: CLI 명령어 처리 (init, browser, tools)
//! - compliance: AI 기본법 준수 모듈 (위험도 평가, 편향성 필터, 워터마크)

#![allow(dead_code)]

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

mod gido_paths;
mod utils;
mod installers;
mod commands;
mod compliance;
mod analyzers;
mod reverse;
mod llm;
mod assistant;

use utils::warn_deprecated;

use commands::{
    // 기존 imports
    InitMode, InstallScope, BrowserAction, ToolAction, UpdateAction, ChangelogAction,
    DepsAction, ComplianceAction, SpecAction, HookAction, GapAction, ReverseAction, ImpactAction,
    WatchAction, CiAction, LspAction, AmenArgs, SkillArgs,
    init_project, prompt_scope_selection, handle_browser, handle_tool, handle_update, handle_changelog, handle_deps,
    handle_compliance, handle_spec, handle_status, handle_start, handle_hook, handle_gap,
    handle_reverse, handle_impact, handle_watch, handle_ci, handle_lsp, handle_amen, handle_skill,
    // Domain & Change 관리
    DomainAction, handle_domain,
    ChangeAction, handle_change,
    // Phase 2: Plugin → CLI 동기화
    PlanAction, ValidateAction, ProgressAction, DevAction, FixAction, IdeaAction, QualityAction, PhaseAction,
    handle_plan, handle_validate, handle_progress, handle_dev, handle_fix, handle_idea, handle_quality, handle_phase,
    // Phase 3: sdd-tool 유틸리티 (CLI 독자 수행)
    SyncAction, DiffAction, SearchAction, ListAction, ExportAction, TemplateAction,
    handle_sync, handle_diff, handle_search, handle_list, handle_export, handle_template,
    // Phase Chobo: 초보자용 PDCA
    ChoboAction, handle_chobo,
    // Phase Web: 웹 대시보드
    WebAction, handle_web,
    // Auto-Fix: 자동 수정
    AutoFixAction, handle_autofix,
    // Flow: 병렬 에이전트 오케스트레이션
    FlowAction, handle_flow,
    // Mapping: 스펙-코드 매핑 관리
    MappingAction, handle_mapping,
    // Phase 2: New Hierarchical Commands
    CodeAction, handle_code,
    CheckAction, handle_check,
    AnalyzeAction, handle_analyze,
    WorkflowAction, handle_workflow,
    ProjectAction, handle_project,
    ToolsAction, handle_tools,
    UtilAction, handle_util,
};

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
  gido                          웹 대시보드 시작 (기본)
  gido init my-project          새 프로젝트 생성
  gido spec new user-auth       새 스펙 생성
  gido spec validate            스펙 검증
  gido tool list                설치된 도구 목록 확인
  gido browser start            AI 브라우저 자동화 시작

자세한 정보: https://github.com/klic-sdd/gido
"#)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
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

설치 범위:
  project (기본) - 프로젝트 로컬 설치 (.gido/)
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
  gido init . --force                 기존 설정 백업 후 덮어쓰기
"#)]
    Init {
        /// 프로젝트 이름 또는 경로 ('.'이면 현재 디렉토리)
        #[arg(default_value = ".")]
        name: String,

        /// 설치 범위 [project, global, both] (미지정 시 대화형)
        #[arg(short, long, value_enum)]
        scope: Option<InstallScope>,

        /// 글로벌 설치 (--scope global의 단축)
        #[arg(long)]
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

        /// 개발 모드 (모든 플랫폼에 -dev 접미사: .claude-dev, .gemini-dev, .codex-dev)
        #[arg(long)]
        dev: bool,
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
  agent-browser    - npm + Playwright

예시:
  gido deps status              의존성 상태 확인
  gido deps check               패키지 매니저 확인
  gido deps install             모든 의존성 설치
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

    /// 스펙(기도) 관리 (생성/검증/목록/상태)
    #[command(long_about = r#"
EARS + RFC 2119 표기법을 사용한 스펙(기도)을 관리합니다.

서브커맨드:
  new <name>     새 스펙 생성
  validate       스펙 검증 (EARS + RFC 2119 형식)
  list           스펙 목록 조회
  status <name>  특정 스펙 상태 확인

옵션:
  --template     템플릿 지정 (api, ui, backend 등)
  --strict       엄격 모드 검증 (경고도 에러 처리)
  --chobo        비개발자용 PDCA 모드

예시:
  gido spec new user-auth              새 스펙 생성
  gido spec new user-auth --chobo      비개발자용 PDCA 스펙
  gido spec validate                   모든 스펙 검증
  gido spec validate user-auth         특정 스펙 검증
  gido spec list -v                    상세 목록 보기
  gido spec status user-auth           스펙 상태 확인
"#)]
    Spec {
        #[command(subcommand)]
        action: SpecAction,
    },

    /// 프로젝트 상태 확인
    #[command(long_about = r#"
GIDO 프로젝트의 전체 상태를 확인합니다.

확인 항목:
  - GIDO 설정 (.gido/, .claude/)
  - 스펙 상태 (Draft/Active/Completed)
  - 서브모듈 설치 상태

예시:
  gido status                          프로젝트 상태 확인
"#)]
    Status,

    /// GIDO 워크플로우 시작
    #[command(long_about = r#"
프로젝트 상태를 분석하고 적절한 다음 단계로 안내합니다.

상태별 안내:
  - 초기화 안됨 → gido init 안내
  - 스펙 없음 → gido spec new 안내
  - Draft 스펙 → gido spec validate 안내
  - Active 스펙 → gido plan / gido amen 안내
  - 모두 완료 → 새 스펙 생성 또는 상태 확인 안내

예시:
  gido start                           워크플로우 시작
"#)]
    Start,

    /// Claude Code Hook 처리 (stdin JSON → stdout JSON)
    #[command(long_about = r#"
Claude Code hooks를 Rust로 처리합니다.

서브커맨드:
  session-start  세션 시작 시 프로젝트 분석
  post-write     파일 작성 후 갭 분석 제안
  pre-tool       도구 실행 전 검증
  stop           작업 완료 시 요약

입력: stdin으로 JSON 수신
출력: stdout으로 JSON 출력

예시:
  echo '{}' | gido hook session-start
  echo '{"tool_name":"Write","tool_input":{"file_path":"src/main.rs"}}' | gido hook post-write
"#)]
    Hook {
        #[command(subcommand)]
        action: HookAction,
    },

    /// 설계-구현 Gap 분석 (Phase 4)
    #[command(long_about = r#"
requirements.md와 실제 구현 코드 간의 차이(Gap)를 분석합니다.

서브커맨드:
  analyze <name>  특정 스펙 갭 분석
  all             전체 스펙 갭 분석
  summary         갭 분석 요약 (대시보드)

매치율 기준:
  90% 이상  → 설계-구현 일치 (완료)
  70-89%    → 부분 개선 권장 (수동/자동 선택)
  70% 미만  → 자동 반복 개선 권장

예시:
  gido gap analyze user-auth           특정 스펙 갭 분석
  gido gap analyze user-auth -v        상세 분석
  gido gap analyze user-auth -o gap.md 결과 저장
  gido gap all                         전체 스펙 분석
  gido gap summary                     대시보드 보기
"#)]
    Gap {
        #[command(subcommand)]
        action: GapAction,
    },

    /// 레거시 코드 → 스펙 자동 추출 (Phase 5)
    #[command(long_about = r#"
기존 코드베이스를 분석하여 EARS 형식 스펙을 자동 생성합니다.

서브커맨드:
  scan [path]     코드 스캔 및 스펙 생성
  review [name]   생성된 스펙 리뷰
  approve <name>  스펙 승인
  finalize [name] Draft 스펙 최종 확정
  languages       지원 언어 목록

지원 분석기:
  Rust       → syn (native AST, 100% 정확도)
  TypeScript → swc (향후)
  Python     → tree-sitter (향후)

신뢰도 기준:
  80% 이상  → 높은 신뢰도 (자동 승인 가능)
  60-79%    → 중간 신뢰도 (리뷰 권장)
  60% 미만  → 낮은 신뢰도 (수동 검토 필요)

예시:
  gido reverse scan                    src/ 스캔
  gido reverse scan lib/ -n my-lib     특정 경로 스캔
  gido reverse scan src/ -v            상세 출력
  gido reverse review                  전체 스펙 리뷰
  gido reverse review my-feature       특정 스펙 리뷰
  gido reverse approve my-feature      스펙 승인
  gido reverse finalize my-feature     최종 확정
  gido reverse languages               지원 언어 목록
"#)]
    Reverse {
        #[command(subcommand)]
        action: ReverseAction,
    },

    /// 영향 분석 (Phase 6) - 스펙/코드 변경 영향 범위 분석
    #[command(long_about = r#"
스펙 변경 또는 코드 변경이 프로젝트에 미치는 영향을 분석합니다.

서브커맨드:
  spec <name>     스펙 변경 영향 분석
  file <path>     파일 변경 영향 분석
  symbol <name>   심볼(함수/클래스) 변경 영향 분석
  graph <path>    의존성 그래프 생성

영향 범위:
  - 직접 영향: 직접 참조하는 파일/함수
  - 간접 영향: 전이적으로 영향받는 코드
  - 테스트 영향: 관련 테스트 파일

시각화:
  - Mermaid (기본): 마크다운 호환 그래프
  - DOT: Graphviz 형식 (PDF/SVG/PNG 변환 가능)

예시:
  gido impact spec user-auth           스펙 변경 영향 분석
  gido impact spec user-auth --simulate 시뮬레이션 모드
  gido impact file src/auth.rs         파일 변경 영향 분석
  gido impact file src/auth.rs --reverse 역방향 (이 파일에 영향 주는)
  gido impact symbol login             심볼 영향 분석
  gido impact graph src/ -o deps.md    의존성 그래프 생성
"#)]
    Impact {
        #[command(subcommand)]
        action: ImpactAction,
    },

    /// 파일 감시 모드 (Phase 7) - 실시간 변경 감지 및 자동 분석
    #[command(long_about = r#"
파일 변경을 실시간으로 감지하고 자동으로 영향 분석을 실행합니다.

서브커맨드:
  start [path]    파일 감시 시작 (기본: src/)
  status          감시 상태 확인

옵션:
  --spec <name>      특정 스펙 관련 파일만 감시
  --auto-analyze     변경 시 자동 영향 분석 실행
  --debounce <ms>    디바운스 시간 (기본: 500ms)
  -v, --verbose      상세 출력

예시:
  gido watch start                     src/ 감시 시작
  gido watch start .                   현재 디렉토리 전체 감시
  gido watch start --auto-analyze      자동 분석 활성화
  gido watch start --spec user-auth    특정 스펙 관련 파일만
  gido watch start --debounce 1000     1초 디바운스
  gido watch status                    감시 상태 확인
"#)]
    Watch {
        #[command(subcommand)]
        action: WatchAction,
    },

    /// CI/CD 통합 (Phase 8) - 자동화 검증 및 리포트
    #[command(long_about = r#"
CI/CD 파이프라인에서 사용할 수 있는 자동화 명령어입니다.

서브커맨드:
  check           전체 검증 (exit code 반환)
  report          리포트 생성 (JSON/JUnit/Markdown)
  gate            품질 게이트 검증
  init [platform] 워크플로우 템플릿 생성

옵션:
  --format <fmt>     리포트 형식 (json, junit, markdown)
  --threshold <n>    품질 게이트 기준 (0-100, 기본: 70)
  --spec <name>      특정 스펙만 검증
  --allow-failure    실패해도 exit 0

예시:
  gido ci check                        전체 검증
  gido ci report --format junit        JUnit 리포트 생성
  gido ci gate --threshold 80          80% 기준 품질 게이트
  gido ci init github                  GitHub Actions 템플릿 생성
  gido ci init gitlab                  GitLab CI 템플릿 생성
"#)]
    Ci {
        #[command(subcommand)]
        action: CiAction,
    },

    /// LSP 통합 (Phase 9) - 에디터 실시간 지원
    #[command(long_about = r#"
VS Code, Neovim 등 에디터에서 GIDO 스펙 파일을 실시간으로 검증합니다.

서브커맨드:
  start           LSP 서버 시작 (stdio)
  status          상태 확인 및 설정 안내
  setup [editor]  에디터 설정 생성

지원 기능:
  - EARS 형식 실시간 검증
  - RFC 2119 키워드 자동완성
  - 요구사항 패턴 스니펫
  - 키워드 호버 설명

예시:
  gido lsp start              LSP 서버 시작
  gido lsp start --debug      디버그 모드
  gido lsp status             상태 및 설정 안내
  gido lsp setup vscode       VS Code 설정 생성
  gido lsp setup neovim       Neovim 설정 생성
"#)]
    Lsp {
        #[command(subcommand)]
        action: LspAction,
    },

    /// 스펙 기반 코드 생성 (Amen)
    #[command(long_about = r#"
스펙(기도)에서 코드(아멘)를 생성합니다.
requirements.md를 분석하여 TDD 방식으로 코드를 자동 생성합니다.

옵션:
  --tdd            TDD 모드 (테스트 먼저 생성)
  --iterate        자동 반복 개선 (갭 분석 → 코드 생성 반복)
  --max-iterations 반복 최대 횟수 (기본: 3)
  --target-rate    목표 매치율 (기본: 90%)
  --dry-run        시뮬레이션 (실제 파일 생성 없음)
  --status         상태 확인 모드
  --list           생성된 파일 목록
  -o, --output     출력 디렉토리 (기본: src/)
  -v, --verbose    상세 출력

예시:
  gido amen user-auth                       기본 코드 생성
  gido amen user-auth --tdd                 TDD 모드 (테스트 먼저)
  gido amen user-auth --iterate             자동 반복 개선
  gido amen user-auth --dry-run             시뮬레이션
  gido amen user-auth --status              생성 상태 확인
  gido amen user-auth --list                생성된 파일 목록
"#)]
    Amen(AmenArgs),

    /// 스킬 라우터 (Phase 11) - 동적 스킬 레지스트리
    #[command(long_about = r#"
GIDO 동적 스킬 레지스트리입니다.
스킬을 추가/삭제/활성화하고, skill:command 형식으로 실행합니다.

서브커맨드:
  add <name> --path <path>   스킬 추가
  remove <name> [--force]    스킬 삭제
  enable <name>              스킬 활성화
  disable <name>             스킬 비활성화
  run <skill:command>        스킬 실행
  list [--enabled] [--json]  스킬 목록
  info <name>                스킬 정보
  init [--force]             레지스트리 초기화
  doctor                     라우터 진단

레지스트리:
  .gido/skills.toml          스킬 등록 정보

예시:
  gido skill init                                    기본 스킬 초기화
  gido skill add my-flow --path ./my-workflow        스킬 추가
  gido skill enable gsd                              스킬 활성화
  gido skill run gsd:progress                        스킬 실행
  gido skill remove my-flow --force                  스킬 삭제
  gido skill list --json                             JSON 출력
  gido skill doctor                                  진단
"#)]
    Skill(SkillArgs),

    // ═══════════════════════════════════════════════════════════════════════════
    // Domain & Change 관리 명령어
    // ═══════════════════════════════════════════════════════════════════════════

    /// 도메인 관리 (스펙 그룹화, 의존성 그래프)
    #[command(long_about = r#"
스펙을 논리적 도메인으로 그룹화하고 의존성 그래프를 관리합니다.

서브커맨드:
  create <id> -d "설명"      새 도메인 생성
  list [--verbose] [--json]  도메인 목록
  show <id>                  도메인 상세 정보
  delete <id> [--force]      도메인 삭제
  rename <old> <new>         도메인 이름 변경
  link <domain> <spec...>    스펙을 도메인에 연결
  unlink <domain> <spec...>  스펙 연결 해제
  depends <src> <target>     도메인 의존성 추가
  graph [--format mermaid]   의존성 그래프 생성
  validate                   구조 검증 (사이클, 고아 스펙)
  switch <domain...>         활성 도메인 전환
  context                    현재 컨텍스트 표시

예시:
  gido domain create auth -d "인증 도메인"
  gido domain link auth user-auth oauth
  gido domain depends order auth -t uses
  gido domain graph --format mermaid -o deps.md
  gido domain validate
"#)]
    Domain {
        #[command(subcommand)]
        action: DomainAction,
    },

    /// 변경 제안 관리 (Change Proposal 워크플로우)
    #[command(long_about = r#"
스펙 변경을 체계적으로 제안, 검토, 적용하는 워크플로우입니다.

상태 흐름:
  draft → proposed → approved → applied → archived
            ↓                      ↓
         rejected              archived

서브커맨드:
  create "제목" --specs X --reason "이유"  새 변경 제안
  list [--status draft] [--all]            변경 목록
  show <id> [--full]                       변경 상세
  status <id> proposed|approved|rejected   상태 변경
  apply <id> [--dry-run]                   변경 적용
  archive <id>                             아카이브
  validate <id>                            검증
  diff <id> [--format unified]             차이 보기
  edit <id> [--add-spec X]                 수정

예시:
  gido change create "OAuth 추가" --specs auth --reason "소셜 로그인"
  gido change status CHG-001 proposed -m "검토 요청"
  gido change diff CHG-001
  gido change apply CHG-001 --dry-run
"#)]
    Change {
        #[command(subcommand)]
        action: ChangeAction,
    },

    // ═══════════════════════════════════════════════════════════════════════════
    // Phase 2: Plugin → CLI 동기화 명령어
    // ═══════════════════════════════════════════════════════════════════════════

    /// 티어 기반 구현 계획 (MVP/Core/Product/RFP)
    #[command(long_about = r#"
스펙을 티어별로 분석하여 구현 계획을 수립합니다.
MVP → Core → Product → RFP 순서로 구현 우선순위를 결정합니다.

서브커맨드:
  start             새 계획 시작
  resume <name>     기존 계획 재개
  status            계획 상태 확인
  list              티어별 요구사항 목록 보기

예시:
  gido plan start                새 계획 시작
  gido plan start --name my-app  이름 지정하여 시작
  gido plan resume my-app        계획 재개
  gido plan status               상태 확인
  gido plan list                 티어별 목록 보기
"#)]
    Plan {
        #[command(subcommand)]
        action: PlanAction,
    },

    /// 스펙 검증 (EARS + RFC 2119)
    #[command(long_about = r#"
requirements.md 파일의 EARS 형식 및 RFC 2119 키워드 준수 여부를 검증합니다.

서브커맨드:
  spec <name>       특정 스펙 검증
  all               전체 스펙 검증
  ci                CI 모드 (종료 코드 반환)

옵션:
  --strict          엄격 모드 (경고도 에러 처리)

예시:
  gido validate spec user-auth        특정 스펙 검증
  gido validate spec user-auth --strict  엄격 모드
  gido validate all                   전체 검증
  gido validate ci                    CI 파이프라인용
"#)]
    Validate {
        #[command(subcommand)]
        action: ValidateAction,
    },

    /// 기도북 (스펙 진행 상황 대시보드)
    #[command(long_about = r#"
프로젝트의 모든 스펙(기도) 상태를 한눈에 보여줍니다.

서브커맨드:
  show              전체 현황 보기
  spec <name>       특정 스펙 상세

옵션:
  --detail, -d      상세 정보 포함

예시:
  gido progress show            전체 현황
  gido progress show --detail   상세 현황
  gido progress spec user-auth  특정 스펙 상세
"#)]
    Progress {
        #[command(subcommand)]
        action: ProgressAction,
    },

    /// 개발 도구 (TDD, 리뷰, 검증, Worktree)
    #[command(long_about = r#"
TDD 기반 개발 워크플로우를 제공합니다.

서브커맨드:
  tdd <spec>        TDD 사이클 관리
  review [target]   2단계 코드 리뷰
  verify [spec]     TRUST 5 최종 검증
  worktree <action> Git Worktree 격리 개발

예시:
  gido dev tdd user-auth              TDD 사이클 시작
  gido dev tdd user-auth --phase green  GREEN 단계
  gido dev review                     코드 리뷰
  gido dev review --security          보안 리뷰 포함
  gido dev verify --all               전체 검증
  gido dev worktree create feat-auth  Worktree 생성
"#)]
    Dev {
        #[command(subcommand)]
        action: DevAction,
    },

    /// 문제 해결 (빌드, 디버그, 자동 수정)
    #[command(long_about = r#"
빌드 오류, 디버깅, 자동 수정 기능을 제공합니다.

서브커맨드:
  build             빌드 오류 분석 및 수정
  debug [target]    4단계 체계적 디버깅
  auto [path]       자동 수정 루프

예시:
  gido fix build                      빌드 오류 분석
  gido fix build --log build.log      로그 분석
  gido fix build --auto-fix           자동 수정 시도
  gido fix debug                      4단계 디버깅
  gido fix debug src/auth.rs -v       상세 디버깅
  gido fix auto --max-iterations 3    자동 수정 루프
"#)]
    Fix {
        #[command(subcommand)]
        action: FixAction,
    },

    /// 아이디어 (브레인스토밍, hada, 태스크)
    #[command(long_about = r#"
창의적 기획 및 아이디어 발전을 지원합니다.

서브커맨드:
  brainstorm <topic>  아이디어 브레인스토밍
  hada <topic>        10개 도메인 창의적 연결
  tasks <spec>        기획 → 태스크 자동 생성

예시:
  gido idea brainstorm "사용자 인증"   브레인스토밍
  gido idea hada "결제 시스템"         hada 연결
  gido idea hada "결제 시스템" -v      상세 질문 포함
  gido idea tasks user-auth           태스크 생성
"#)]
    Idea {
        #[command(subcommand)]
        action: IdeaAction,
    },

    /// 품질 관리 (TRUST 5, DDD, 보안)
    #[command(long_about = r#"
코드 품질 검증 및 개선 도구를 제공합니다.

서브커맨드:
  trust [path]      TRUST 5 검증 프레임워크
  ddd <path>        DDD 사이클 실행
  security [path]   보안 분석 (OWASP Top 10)

예시:
  gido quality trust                  TRUST 5 검증
  gido quality trust --strict         엄격 모드
  gido quality ddd src/               DDD 사이클
  gido quality ddd src/ --phase analyze  분석 단계
  gido quality security               보안 분석
  gido quality security --ci          CI 모드
"#)]
    Quality {
        #[command(subcommand)]
        action: QualityAction,
    },

    /// 초보자용 PDCA 워크플로우 (비개발자/PM/기획자용)
    #[command(long_about = r#"
비개발자, PM, 기획자를 위한 간소화 PDCA 방법론입니다.

서브커맨드 (미러링):
  new <name>       새 chobo 스펙 생성
  list             프로젝트 목록
  status <name>    상태 확인
  validate [name]  검증
  export <name>    내보내기
  scan             chobo 폴더 스캔

서브커맨드 (chobo 전용):
  next <name>      다음 PDCA 단계 안내
  guide            워크플로우 가이드
  archive <name>   완료 프로젝트 보관
  convert <name>   정식 스펙으로 승격

PDCA 단계:
  1. Plan (requirements.md)   기획
  2. Design (design.md)       설계
  3. Tasks (tasks.md)         작업 목록
  4. Check (acceptance.md)    검증
  5. Report (report.md)       완료 보고

예시:
  gido chobo new my-project      새 프로젝트 시작
  gido chobo next my-project     다음 단계 안내
  gido chobo guide               워크플로우 가이드
  gido chobo archive my-project  완료 후 보관
  gido chobo convert my-project  정식 스펙으로 승격
"#)]
    Chobo {
        #[command(subcommand)]
        action: ChoboAction,
    },

    /// 9단계 개발 파이프라인
    #[command(long_about = r#"
체계적인 개발 프로세스를 9단계로 나눠 실행합니다.

단계:
  1. Schema/Terminology   용어 및 데이터 구조
  2. Coding Convention    코딩 규칙
  3. Mockup Development   목업 개발
  4. API Design/Impl      API 설계 및 구현
  5. Design System        디자인 시스템
  6. UI Integration       UI 통합
  7. SEO/Security         SEO 및 보안
  8. Review               코드 리뷰
  9. Deployment           배포

서브커맨드:
  status            전체 현황
  run <number>      특정 단계 실행
  guide <number>    단계 가이드
  checklist <spec>  체크리스트 생성

예시:
  gido phase status              현황 확인
  gido phase run 1 --spec my-app  Phase 1 실행
  gido phase guide 4             Phase 4 가이드
  gido phase checklist my-app    체크리스트 생성
"#)]
    Phase {
        #[command(subcommand)]
        action: PhaseAction,
    },

    // ═══════════════════════════════════════════════════════════════════════════
    // Phase 3: sdd-tool 유틸리티 명령어 (CLI 독자 수행)
    // ═══════════════════════════════════════════════════════════════════════════

    /// 스펙-코드 동기화 검증
    #[command(long_about = r#"
코드에서 요구사항 ID(REQ-*, NFR-*)를 스캔하고 동기화율을 계산합니다.

서브커맨드:
  check [name]      동기화 상태 검사
  report <name>     상세 동기화 리포트

옵션:
  --path <path>     코드 경로 (기본: src/)
  -v, --verbose     상세 출력
  -o, --output      출력 파일

예시:
  gido sync check                      전체 동기화 검사
  gido sync check user-auth -v         특정 스펙 상세 검사
  gido sync report user-auth -o sync.md  리포트 저장
"#)]
    Sync {
        #[command(subcommand)]
        action: SyncAction,
    },

    /// 스펙 변경 시각화 (Git 기반)
    #[command(long_about = r#"
Git을 사용하여 스펙 파일의 변경 사항을 시각화합니다.

서브커맨드:
  show <name>       특정 스펙 변경 보기
  all               전체 스펙 변경 보기
  history [name]    변경 이력 보기

옵션:
  --base <ref>      비교 대상 (기본: HEAD)
  --summary         요약만 출력
  --limit <n>       이력 최대 개수

예시:
  gido diff show user-auth             스펙 변경 보기
  gido diff show user-auth --base HEAD~5  5커밋 전과 비교
  gido diff all --summary              전체 변경 요약
  gido diff history --limit 20         변경 이력 20개
"#)]
    Diff {
        #[command(subcommand)]
        action: DiffAction,
    },

    /// 스펙 검색
    #[command(long_about = r#"
스펙 파일에서 키워드, 요구사항 ID, 태그 등을 검색합니다.

서브커맨드:
  query <keyword>   키워드 검색
  id <id>           요구사항 ID 검색
  tag <tag>         태그 검색
  status <status>   상태별 검색

옵션:
  -i, --ignore-case 대소문자 구분 안함
  -r, --regex       정규식 사용
  --code            관련 코드도 검색
  -v, --verbose     상세 출력

예시:
  gido search query "인증"             키워드 검색
  gido search query "auth" -i          대소문자 무시
  gido search id REQ-001 --code        ID + 코드 검색
  gido search tag security             태그 검색
  gido search status active            상태별 검색
"#)]
    Search {
        #[command(subcommand)]
        action: SearchAction,
    },

    /// 스펙 목록 및 통계
    #[command(long_about = r#"
프로젝트의 모든 스펙을 목록으로 표시하고 통계를 제공합니다.

서브커맨드:
  all               전체 스펙 목록
  recent            최근 수정된 스펙
  stats             통계 정보

옵션:
  -v, --verbose     상세 정보 포함
  --json            JSON 출력
  --status <s>      상태 필터
  --limit <n>       최대 개수
  --detailed        상세 통계

예시:
  gido list all                        전체 목록
  gido list all -v                     상세 목록
  gido list all --status active        Active 스펙만
  gido list recent --limit 10          최근 10개
  gido list stats --detailed           상세 통계
"#)]
    List {
        #[command(subcommand)]
        action: ListAction,
    },

    /// 스펙 내보내기 (HTML, JSON, CSV, Markdown)
    #[command(long_about = r#"
스펙을 다양한 형식으로 내보냅니다.

서브커맨드:
  html [name]       HTML로 내보내기
  json [name]       JSON으로 내보내기
  markdown <name>   Markdown 병합
  csv [name]        CSV 요구사항 목록

옵션:
  -o, --output      출력 파일/디렉토리
  --theme <theme>   HTML 테마 (light, dark)
  --pretty          JSON 들여쓰기
  --toc             Markdown 목차 포함
  --delimiter       CSV 구분자

예시:
  gido export html user-auth           HTML 내보내기
  gido export html --theme dark        다크 테마
  gido export json --pretty            예쁜 JSON
  gido export markdown user-auth --toc 목차 포함 병합
  gido export csv -o requirements.csv  CSV 내보내기
"#)]
    Export {
        #[command(subcommand)]
        action: ExportAction,
    },

    /// 템플릿 동기화 (메인 → 샘플)
    #[command(long_about = r#"
메인 템플릿과 샘플 템플릿 간 동기화를 관리합니다.

메인 템플릿의 구조(프론트매터, 아이콘 등)가 변경되면,
샘플 템플릿들도 동일하게 업데이트해야 합니다.

서브커맨드:
  sync [name]       동기화 실행
  check [name]      동기화 상태 확인
  list              템플릿 목록 조회

옵션:
  --dry-run         변경 없이 미리보기만
  --json            JSON 형식 출력
  -v, --verbose     상세 출력

예시:
  gido template check                    전체 상태 확인
  gido template check docs-site          특정 템플릿 확인
  gido template sync --dry-run           미리보기
  gido template sync                     전체 동기화
  gido template sync docs-site           특정 템플릿 동기화
  gido template list -v                  상세 목록
"#)]
    Template {
        #[command(subcommand)]
        action: TemplateAction,
    },

    // ═══════════════════════════════════════════════════════════════════════════
    // Auto-Fix: 자동 수정
    // ═══════════════════════════════════════════════════════════════════════════

    /// 스펙 자동 수정 (EARS + RFC 2119 준수)
    #[command(long_about = r#"
스펙 파일의 EARS 형식 및 RFC 2119 키워드 오류를 자동으로 수정합니다.

서브커맨드:
  fix [name]        반복 자동 수정 (목표 매치율까지)
  status [name]     스펙별 매치율 현황
  report <name>     반복 리포트 조회

평가기 (--evaluator):
  ears              EARS 형식 검증 (WHEN/IF/THE SYSTEM SHALL)
  rfc               RFC 2119 키워드 검증 (MUST/SHALL/SHOULD/MAY)
  gap               설계-구현 갭 분석
  all               모든 평가기

옵션:
  --until           목표 매치율 (예: --until 90)
  --threshold       목표 매치율 (--until의 별칭)
  --max-iterations  최대 반복 횟수 (기본: 5)
  --evaluator       평가기 선택 (ears, rfc, gap, all)
  --dry-run         수정 없이 분석만
  -v, --verbose     상세 출력
  -o, --output      리포트 파일 생성

예시:
  gido autofix status                       현재 매치율 확인
  gido autofix fix --until 90               90%까지 반복
  gido autofix fix --evaluator ears         EARS 형식만 검증
  gido autofix fix --evaluator rfc          RFC 키워드만 검증
  gido autofix fix --evaluator all          모든 평가기 실행
  gido autofix fix --dry-run -v             드라이런 + 상세
  gido autofix report user-auth             리포트 조회
"#)]
    Autofix {
        #[command(subcommand)]
        action: AutoFixAction,
    },

    // ═══════════════════════════════════════════════════════════════════════════
    // Flow: 병렬 에이전트 오케스트레이션
    // ═══════════════════════════════════════════════════════════════════════════

    /// 병렬 에이전트 오케스트레이션
    #[command(long_about = r#"
다중 에이전트를 병렬 또는 순차로 실행하여 복잡한 작업을 처리합니다.

워크플로우 타입:
  feature   기능 구현 (planner → [tdd ║ security] → review)
  bugfix    버그 수정 (debug → tdd → review)
  refactor  리팩토링 (planner → [tdd ║ review] → verify)
  security  보안 검토 (security → review → verify)
  custom    사용자 정의

에이전트:
  planner           티어 기반 구현 계획
  tdd-implementer   RED-GREEN-REFACTOR TDD 구현
  security-reviewer OWASP + KLAW 보안 검토
  code-reviewer     스펙 준수 및 품질 검사
  debug-agent       체계적 버그 분석

옵션:
  --sequential    순차 실행 (병렬 비활성화)
  --spec <name>   관련 스펙 지정
  --agents <list> 커스텀 에이전트 (쉼표 구분)
  -v, --verbose   상세 출력

예시:
  gido flow feature "사용자 인증 추가"
  gido flow bugfix "로그인 실패"
  gido flow refactor "API 레이어 분리" --sequential
  gido flow security "인증 모듈"
  gido flow custom "작업" --agents "planner,tdd,review"
  gido flow list -v
  gido flow agents --json
"#)]
    Flow {
        #[command(subcommand)]
        action: FlowAction,
    },

    /// Spec-to-code mapping management
    #[command(long_about = r#"
스펙과 코드 파일 간의 명시적 매핑을 관리합니다.

.gido/mappings/requirements.toml 파일에 매핑 정보를 저장하고,
Tree-sitter를 사용하여 함수/메소드를 자동으로 스캔합니다.

사용 예시:
  gido mapping add G-SFR-AUTH-001 src/auth/login.rs
  gido mapping scan src/
  gido mapping list
"#)]
    Mapping {
        #[command(subcommand)]
        action: MappingAction,
    },

    // ═══════════════════════════════════════════════════════════════════════════
    // Phase Web: 웹 대시보드
    // ═══════════════════════════════════════════════════════════════════════════

    /// 웹 대시보드 서버
    #[command(long_about = r#"
GIDO 웹 대시보드를 시작합니다.

스펙 목록, 헌법 준수 현황, 동기화 상태를 웹 브라우저에서 확인할 수 있습니다.

서브커맨드:
  start             웹 서버 시작

옵션:
  -p, --port <port> 포트 번호 (기본: 5555)
  --open            브라우저 자동 열기

예시:
  gido web start              기본 포트(5555)로 시작
  gido web start -p 8080      포트 8080으로 시작
  gido web start --open       브라우저 자동 열기
"#)]
    Web {
        #[command(subcommand)]
        action: WebAction,
    },

    // ==================== Phase 2: New Hierarchical Commands ====================

    /// 코드 관리 (new hierarchical command)
    #[command(long_about = r#"
스펙 기반 코드 생성, 검토, 수정을 수행합니다.

하위 명령어:
  create <spec>  스펙에서 코드 생성 (amen → code create)
  review        코드 검토
  fix           코드 수정
  quality       코드 품질 검사

예시:
  gido code create user-auth       스펙에서 코드 생성
  gido code review                 전체 코드 검토
  gido code fix user-auth          user-auth 스펙 매치율 개선
"#)]
    Code {
        #[command(subcommand)]
        action: CodeAction,
    },

    /// 검사/검증 (new hierarchical command)
    #[command(long_about = r#"
준규 검사, 코드 품질, 보안 검사를 수행합니다.

하위 명령어:
  compliance    AI 기본법 준수 검사
  quality       코드 품질 검사
  security      보안 검사
  spec          스펙 검증

예시:
  gido check compliance input.txt
  gido check quality src/
  gido check security src/
"#)]
    Check {
        #[command(subcommand)]
        action: CheckAction,
    },

    /// 분석 (new hierarchical command)
    #[command(long_about = r#"
갭 분석, 영향 분석, 동기화 상태를 확인합니다.

하위 명령어:
  gap           갭 분석 (스펙 vs 코드)
  impact        변경 영향 분석
  sync          동기화 상태 확인
  diff          Git 기반 변경 비교
  reverse       코드 → 스펙 추출

예시:
  gido analyze gap user-auth
  gido analyze impact user-auth
  gido analyze reverse src/
"#)]
    Analyze {
        #[command(subcommand)]
        action: AnalyzeAction,
    },

    /// 워크플로우 관리 (new hierarchical command)
    #[command(long_about = r#"
개발 워크플로우를 관리합니다.

하위 명령어:
  start         워크플로우 시작
  plan          구현 계획 수립
  execute       계획 실행
  status        진행 상태 확인

예시:
  gido workflow start
  gido workflow plan user-auth
"#)]
    Workflow {
        #[command(subcommand)]
        action: WorkflowAction,
    },

    /// 프로젝트 관리 (new hierarchical command)
    #[command(long_about = r#"
프로젝트 초기화, 도메인/변경 관리를 수행합니다.

하위 명령어:
  init          프로젝트 초기화
  status        프로젝트 상태 확인
  domain        도메인 관리
  change        변경 관리

예시:
  gido project init my-app
  gido project domain add auth
"#)]
    Project {
        #[command(subcommand)]
        action: ProjectAction,
    },

    /// 도구 관리 (new hierarchical command)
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
        action: ToolsAction,
    },

    /// 유틸리티 (new hierarchical command)
    #[command(long_about = r#"
검색, 목록, 내보내기, 감시 등 유틸리티 기능을 제공합니다.

하위 명령어:
  search        스펙 검색
  list          목록 조회
  export        내보내기
  watch         파일 변경 감시

예시:
  gido util search "authentication"
  gido util list specs
  gido util export user-auth --format html
"#)]
    Util {
        #[command(subcommand)]
        action: UtilAction,
    },
}

fn print_logo() {
    println!("{}", LOGO.cyan());
    println!("  {} {}\n", "Spec-Driven Development CLI".cyan(), format!("v{}", VERSION).yellow().bold());
}

fn main() {
    let cli = Cli::parse();

    // 서브커맨드 없으면 웹 대시보드 자동 시작 (포그라운드)
    let command = cli.command.unwrap_or(Commands::Web {
        action: WebAction::Start { port: 5555, host: "127.0.0.1".to_string(), open: true, background: false },
    });

    // Hook 커맨드는 로고 출력 안함 (JSON 출력만)
    if !matches!(command, Commands::Hook { .. }) {
        print_logo();
    }

    match command {
        Commands::Init { name, scope, global, force, clean, platform, dev } => {
            let mode = if clean {
                InitMode::Clean
            } else if force {
                InitMode::Force
            } else {
                InitMode::Merge
            };
            let actual_scope = if global {
                InstallScope::Global
            } else if let Some(s) = scope {
                s
            } else {
                prompt_scope_selection()
            };
            if let Err(e) = init_project(&name, mode, actual_scope, &platform, dev) {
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
            warn_deprecated("gido compliance", "gido check compliance");
            if let Err(e) = handle_compliance(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Spec { action } => {
            if let Err(e) = handle_spec(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Status => {
            if let Err(e) = handle_status() {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Start => {
            if let Err(e) = handle_start() {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Hook { action } => {
            if let Err(e) = handle_hook(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Gap { action } => {
            warn_deprecated("gido gap", "gido analyze gap");
            if let Err(e) = handle_gap(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Reverse { action } => {
            warn_deprecated("gido reverse", "gido analyze reverse");
            if let Err(e) = handle_reverse(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Impact { action } => {
            warn_deprecated("gido impact", "gido analyze impact");
            if let Err(e) = handle_impact(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Watch { action } => {
            if let Err(e) = handle_watch(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Ci { action } => {
            if let Err(e) = handle_ci(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Lsp { action } => {
            if let Err(e) = handle_lsp(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Amen(args) => {
            warn_deprecated("gido amen", "gido code create");
            if let Err(e) = handle_amen(args) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Skill(args) => {
            if let Err(e) = handle_skill(args) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }

        // Domain & Change 관리 명령어
        Commands::Domain { action } => {
            if let Err(e) = handle_domain(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Change { action } => {
            if let Err(e) = handle_change(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }

        // Phase 2: Plugin → CLI 동기화 명령어
        Commands::Plan { action } => {
            if let Err(e) = handle_plan(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Validate { action } => {
            if let Err(e) = handle_validate(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Progress { action } => {
            if let Err(e) = handle_progress(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Dev { action } => {
            if let Err(e) = handle_dev(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Fix { action } => {
            if let Err(e) = handle_fix(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Idea { action } => {
            if let Err(e) = handle_idea(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Quality { action } => {
            warn_deprecated("gido quality", "gido check quality");
            if let Err(e) = handle_quality(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Phase { action } => {
            if let Err(e) = handle_phase(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Chobo { action } => {
            if let Err(e) = handle_chobo(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }

        // Phase 3: sdd-tool 유틸리티 명령어
        Commands::Sync { action } => {
            warn_deprecated("gido sync", "gido analyze sync");
            if let Err(e) = handle_sync(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Diff { action } => {
            warn_deprecated("gido diff", "gido analyze diff");
            if let Err(e) = handle_diff(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Search { action } => {
            warn_deprecated("gido search", "gido util search");
            if let Err(e) = handle_search(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::List { action } => {
            warn_deprecated("gido list", "gido util list");
            if let Err(e) = handle_list(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Export { action } => {
            warn_deprecated("gido export", "gido util export");
            if let Err(e) = handle_export(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Template { action } => {
            if let Err(e) = handle_template(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Autofix { action } => {
            warn_deprecated("gido autofix", "gido code fix");
            if let Err(e) = handle_autofix(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }

        // Flow: 병렬 에이전트 오케스트레이션
        Commands::Flow { action } => {
            if let Err(e) = handle_flow(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }

        // Mapping: 스펙-코드 매핑 관리
        Commands::Mapping { action } => {
            if let Err(e) = handle_mapping(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }

        // Phase Web: 웹 대시보드
        Commands::Web { action } => {
            if let Err(e) = handle_web(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }

        // Phase 2: New Hierarchical Commands
        Commands::Code { action } => {
            if let Err(e) = handle_code(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Check { action } => {
            if let Err(e) = handle_check(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Analyze { action } => {
            if let Err(e) = handle_analyze(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Workflow { action } => {
            if let Err(e) = handle_workflow(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Project { action } => {
            if let Err(e) = handle_project(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Tools { action } => {
            if let Err(e) = handle_tools(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Util { action } => {
            if let Err(e) = handle_util(action) {
                eprintln!("{} {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
    }
}
