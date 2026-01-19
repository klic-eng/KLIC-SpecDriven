# Spec-Driven Development - 통합 스킬 설계서

> **Version:** 3.2.0
> **Date:** 2026-01-19
> **Status:** Draft

---

## 개요

5개 기존 스킬의 장점을 통합하고, Kiro IDE의 Spec-Driven 방식을 적용하여 일관된 개발 워크플로우를 제공한다.

### GIDO 테마

| 항목 | 내용 |
|------|------|
| **프리픽스** | `gido`, `gido-*` |
| **컨셉** | Creative, Indie |
| **설치** | `cargo install gido` |

### 통합 대상 스킬

| # | 스킬 | 핵심 기능 |
|---|------|----------|
| 1 | Socrates | 21개 질문 기반 기획 |
| 2 | SDD-Tool | 레거시 역공학 |
| 3 | Bootstrap | 풀스택 프로젝트 초기화 |
| 4 | Superpowers | TDD, 디버깅, 2단계 리뷰 |
| 5 | TRUST 5 | 품질 프레임워크 |

### 핵심 특징

- **EARS + RFC 2119 표기법**: `WHEN [조건] THE SYSTEM SHALL/MUST/SHOULD/MAY [동작]`
  - EARS로 조건-동작 구조화 (WHEN, WHILE, WHERE 등)
  - RFC 2119로 강제 수준 명시 (MUST/SHOULD/MAY)
- **3파일 구조**: requirements.md, design.md, tasks.md
- **All-in-One**: 하나만 설치하면 모든 기능 사용
- **Rust 기반**: 단일 바이너리, 크로스 플랫폼, 빠른 실행

---

## 목차

### Part 1: 기본

| # | 문서 | 설명 |
|---|------|------|
| 1 | [개요](./docs/01-overview.md) | 목적, 통합 대상, Kiro 장점 |
| 2 | [진입점 매트릭스](./docs/02-entry-points.md) | 비개발자/개발자 × 신규/레거시 |
| 3 | [워크플로우](./docs/03-workflow.md) | 전체 흐름, 4가지 시나리오 |
| 4 | [파일 구조 & 표기법](./docs/04-file-structure.md) | .specs/, EARS + RFC 2119 |

### Part 2: 품질

| # | 문서 | 설명 |
|---|------|------|
| 5 | [Hooks & TRUST 5](./docs/05-hooks-trust.md) | Agent Hooks, 품질 프레임워크 |
| 6 | [Superpowers](./docs/06-superpowers.md) | TDD, 디버깅, 2단계 리뷰 |

### Part 3: 사용법

| # | 문서 | 설명 |
|---|------|------|
| 7 | [명령어 & 예시](./docs/07-commands.md) | 명령어 레퍼런스, 시나리오 |
| 8 | [설정 & 헌법](./docs/08-preferences.md) | preferences.toml, constitution.toml |

### Part 4: 시스템

| # | 문서 | 설명 |
|---|------|------|
| 9 | [내장 스킬 & 품질](./docs/09-builtin-skills.md) | All-in-One, 자동 린팅/포맷팅 |
| 10 | [가이드라인](./docs/10-guidelines.md) | TypeScript, React, Python |
| 11 | [설치 & 업데이트](./docs/11-installation.md) | Rust, cargo install, 업데이트 |
| 12 | [Bootstrap 상세](./docs/12-bootstrap.md) | 에이전트 팀, 풀스택 스캐폴딩 |

---

## 빠른 시작

### 설치

```bash
# GIDO
cargo install gido

# 또는 원클릭 설치
curl -fsSL https://gido.dev/install.sh | bash
```

### 초기화

```bash
gido init
```

### 진입점

| 사용자 | 프로젝트 | 명령어 | 비고 |
|--------|----------|--------|------|
| 초보 개발자/비개발자 | 신규 | `/gido-plan` | **21개 질문** |
| 초보 개발자/비개발자 | 레거시 | `/gido-plan --analyze` | **21개 질문** |
| 개발자 | 신규 | `/gido-spec new {name}` | 직접 작성 |
| 개발자 | 레거시 | `/gido-reverse` | 역공학 |

> 21개 질문(Socrates)은 **초보 개발자/비개발자**를 위한 기능입니다.

---

## 워크플로우

### 전체 개발 흐름

