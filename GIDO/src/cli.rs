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
#[command(version = "0.1.0")]
#[command(about = "GIDO - 스펙 주도 개발 CLI")]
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
	action: crate::commands::spec::SpecAction,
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
        action: crate::commands::gap::GapAction,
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
        action: crate::commands::reverse::ReverseAction,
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
        action: crate::commands::impact::ImpactAction,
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
  gido amen user-auth                   코드 생성
  gido amen user-auth --tdd             TDD 모드
  gido amen user-auth --iterate         자동 반복 개선
  gido amen user-auth --dry-run         시뮬레이션
"#)]
    Amen {
        #[command(flatten)]
        args: crate::commands::amen::AmenArgs,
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
	action: crate::commands::chobo::ChoboAction,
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
        action: crate::commands::search::SearchAction,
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
        action: crate::commands::list::ListAction,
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
        action: crate::commands::export::ExportAction,
    },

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
        action: crate::commands::autofix::AutoFixAction,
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
	action: crate::commands::code::CodeAction,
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
	action: crate::commands::check::CheckAction,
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
	action: crate::commands::analyze::AnalyzeAction,
    },

    /// 프로젝트 관리 (new hierarchical command)
    #[command(long_about = r#"
프로젝트 초기화, 워크플로우, 인지적 사고, 도메인/변경 관리를 수행합니다.

하위 명령어:
  init          프로젝트 초기화
  status        프로젝트 상태 확인
  workflow      워크플로우 관리 (세션 + 병렬 에이전트)
  hada          인지적 사고 (생각하는 AI)
  domain        도메인 관리
  change        변경 관리

워크플로우 하위 명령어:
  start         워크플로우 세션 시작
  plan          구현 계획 수립
  feature       기능 구현 (planner → [tdd ║ security] → review)
  bugfix        버그 수정 (debug → tdd → review)
  list          워크플로우 목록

Hada 하위 명령어 (인지적 사고):
  think         전체 Paradox 워크플로우 (4에이전트 + 조율자)
  inverter      역전 사고 (위험/실패 분석)
  reducer       제1원리 (사고 해체)
  moonshoter    10X 사고 (질적 도약)
  governor      원칙 관리 (시스템화)
  list          에이전트 목록

예시:
  gido project init my-app
  gido project status
  gido project workflow start
  gido project workflow feature "사용자 인증 추가"
  gido project hada think "새로운 기능 아이디어"
  gido project hada inverter "계획 위험 분석"
  gido project domain add auth
"#)]
    Project {
        #[command(subcommand)]
	action: crate::commands::project::ProjectAction,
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
	action: crate::commands::tools::ToolsAction,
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
	action: crate::commands::util::UtilAction,
    },

    /// Hooks 관리 (Claude Code 이벤트 후킹)
    #[command(long_about = r#"
Claude Code 호환 이벤트 후킹(Hooks)을 관리합니다.

서브커맨드:
  list            등록된 훅 목록 조회
  register        훅 등록 (JSON 파일 또는 대화형)
  run <id>        훅 실행 (테스트)
  remove <id>     훅 삭제
  trigger <event> 이벤트 트리거 (session-start, post-write, pre-tool, stop)

등록 방법:
   1. JSON 파일: gido hooks register --file hook.json
  2. 대화형: gido hooks register --id my-hook --name "My Hook" --event PreToolUse --script ./script.sh

옵션:
  --verbose       상세 출력

훅 구조 (JSON):
  {
    "id": "my-hook",
    "name": "My Hook",
    "matcher": {
      "type": "EventEquals",
      "event": "PreToolUse"
    },
    "script": "./script.sh"
  }

지원 이벤트:
  UserPromptSubmit    사용자 프롬프트 제출 전
  PreToolUse         도구 사용 전
  PostToolUse        도구 사용 후
  Stop               세션 종료 시

예시:
  gido hooks list                    등록된 훅 목록
  gido hooks register --file hook.json    JSON 파일로 등록
  gido hooks register --id lint --name "Lint Hook" --event PreToolUse --script ./lint.sh
  gido hooks run lint --event PreToolUse   훅 테스트 실행
  gido hooks remove lint                훅 삭제
  gido hooks trigger session-start     세션 시작 트리거
  gido hooks trigger post-write        파일 작성 후 트리거
  gido hooks trigger pre-tool          도구 실행 전 트리거
  gido hooks trigger stop              세션 종료 트리거
"#)]
    Hooks {
        #[command(subcommand)]
        action: crate::commands::hooks::HooksAction,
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

옵션:
  --force         강제 초기화 (기존 파일 백업 후 덮어쓰기)
  --content       목록 조회 시 내용도 표시
  --type          파일 타입 지정
  --title         엔트리 제목
  --tags          엔트리 태그 (쉼표로 구분)

예시:
  gido markdown init                        Markdown 초기화
  gido markdown list                        파일 목록
  gido markdown list --content              내용 포함 목록
  gido markdown read --type memory          memory.md 읽기
  gido markdown append --type memory --title "프로젝트 규칙" --content "내용" --tags "규칙,중요"
  gido markdown write --type soul --content $'# SOUL\n...'
"#)]
    Markdown {
        #[command(subcommand)]
        action: crate::commands::markdown::MarkdownAction,
    },

    /// MUSE 자기강화 학습 시스템
    #[command(long_about = r#"
MUSE (Memory-Understanding-Skill-Evolution) 패턴 생성 시스템입니다.

서브커맨드:
  suggest        패턴에서 제안 생성 (SKILL.md, 규칙, 훅)
  suggestions   대기 중인 제안 목록

옵션:
  --analyze      패턴 분석 후 제안 생성 (자동)

예시:
  gido muse suggest           제안 생성
  gido muse suggestions       제안 목록

워크플로우:
  1. 개발 중 관찰 데이터 자동 수집
  2. gido analyze muse        패턴 분석
  3. gido muse suggest         제안 생성
  4. gido muse suggestions     제안 확인
"#)]
    Muse {
        #[command(subcommand)]
        action: crate::commands::muse::MuseCommand,
    },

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
  --background   백그라운드 실행

예시:
  gido web start                    웹 대시보드 시작
  gido web start --port 3000        포트 3000 사용
  gido web start --open             브라우저 자동 열기
  gido web stop                     서버 중지
  gido web status                   상태 확인
"#)]
    Web {
        #[command(subcommand)]
        action: crate::commands::web::WebAction,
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

옵션:
  --query <q>          검색어 (inject-context)

예시:
  gido claude muse ""                    대시보드
  gido claude muse patterns TDD          패턴 검색
  gido claude muse instincts testing     본능 목록
  gido claude muse search "borrow"       검색
  gido claude inject-context --query TDD 컨텍스트 주입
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
}

/// GIDO 로고와 버전 출력
pub fn print_logo() {
    println!("{}", LOGO.cyan());
    println!("  {} {}\n", "스펙 주도 개발 CLI".cyan(), format!("v{}", VERSION).yellow().bold());
}
