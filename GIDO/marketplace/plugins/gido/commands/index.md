# GIDO 슬래시 커맨드

Claude Code에서 사용하는 GIDO 슬래시 커맨드 가이드입니다.

## 개요

```
기도(祈禱) = 스펙 작성      →  아멘 = 코드 생성
기도북(Prayer Book) = 스펙 대시보드
```

## CLI ↔ 스킬 매핑

| 스킬 | CLI 명령어 | 설명 |
|-----|----------|------|
| [`/gido:project:init`](project:init.md) | `gido project init` | 통합 진입점 |
| [`/gido:spec`](spec.md) | `gido spec new` | EARS + RFC 2119 스펙 작성 |
| [`/gido:check:spec`](check:spec.md) | `gido check spec` | 체크리스트 기반 스펙 검토 |
| [`/gido:project:plan`](project:plan.md) | `gido project workflow plan` | 티어 기반 구현 계획 |
| [`/gido:code:create`](code:create.md) | `gido code create` | 스펙 → 코드 TDD 생성 |
| [`/gido:code:analyze`](code:analyze.md) | `gido code analyze` | 코드 경로 분석 |
| [`/gido:code:review`](code:review.md) | `gido code review` | 코드 리뷰 |
| [`/gido:code:fix`](code:fix.md) | `gido code fix` | 코드 수정 (autofix) |
| [`/gido:tdd`](tdd.md) | `gido tdd` | TDD 사이클 |
| [`/gido:project:implement`](project:implement.md) | `gido project workflow feature` | 순차 구현 |
| [`/gido:verify`](verify.md) | `gido verify` | 최종 검증 |
| [`/gido:debug`](debug.md) | `gido debug` | 체계적 디버깅 |
| [`/gido:check:compliance`](check:compliance.md) | `gido check compliance` | AI 기본법 준수 |
| [`/gido:check:quality`](check:quality.md) | `gido check quality` | 코드 품질 검사 |
| [`/gido:quality:report`](quality:report.md) | `gido quality-report` | 품질 리포트 |
| [`/gido:check:security`](check:security.md) | `gido check security` | 보안 취약점 검사 |
| [`/gido:check:gate`](check:gate.md) | `gido check gate` | CI/CD 품질 게이트 |
| [`/gido:analyze:gap`](analyze:gap.md) | `gido analyze gap` | 갭 분석 |
| [`/gido:analyze:impact`](analyze:impact.md) | `gido analyze impact` | 영향 분석 |
| [`/gido:analyze:sync`](analyze:sync.md) | `gido analyze sync` | 동기화 상태 |
| [`/gido:analyze:diff`](analyze:diff.md) | `gido analyze diff` | 변경 비교 |
| [`/gido:analyze:mapping`](analyze:mapping.md) | `gido analyze mapping` | 매핑 조회 |
| [`/gido:muse:analyze`](muse:analyze.md) | `gido analyze muse` | MUSE 패턴 분석 |
| [`/gido:analyze:reverse`](analyze:reverse.md) | `gido analyze reverse` | 코드 → 스펙 역공학 |
| [`/gido:project:status`](project:status.md) | `gido project status` | 프로젝트 상태 |
| [`/gido:project:workflow`](project:workflow.md) | `gido project workflow` | 워크플로우 관리 |
| [`/gido:tools:list`](tools:list.md) | `gido tools list` | 도구 목록 |
| [`/gido:util:search`](util:search.md) | `gido util search` | 스펙 검색 |
| [`/gido:util:list`](util:list.md) | `gido util list` | 목록 조회 |
| [`/gido:util:export`](util:export.md) | `gido util export` | 내보내기 |
| [`/gido:progress`](progress.md) | `gido project status` | 기도북 대시보드 |
| [`/gido:auto`](auto.md) | `gido auto` | 자동화 워크플로우 |
| [`/gido:brainstorm`](brainstorm.md) | `gido brainstorm` | 브레인스토밍 |
| [`/gido:help`](help.md) | `gido help` | 도움말 |

## Chobo (초보자용 PDCA)