```mermaid
flowchart TD
    START([프로젝트 시작]) --> INIT{초기화 여부}
    INIT -->|미초기화| GIDO_INIT["gido init"]
    INIT -->|이미 초기화됨| SELECT_USER{사용자 유형}

    GIDO_INIT --> SELECT_USER

    SELECT_USER -->|초보 개발자/비개발자| PLAN["/gido-plan<br/>21개 질문 기획"]
    SELECT_USER -->|개발자| CHECK_PROJECT{프로젝트 유형}

    PLAN --> HADA_Q7{Q7 완료}
    HADA_Q7 -->|hada 실행| HADA["/gido-hada<br/>창의적 연결"]
    HADA_Q7 -->|건너뛰기| DOCS[기획 문서 생성]
    HADA --> DOCS

    DOCS --> SPECS["/gido-spec new<br/>스펙 생성"]

    CHECK_PROJECT -->|신규| DIRECT_SPEC["/gido-spec new<br/>직접 스펙 작성"]
    CHECK_PROJECT -->|레거시| REVERSE["/gido-reverse<br/>역공학"]

    REVERSE --> SPECS
    DIRECT_SPEC --> SPECS

    SPECS --> VALIDATE["gido spec validate<br/>검증"]
    VALIDATE --> AMEN["gido amen<br/>기도 강림<br/>코드 생성"]

    AMEN --> TRUST["/gido-trust<br/>TRUST 5 검증"]
    TRUST --> REVIEW["/gido-review<br/>2단계 리뷰"]

    REVIEW --> PUSH["gido push<br/>기도 올림<br/>PR 생성"]

    PUSH --> ANSWER["gido prayer-book answer<br/>응답 표시"]
    ANSWER --> ARCHIVE["gido prayer-book archive<br/>아카이빙"]

    ARCHIVE --> COMPLETE([기도 응답 완료])

    %% 개발 루프
    COMPLETE -.->|새 기도| SPECS

    %% 품질 검사
    VALIDATE -.->|품질 불통과| FIX{수정 여부}
    FIX -->|자동 수정| AUTO_FIX[--auto-fix]
    FIX -->|수정 안 함| REPORT["gido report<br/>리포트"]

    AUTO_FIX --> VALIDATE
    REPORT --> STOP([중단])

    %% 디버깅
    AMEN -.->|버그 발생| DEBUG["/gido-debug<br/>체계적 디버깅"]
    DEBUG --> AMEN

    style PLAN fill:#e1f5fe
    style HADA fill:#fff3e0
    style SPECS fill:#f3e5f5
    style AMEN fill:#e8f5e9
    style PUSH fill:#fff9c4
    style ANSWER fill:#c8e6c9
    style COMPLETE fill:#a5d6a7
```

### 시나리오별 워크플로우

#### 시나리오 1: 신규 프로젝트 (초보 개발자/비개발자)

```mermaid
flowchart LR
    A[아이디어] --> B["/gido-plan<br/>21개 질문"]
    B --> C[Q1~Q6: 기본 정보]
    C --> D[Q7: 핵심 기능]
    D --> E{hada 실행?}
    E -->|예| F["/gido-hada<br/>10가지 도메인 연결"]
    E -->|아니오| G[Q8~Q21]
    F --> G
    G --> H[기획 문서 자동 생성]
    H --> I["/gido-spec new<br/>스펙 변환"]
    I --> J["gido amen<br/>코드 생성"]
    J --> K["gido push<br/>PR 생성"]

    style B fill:#e1f5fe
    style F fill:#fff3e0
    style I fill:#f3e5f5
    style J fill:#e8f5e9
```

#### 시나리오 2: 신규 프로젝트 (개발자)

```mermaid
flowchart LR
    A[명세서/아이디어] --> B["/gido-spec new<br/>직접 스펙 작성"]
    B --> C["gido spec validate<br/>EARS+RFC 2119 검증"]
    C --> D{검증 통과?}
    D -->|예| E["gido amen<br/>코드 생성"]
    D -->|아니오| F[수정]
    F --> C
    E --> G["/gido-trust<br/>TRUST 5 검증"]
    G --> H["/gido-review<br/>2단계 리뷰"]
    H --> I["gido push<br/>PR 생성"]

    style B fill:#f3e5f5
    style C fill:#fff9c4
    style E fill:#e8f5e9
    style G fill:#c8e6c9
```

#### 시나리오 3: 레거시 프로젝트 분석

```mermaid
flowchart LR
    A[레거시 코드] --> B["/gido-reverse<br/>역공학"]
    B --> C[코드 분석]
    C --> D[스펙 추출]
    D --> E["gido spec validate<br/>검증"]
    E --> F{추가 개발?}
    F -->|예| G["gido amen<br/>코드 생성"]
    F -->|아니오| H["gido prayer-book<br/>문서화"]
    G --> I["gido push<br/>PR 생성"]

    style B fill:#fff3e0
    style D fill:#f3e5f5
    style G fill:#e8f5e9
```

#### 시나리오 4: 기도 실행 및 PR 생성

