# Spec-Driven Development - 통합 스킬 설계서
> **Version:** 3.2.0
> **Date:** 2026-01-19
> **Status:** Draft

---

## 개요

5개 기존 스킬의 장점을 통합하고, Kiro IDE의 Spec-Driven 방식을 활용하여 완전한 개발 워크플로우를 제공한다.

### GIDO 테마

| 항목 | 내용 |
|------|------|
| **에일리어스** | `gido`, `gido-*` |
| **컨셉** | Creative, Indie |
| **설치** | `cargo install gido` |

### 통합 대상 스킬

| # | 스킬 | 핵심 기능 |
|---|------|----------|
| 1 | Socrates | 21개 질문 기반 기획 |
| 2 | SDD-Tool | 레거시 역추출 |
| 3 | Bootstrap | 기술스택 프로젝트 초기화 |
| 4 | Superpowers | TDD, 서브에이전트 2단계 리뷰 |
| 5 | TRUST 5 | 품질 프레임워크 |

### 핵심 특징

- **EARS + RFC 2119 표기법**: `WHEN [조건] THE SYSTEM SHALL/MUST/SHOULD/MAY [동작]`
  - EARS는 조건-동작 구조화 (WHEN, WHILE, WHERE 등)
  - RFC 2119는 강제 수준 명시 (MUST/SHOULD/MAY)
- **영어 사고 (English Thinking)**: LLM의 모든 추론은 영어로 수행
  - Constitution 구조로 강제 (THINK_001, THINK_002)
  - 영어로 생각, 한국어로 출력
- **toon 토큰 최적화**: JSON → toon 압축으로 30~50% 토큰 절감
  - 질문은 toon 형식으로 압축 전송
  - 응답은 JSON으로 수신 (기존 파서 호환)
- **3파일 구조**: requirements.md, design.md, tasks.md
- **All-in-One**: 하나만 설치하면 모든 기능 사용
- **Rust 기반**: 단일 바이너리, 크로스 플랫폼, 빠른 실행

---

## 목차

### Part 1: 기본

| # | 문서 | 설명 |
|---|------|------|
| 1 | [개요](./docs/01-overview.md) | 목적, 통합 대상, Kiro 차별점 |
| 2 | [진입점 매트릭스](./docs/02-entry-points.md) | 비개발자/개발자 × 신규/레거시 |
| 2.5 | [소크라테스 21개 질문](./docs/13-21-questions.md) | /gido-plan 질문 목록, hada 도메인 |
| 2.6 | [토큰 최적화](./docs/14-token-optimization.md) | toon 압축, 30~50% 절감 |
| 3 | [워크플로우](./docs/03-workflow.md) | 전체 흐름, 4가지 시나리오 |
| 4 | [파일 구조 & 표기법](./docs/04-file-structure.md) | .specs/, EARS + RFC 2119 |

### Part 2: 품질

| # | 문서 | 설명 |
|---|------|------|
| 5 | [Hooks & TRUST 5](./docs/05-hooks-trust.md) | Agent Hooks, 품질 프레임워크 |
| 6 | [Superpowers](./docs/06-superpowers.md) | TDD, 서브에이전트 2단계 리뷰 |

### Part 3: 활용법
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
| 12 | [Bootstrap 상세](./docs/12-bootstrap.md) | 사이트 앱, 기술스택 스캐폴딩 |

---

## 빠른 시작

### 설치