| 커맨드 | CLI 명령어 | 설명 |
|--------|----------|------|
| [`/gido:chobo new`](chobo/new.md) | `gido chobo new` | 새 Chobo 스펙 생성 |
| [`/gido:chobo guide`](chobo/guide.md) | `gido chobo guide` | PDCA 가이드 |
| [`/gido:chobo next`](chobo/next.md) | `gido chobo next` | 다음 PDCA 단계 |
| [`/gido:chobo status`](chobo/status.md) | `gido chobo status` | Chobo 상태 |
| [`/gido:chobo list`](chobo/list.md) | `gido chobo list` | Chobo 목록 |
| [`/gido:chobo validate`](chobo/validate.md) | `gido chobo validate` | Chobo 검증 |
| [`/gido:chobo convert`](chobo/convert.md) | `gido chobo convert` | Chobo → GIDO 변환 |
| [`/gido:chobo archive`](chobo/archive.md) | `gido chobo archive` | Chobo 아카이브 |

## Hooks (Claude Code 이벤트 후킹)

| 커맨드 | CLI 명령어 | 설명 |
|--------|----------|------|
| [`/gido:hooks list`](hooks:list.md) | `gido hooks list` | 등록된 훅 목록 |
| [`/gido:hooks register`](hooks:register.md) | `gido hooks register` | 훅 등록 |
| [`/gido:hooks run`](hooks:run.md) | `gido hooks run` | 훅 실행 |
| [`/gido:hooks remove`](hooks:remove.md) | `gido hooks remove` | 훅 삭제 |

## Muse (MUSE 자기강화 학습 시스템)

### Markdown 저장소
| 커맨드 | CLI 명령어 | 설명 |
|--------|----------|------|
| [`/gido:muse init`](muse:init.md) | `gido markdown init` | Markdown 초기화 |
| [`/gido:muse list`](muse:list.md) | `gido markdown list` | 파일 목록 |
| [`/gido:muse read`](muse:read.md) | `gido markdown read` | 파일 읽기 |
| [`/gido:muse append`](muse:append.md) | `gido markdown append` | 엔트리 추가 |
| [`/gido:muse write`](muse:write.md) | `gido markdown write` | 파일 쓰기 |

### 패턴 분석 및 제안
| 커맨드 | CLI 명령어 | 설명 |
|--------|----------|------|
| [`/gido:muse:analyze`](muse:analyze.md) | `gido analyze muse` | MUSE 패턴 분석 |
| [`/gido:muse suggest`](muse:suggest.md) | `gido muse suggest` | 제안 생성 |
| [`/gido:muse suggestions`](muse:suggestions.md) | `gido muse suggestions` | 제안 목록 |

### Claude Code 통합
| 커맨드 | CLI 명령어 | 설명 |
|--------|----------|------|
| [`/gido:muse claude`](muse:claude.md) | `gido claude muse` | MUSE 스킬 명령 |
| [`/gido:muse inject-context`](muse:inject-context.md) | `gido claude inject-context` | 컨텍스트 주입 |

## 표준 워크플로우

### 신규 기능 개발

```mermaid
graph LR
    A["/gido:project:init"] --> B["/gido:spec"]
    B --> C["/gido:project:plan"]
    C --> D["/gido:code:create"]
    D --> E["/gido:code:review"]
    E --> F["/gido:verify"]
```

### 병렬 에이전트 워크플로우

```bash
# 기능 개발 (병렬 에이전트)
/gido:project:workflow feature "결제 시스템 추가"

# 버그 수정 (병렬 에이전트)
/gido:project:workflow bugfix "로그인 실패"

# 보안 검토 (병렬 에이전트)
/gido:project:workflow security "인증 모듈"
```

```
planner → [tdd ║ security] → review
              ↑ 병렬 실행
```

### 버그 수정

```bash
/gido:debug    # 문제 분석
/gido:code:fix      # 수정
/gido:verify   # 검증
```

### 레거시 역공학

```bash
/gido:analyze:reverse src/       # 코드 → 스펙 생성
/gido:reverse-review            # 생성된 스펙 리뷰
/gido:reverse-approve <name>    # 승인
/gido:reverse-finalize <name>   # 최종 확정
```

### 초보자용 PDCA (비개발자/PM/기획자)

```bash
/gido:chobo new 프로젝트명     # Plan: 기획서 생성
/gido:chobo next 프로젝트명    # 다음 단계로 진행
```

```
Plan (기획) → Design (설계) → Check (검증) → Act (완료)
     ↓            ↓             ↓            ↓
requirements.md  design.md  acceptance.md  report.md
                    └── tasks.md ──┘
```

## EARS + RFC 2119 표기법