```mermaid
flowchart TD
    A[스펙 완료] --> B["gido amen &lt;id&gt;<br/>기도 강림"]
    B --> C{dry-run?}
    C -->|예| D[시뮬레이션]
    C -->|아니오| E[코드 생성]
    D --> F{확인 후 실행?}
    F -->|예| E
    F -->|아니오| STOP([중단])

    E --> G["/gido-trust<br/>TRUST 5 검증"]
    G --> H{품질 점수}
    H -->|80점 이상| I["/gido-review<br/>2단계 리뷰"]
    H -->|80점 미만| J{수정?}
    J -->|예| K["/gido-debug<br/>디버깅"]
    J -->|아니오| L["gido report<br/>리포트"]

    I --> M["gido push &lt;id&gt;<br/>PR 생성"]
    K --> E

    M --> N{통합 대상}
    N -->|GitHub| O["gido integrate github"]
    N -->|Jira| P["gido integrate jira"]
    N -->|Slack| Q["gido integrate slack"]

    O --> R["gido prayer-book answer<br/>응답 표시"]
    P --> R
    Q --> R

    R --> S([기도 응답 완료])

    style B fill:#e8f5e9
    style E fill:#c8e6c9
    style G fill:#fff9c4
    style I fill:#e1f5fe
    style M fill:#f3e5f5
    style R fill:#a5d6a7
    style S fill:#81c784
```

### 명령어 조합 예시

#### 예시 1: 완전한 기도 사이클

```bash
# 1. 기도(스펙) 작성
gido spec new user-auth

# 2. 기도 검증
gido spec validate user-auth

# 3. 기도 상태 확인
gido spec status user-auth

# 4. 기도 강림 (코드 생성)
gido amen user-auth --template rest-api --test-framework jest

# 5. TRUST 5 검증
/gido-trust

# 6. 2단계 리뷰
/gido-review

# 7. 기도 올림 (PR 생성)
gido push user-auth --to github --notify

# 8. 응답 표시
gido prayer-book answer user-auth --quality 95

# 9. 아카이빙
gido prayer-book archive user-auth
```

#### 예시 2: 레거시 프로젝트 분석

```bash
# 1. 역공학
/gido-reverse

# 2. 추출된 스펙 검토
gido prayer-book list --status draft

# 3. 스펙 검증
gido spec validate reverse-extracted-001

# 4. 영향 분석
gido impact reverse-extracted-001 --dot

# 5. 리포트 생성
gido report --format html --output ./reports/legacy-analysis.html
```

#### 예시 3: 워크플로우 자동화

```bash
# 1. 워크플로우 시작
gido workflow start --name "shopping-cart"

# 2. Git 훅 설정
gido git setup-hooks

# 3. CI/CD 설정
gido cicd setup --platform github --workflow nodejs

# 4. GitHub 연동
gido integrate github --create-pr --webhook

# 5. Slack 알림 설정
gido integrate slack --notify --channel "#dev-notifications"
```

---

## 핵심 명령어

### 슬래시 명령어 (Claude Code)

| 명령어 | 설명 |
|--------|------|
| `gido init` | 프로젝트 초기화 |
| `/gido-plan` | 21개 질문 기반 기획 |
| `/gido-hada {idea}` | hada: 10가지 도메인 창의적 연결 (역사/산업/인문학/트렌드/과학/예술/문학/음악/IT/사무실) |
| `/gido-spec new {name}` | 새 스펙 생성 |
| `/gido-spec validate` | 스펙 검증 |
| `/gido-reverse` | 레거시 역공학 |
| `/gido-run {feature}` | 스펙 기반 구현 |
| `/gido-trust` | TRUST 5 검증 |
| `/gido-debug` | 체계적 디버깅 |
| `/gido-review` | 2단계 코드 리뷰 |
| `/gido-bootstrap` | 프로젝트 스캐폴딩 |

### CLI 서브명령어 (터미널)

#### 기도(스펙) 관리
```bash
gido spec new <name>           # 새 스펙 작성 (--title, --description, --domain, --intensity)
gido spec validate <id>        # 스펙 검증 (--auto-fix, --strict)
gido spec status <id>          # 스펙 상태 확인 (--all)
gido spec quality <id>         # 스펙 품질 점검 (--threshold, --details)
```

#### 기도 실행
```bash
gido amen <id>                 # 기도 강림 (코드 생성) (--template, --test-framework, --dry-run)
gido push <id>                 # 기도 올림 (PR 생성) (--to, --notify, --all)
```

#### 기도북 (스펙 대시보드)
```bash
gido prayer-book stats         # 기도북 통계 (--json)
gido prayer-book list          # 기도 목록 (--status, --domain, --intensity)
gido prayer-book answer <id>   # 기도 응답 표시 (--quality)
gido prayer-book archive <id>  # 기도 아카이빙
gido prayer-book delete <id>   # 기도 삭제
gido prayer-book manifest <id> # 응답 기록 (PR, commit 연결)
```

#### 통합
```bash
gido integrate github          # GitHub 연동 (--create-pr, --webhook)
gido integrate jira            # Jira 연동 (--create-issue, --project)
gido integrate slack           # Slack 연동 (--notify, --channel)
```

