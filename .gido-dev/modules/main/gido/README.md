# GIDO

**기도(祈禱) - Spec-Driven Development CLI** - AI와 함께하는 명세 기반 개발 도구

## 개요

GIDO는 **Claude Code**와 함께 사용하도록 설계된 명세 기반 개발(Spec-Driven Development) CLI입니다. **슬래시 커맨드**를 통해 AI와 대화하며 명세를 작성하고, 코드를 구현합니다.

### 핵심 개념

| 용어 | 의미 |
|------|------|
| **기도(祈禱)** | 스펙/요구사항 문서 |
| **아멘** | 스펙을 코드로 변환 |
| **기도북** | 스펙 대시보드 |

### 기술 스택

- **EARS + RFC 2119**: 요구사항 표기법
- **TDD**: RED → GREEN → REFACTOR 사이클
- **Constitution**: 프로젝트 핵심 원칙

---

## 설치

```bash
# Rust CLI 설치
cargo install gido

# 또는 소스에서 빌드
git clone https://github.com/your-repo/gido.git
cd gido
cargo build --release
```

---

## 빠른 시작

```bash
# 1. 프로젝트 초기화
gido init

# 2. Claude Code 실행
claude

# 3. 슬래시 커맨드로 워크플로우 시작
/gido:start
```

---

## 전체 워크플로우

```
┌─────────────────────────────────────────────────────────────┐
│                   GIDO 슬래시 커맨드 워크플로우                │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  1. /gido:start     → 워크플로우 시작                       │
│     │                                                       │
│     ▼                                                       │
│  2. /gido:spec      → 스펙(기도) 작성 (EARS + RFC 2119)     │
│     │                                                       │
│     ▼                                                       │
│  3. /gido:plan      → 구현 계획 수립                        │
│     │                                                       │
│     ▼                                                       │
│  4. /gido:amen      → TDD 기반 코드 생성 (아멘)             │
│     │                                                       │
│     ▼                                                       │
│  5. /gido:review    → 코드 리뷰                             │
│     │                                                       │
│     ▼                                                       │
│  6. /gido:verify    → 최종 검증                             │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

---

## 슬래시 커맨드

`gido init` 실행 시 `.claude/commands/gido/`에 자동 생성됩니다.

### 핵심 워크플로우

| 커맨드 | 설명 |
|--------|------|
| `/gido:start` | 통합 진입점 |
| `/gido:spec` | 스펙(기도) 작성 |
| `/gido:plan` | 구현 계획 |
| `/gido:amen` | TDD 구현 |
| `/gido:validate` | 스펙 검증 |

### 개발 도구

| 커맨드 | 설명 |
|--------|------|
| `/gido:tdd` | TDD 사이클 관리 |
| `/gido:implement` | 순차 구현 |
| `/gido:review` | 코드 리뷰 |
| `/gido:verify` | 최종 검증 |

### 문제 해결

| 커맨드 | 설명 |
|--------|------|
| `/gido:fix` | 빌드/오류 수정 |
| `/gido:debug` | 체계적 디버깅 |
| `/gido:brainstorm` | 아이디어 탐색 |

### 유틸리티

| 커맨드 | 설명 |
|--------|------|
| `/gido:progress` | 기도북 (진행 상황) |
| `/gido:help` | 도움말 |

---

## 스펙 형식 (EARS + RFC 2119)

```markdown
## 요구사항

AUTH-001: 로그인
WHEN 사용자가 유효한 자격증명을 제출하면
THE SYSTEM SHALL JWT 토큰을 반환해야 한다 (MUST)
```

### RFC 2119 키워드

| 키워드 | 의미 |
|--------|------|
| **MUST/SHALL** | 절대 필수 |
| **SHOULD** | 권장 (예외 허용) |
| **MAY** | 선택적 |

---

## 디렉토리 구조

```
your-project/
├── .gido/
│   ├── constitution.toml    # 프로젝트 헌법
│   ├── preferences.toml     # 사용자 설정
│   └── config/              # 설정 파일
│
├── .specs/                  # 스펙 문서
│   └── <feature>/
│       ├── requirements.md  # 요구사항 (EARS + RFC 2119)
│       ├── design.md        # 설계 문서
│       └── tasks.md         # 태스크 목록
│
└── .claude/
    ├── commands/gido/       # GIDO 슬래시 커맨드
    ├── skills/gido/         # GIDO 스킬
    └── agents/              # 에이전트
```

---

## CLI 명령어

```bash
gido init                    # 프로젝트 초기화
gido init -w all             # 모든 워크플로우 설치
gido validate                # 스펙 검증
gido validate --ci           # CI 모드
```

---

## Constitution 규칙

⚠️ 위반 시 실행 차단:

| 규칙 | 설명 |
|------|------|
| **TEST_001** | 테스트 먼저 작성 필수 |
| **TEST_002** | 테스트 없이 머지 금지 |
| **SPEC_001** | 스펙에 없는 기능 구현 금지 |
| **SEC_001** | 하드코딩된 시크릿 금지 |

---

## 라이선스

MIT License