```bash
# GIDO
cargo install gido

# 또는 스크립트 설치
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
| 개발자 | 레거시 | `/gido-reverse` | 역추출 |

> 21개 질문(Socrates)은 **초보 개발자/비개발자**를 위한 기능입니다.

---

## 워크플로우
전체 워크플로우, 시나리오별 상세 가이드, 명령어 조합 예시는 **[docs/03-workflow.md](./docs/03-workflow.md)**를 참고하세요.

### 워크플로우 개요

**[docs/03-workflow.md](./docs/03-workflow.md)** 에서 다음을 확인할 수 있습니다:

- **전체 개발 흐름**: 프로젝트 시작부터 완료까지의 전체 과정
- **시나리오별 워크플로우**:
  - 시나리오 1: 신규 프로젝트 (초보 개발자/비개발자)
  - 시나리오 2: 신규 프로젝트 (개발자)
  - 시나리오 3: 레거시 프로젝트 분석
  - 시나리오 4: 기도 실행 및 PR 생성
- **명령어 조합 예시**: 완전한 기도 사이클, 레거시 분석, 워크플로우 자동화
---

## 핵심 명령어
### 슬래시 명령어(Claude Code)

| 명령어 | 설명 |
|--------|------|
| `gido init` | 프로젝트 초기화 |
| `/gido-plan` | 21개 질문 기반 기획 |
| `/gido-hada {idea}` | hada: 10가지 도메인 창의적 해결 (예술/상업/학문적/트렌드/과학/역사/문학/음악/IT/업무) |
| `/gido-spec new {name}` | 새 스펙 생성 |
| `/gido-spec validate` | 스펙 검증 |
| `/gido-reverse` | 레거시 역추출 |
| `/gido-run {feature}` | 스펙 기반 구현 |
| `/gido-trust` | TRUST 5 검증 |
| `/gido-debug` | 체계적 디버깅 |
| `/gido-review` | 2단계 코드 리뷰 |
| `/gido-bootstrap` | 프로젝트 스캐폴딩 |

### CLI 서브명령어(확장용)

#### 기도(스펙) 관리
```bash
gido spec new <name>           # 새 스펙 생성 (--title, --description, --domain, --intensity)
gido spec validate <id>        # 스펙 검증 (--auto-fix, --strict)
gido spec status <id>          # 스펙 상태 확인 (--all)
gido spec quality <id>         # 스펙 품질 평가 (--threshold, --details)
```

#### 기도 실행
```bash
gido amen <id>                 # 기도 강림 (코드 생성) (--template, --test-framework, --dry-run)
gido push <id>                 # 기도 올림 (PR 생성) (--to, --notify, --all)
```

#### 기도북 (스펙 대시보드)
```bash
gido book stats         # 기도북 통계 (--json)
gido book list          # 기도 목록 (--status, --domain, --intensity)
gido book answer <id>   # 기도 응답 표시 (--quality)
gido book archive <id>  # 기도 아카이빙
gido book delete <id>   # 기도 삭제
gido book manifest <id> # 응답 기록 (PR, commit 연결)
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
| 창의적 해결 | `/gido-hada` | Socrates 세렌디피티 → hada로 분리 |
| 스펙 | `/gido-spec` | `/spec` |
| 역추출 | `/gido-reverse` | `/sdd-reverse` |
| 실행 | `/gido-run` | `/run` |
| 품질 | `/gido-trust` | `/trust` |
| 디버깅 | `/gido-debug` | `/debug` |
| 리뷰 | `/gido-review` | `/review` |
| 부트스트랩 | `/gido-bootstrap` | `/bootstrap` |

---

## 파일 구조

```
프로젝트/
├── .gido-dev/                   # GIDO 설정
│   ├── preferences.toml     # 사용자 설정
│   ├── constitution.toml    # 헌법 (절대 규칙)
├── .specs/                  # 스펙 파일
│   └── {feature}/
│       ├── requirements.md  # EARS + RFC 2119 형식
│       ├── design.md        # 아키텍처
│       └── tasks.md         # 체크리스트
├── .sdd/                    # 역추출
│   └── .reverse-drafts/
├── .trust/                  # TRUST 5
│   └── config.yaml
└── .hooks/                  # Agent Hooks
    └── on_save.yaml
```

---

## 용어집
| 용어 | 설명 |
|------|------|
| GIDO | Creative, Indie 테마 브랜드 |
| **기도 (Prayer)** | Spec / 요구사항. 희망하는 기능을 명시하는 문서 |
| **아멘 (Amen)** | 기도의 응답을 수신하며 실행 (코드 생성) |
| **기도북 (Prayer Book)** | 모든 기도(스펙)의 목록과 상태를 관리하는 대시보드 |
| **응답 (Answer)** | 기도가 이루어짐 (구현 완료) |
| **강림 (Descend)** | 기도의 내용이 코드로 생성되어 내려옴 |
| **올림 (Push)** | 기도를 PR로 올려 제출 |
| **헌법 (Constitution)** | 프로젝트의 절대 불변 규칙 |
| hada | 세렌디피티(Serendipity) 기능의 한국어 브랜드. 10가지 도메인(예술/상업/학문적/트렌드/과학/역사/문학/음악/IT/업무)에서 아이디어를 창의적으로 해결 |
| EARS | Easy Approach to Requirements Syntax (조건-동작 구조: WHEN, WHILE, WHERE 등) |
| RFC 2119 | 요구사항 강제 수준 키워드 (MUST/SHALL, SHOULD, MAY) |
| TDD | Test-Driven Development |
| TRUST 5 | Test-first, Readable, Unified, Secured, Trackable |
| Preferences | 사용자별 코드 스타일 및 선호 설정 |

---

**Document Version:** 3.2.0
**Last Updated:** 2026-01-19
**Changelog:**
- v3.2.0 - 전체 워크플로우 추가 (Mermaid 다이어그램, 4가지 시나리오, 명령어 조합 예시)
- v3.1.0 - 기도(Prayer) 체계 서브명령어 추가 (amen, book, integrate, workflow 등)
- v3.0.0 - GIDO 단일 테마로 통합 (KLIC 제거)
- v2.1.3 - hada 도메인 확장 (8→10개, IT, 업무 추가)
- v2.1.2 - hada 브랜드 추가 (세렌디피티 → hada로 분리된 명령어)
- v2.1.1 - EARS + RFC 2119 결합 활용 방식으로 표기법 수정, 진입점 매트릭스 삭제
- v2.1.0 - KLIC/GIDO 두 가지 테마 명령어 체계 도입