#### 워크플로우
```bash
gido workflow start            # 워크플로우 시작 (--name, --skip-validate)
gido git setup-hooks           # Git 훅 설정 (--force)
gido cicd setup                # CI/CD 설정 (--platform, --workflow)
```

#### 분석
```bash
gido impact <id>               # 영향 분석 (--dot, --format)
gido reverse <path>            # 역추출 (--output, --format)
gido diff <id>                 # 스펙 비교 (--base, --head)
```

#### 보고서
```bash
gido report                     # 리포트 생성 (--format, --output, --id)
gido search <query>             # 스펙 검색 (--status, --domain)
gido export                     # 데이터 내보내기 (--format, --output)
```

#### 헌법 & 도메인
```bash
gido constitution               # 헌법 관리 (--init, --validate, --add-principle)
gido domain                     # 도메인 관리 (--create, --list, --link)
gido context                    # 컨텍스트 관리 (--set, --show, --clear)
gido change <id>                # 변경 제안 (--title, --base)
```

### 명령어 매핑

| 기능 | GIDO | 이전 |
|------|------|------|
| 기획 | `/gido-plan` | `/socrates` |
| 창의적 연결 | `/gido-hada` | Socrates 세렌디피티 → hada로 독립 |
| 스펙 | `/gido-spec` | `/spec` |
| 역공학 | `/gido-reverse` | `/sdd-reverse` |
| 실행 | `/gido-run` | `/run` |
| 품질 | `/gido-trust` | `/trust` |
| 디버깅 | `/gido-debug` | `/debug` |
| 리뷰 | `/gido-review` | `/review` |
| 부트스트랩 | `/gido-bootstrap` | `/bootstrap` |

---

## 파일 구조

```
프로젝트/
├── .gido/                   # GIDO 설정
│   ├── preferences.toml     # 사용자 설정
│   └── constitution.toml    # 헌법 (절대 규칙)
│
├── .specs/                  # 스펙 파일
│   └── {feature}/
│       ├── requirements.md  # EARS + RFC 2119 형식
│       ├── design.md        # 아키텍처
│       └── tasks.md         # 체크리스트
│
├── .sdd/                    # 역공학
│   └── .reverse-drafts/
│
├── .trust/                  # TRUST 5
│   └── config.yaml
│
└── .hooks/                  # Agent Hooks
    └── on_save.yaml
```

---

## 용어집

| 용어 | 설명 |
|------|------|
| GIDO | Creative, Indie 테마 브랜드 |
| **기도 (Prayer)** | Spec / 요구사항. 소망하는 기능을 명시하는 문서 |
| **아멘 (Amen)** | 기도의 응답을 확신하며 실행 (코드 생성) |
| **기도북 (Prayer Book)** | 모든 기도(스펙)의 목록과 상태를 관리하는 대시보드 |
| **응답 (Answer)** | 기도가 이루어짐 (구현 완료) |
| **강림 (Descend)** | 기도한 내용이 코드로 생성되어 내려옴 |
| **올림 (Push)** | 기도를 PR로 올려 제출 |
| **헌법 (Constitution)** | 프로젝트의 절대 위반 불가 규칙 |
| hada | 세렌디피티(Serendipity) 기능의 한국어 브랜딩. 10가지 도메인(역사/산업/인문학/트렌드/과학/예술/문학/음악/IT/사무실)과 아이디어를 창의적으로 연결 |
| EARS | Easy Approach to Requirements Syntax (조건-동작 구조: WHEN, WHILE, WHERE 등) |
| RFC 2119 | 요구사항 강제 수준 키워드 (MUST/SHALL, SHOULD, MAY) |
| TDD | Test-Driven Development |
| TRUST 5 | Test-first, Readable, Unified, Secured, Trackable |
| Preferences | 사용자별 코드 스타일/성향 설정 |

---

**Document Version:** 3.2.0
**Last Updated:** 2026-01-19
**Changelog:**
- v3.2.0 - 전체 워크플로우 추가 (Mermaid 다이어그램, 4가지 시나리오, 명령어 조합 예시)
- v3.1.0 - 기도(Prayer) 체계 서브명령어 추가 (amen, prayer-book, integrate, workflow 등)
- v3.0.0 - GIDO 단일 테마로 통합 (KLIC 제거)
- v2.1.3 - hada 도메인 확장 (8→10개: IT, 사무실 추가)
- v2.1.2 - hada 브랜딩 추가 (세렌디피티 → hada로 독립형 명령어)
- v2.1.1 - EARS + RFC 2119 결합 사용 방식으로 표기법 표준화, 진입점 매트릭스 정제
- v2.1.0 - KLIC/GIDO 두 가지 테마 명령어 체계 도입