```markdown
WHEN [조건/이벤트] THE SYSTEM SHALL/MUST/SHOULD/MAY [동작]
```

| 키워드 | 의미 | 예외 허용 |
|--------|------|----------|
| MUST/SHALL | 절대 필수 | 불가 |
| SHOULD | 강력 권장 | 사유 필요 |
| MAY | 선택 사항 | 가능 |

## 티어 시스템

| 아이콘 | 티어 | 의미 | 우선순위 |
|--------|------|------|----------|
| ✅ | MVP | 최소 기능, 필수 구현 | 1st |
| 🔵 | Core | 핵심 기능, 1차 출시 | 2nd |
| 🟡 | Product | 제품 기능, 차후 추가 | 3rd |
| 🔴 | RFP | 제안서 수준, 미래 계획 | 4th |

## Constitution 규칙

| 규칙 | 설명 | 심각도 |
|------|------|--------|
| **K-TDD-001** | 프로덕션 코드 전에 실패하는 테스트 작성 | CRITICAL |
| **K-TDD-002** | 테스트 없이 머지 금지 | CRITICAL |
| **K-SPEC-001** | 스펙에 없는 기능 구현 금지 | CRITICAL |
| **K-SEC-001** | 하드코딩된 시크릿 금지 | CRITICAL |

## 계층형 CLI 명령어 구조 (콜론 매핑)

```
gido
├── code (코드 관리)
│   ├── create <spec>      → /gido:code:create
│   ├── analyze <path>     → /gido:code:analyze
│   ├── review             → /gido:code:review
│   ├── fix <spec>         → /gido:code:fix
│   └── quality            → /gido:check:quality
├── check (검사/검증)
│   ├── compliance <file>  → /gido:check:compliance
│   ├── quality <path>      → /gido:check:quality
│   ├── security <path>     → /gido:check:security
│   ├── spec <name>         → /gido:check:spec
│   ├── gate               → /gido:check:gate
│   └── all                → /gido:quality
├── analyze (분석)
│   ├── gap <spec>          → /gido:analyze:gap
│   ├── impact <spec>       → /gido:analyze:impact
│   ├── sync <spec>         → /gido:analyze:sync
│   ├── diff <spec>         → /gido:analyze:diff
│   ├── mapping            → /gido:analyze:mapping
│   ├── reverse <path>      → /gido:analyze:reverse
│   └── muse               → /gido:muse:analyze
├── project (프로젝트 관리)
│   ├── init <name>         → /gido:project:init
│   ├── plan               → /gido:project:plan
│   ├── implement          → /gido:project:implement
│   ├── status             → /gido:project:status
│   └── workflow           → /gido:project:workflow
│   ├── hada               → /gido:hada
│   ├── domain             → /gido:domain
│   └── change             → /gido:change
├── tools (도구 관리)
│   ├── list               → /gido:tools:list
│   ├── install            → /gido:tools:install
│   └── uninstall          → /gido:tools:uninstall
├── util (유틸리티)
│   ├── search <query>      → /gido:util:search
│   ├── list <target>      → /gido:util:list
│   ├── export <format>    → /gido:util:export
│   └── watch              → /gido:util:watch
└── spec (스펙 관리)
    ├── new <name>         → /gido:spec
    ├── validate           → /gido:validate
    ├── list               → /gido:util:list specs
    └── status <name>       → /gido:spec-status
├── hooks (이벤트 후킹)
│   ├── list               → /gido:hooks:list
│   ├── register           → /gido:hooks:register
│   ├── run <id>           → /gido:hooks:run
│   └── remove <id>        → /gido:hooks:remove
└── muse (MUSE 자기강화 학습 시스템)
    ├── init               → /gido:muse:init
    ├── list               → /gido:muse:list
    ├── read               → /gido:muse:read
    ├── append             → /gido:muse:append
    ├── write              → /gido:muse:write
    ├── suggest            → /gido:muse:suggest
    ├── suggestions        → /gido:muse:suggestions
    ├── claude [cmd]       → /gido:muse:claude
    └── inject-context     → /gido:muse:inject-context
```

## 스킬 형식 (콜론 구분)

```
/gido:<category>:<action>

예시:
/gido:code:create     → gido code create
/gido:check:quality   → gido check quality
/gido:analyze:gap     → gido analyze gap
/gido:project:status  → gido project status
/gido:util:search     → gido util search
```
