# GIDO Marketplace

GIDO(Get It Done with Order) 플러그인을 배포하는 Claude Code 마켓플레이스입니다.

## Quick Start

### 1. 마켓플레이스 등록

```bash
# 로컬 경로에서 등록
claude plugin marketplace add /path/to/GIDO/marketplace

# GitHub에서 등록 (출시 후)
claude plugin marketplace add github:klic-sdd/gido-marketplace
```

### 2. 플러그인 설치

```bash
# gido 플러그인 설치
claude plugin install gido
```

### 3. 설치 확인

```bash
# 설치된 플러그인 목록
claude plugin list
```

## Available Plugins

### gido

EARS + RFC 2119 기반의 스펙 주도 개발 방법론 플러그인

**대상 사용자:**
- **GIDO**: 개발자 - EARS + RFC 2119 엄격한 스펙
- **Chobo**: 비개발자 (PM, 기획자) - PDCA 간소화 스펙

---

## GIDO Commands (개발자용)

| 커맨드 | 설명 |
|--------|------|
| `/gido:start` | 기능 개발 시작 |
| `/gido:spec` | 스펙 작성 (EARS + RFC 2119) |
| `/gido:plan` | 구현 계획 (티어별 분류) |
| `/gido:amen` | TDD 구현 (Spec → Code) |
| `/gido:tdd` | TDD 워크플로우 |
| `/gido:verify` | 검증 |
| `/gido:review` | 코드 리뷰 |
| `/gido:debug` | 디버깅 |
| `/gido:fix` | 버그 수정 |
| `/gido:progress` | 진행 상황 |
| `/gido:auto` | 자동 워크플로우 |
| `/gido:brainstorm` | 브레인스토밍 |
| `/gido:validate` | 스펙 검증 |
| `/gido:reverse` | 코드 → 스펙 역변환 |
| `/gido:spec-check` | 스펙 체크 |
| `/gido:help` | 도움말 |

### 기본 워크플로우

```bash
# 1. 기능 시작
/gido:start user-login

# 2. 스펙 작성
/gido:spec user-login

# 3. 계획 수립
/gido:plan user-login

# 4. TDD 구현
/gido:amen user-login

# 5. 검증
/gido:verify user-login
```

---

## Chobo Commands (비개발자용)

비개발자(PM, 기획자)를 위한 간소화된 PDCA 워크플로우입니다.

| 커맨드 | 설명 |
|--------|------|
| `/chobo:new` | 새 스펙 생성 (PDCA 5파일) |
| `/chobo:list` | 스펙 목록 조회 |
| `/chobo:status` | 스펙 상태 확인 |
| `/chobo:next` | 다음 단계 안내 |
| `/chobo:guide` | PDCA 가이드 |
| `/chobo:validate` | 스펙 검증 |
| `/chobo:archive` | 완료 스펙 아카이브 |
| `/chobo:convert` | GIDO 스펙으로 변환 |

### PDCA 5파일 구조

```
.gido/specs/chobo/{name}/
├── requirements.md   # (P)lan - 요구사항
├── design.md         # (D)esign - 설계
├── tasks.md          # (C)heck - 작업목록
├── acceptance.md     # (A)ct - 수용기준
└── report.md         # 최종 보고서
```

### 기본 워크플로우

```bash
# 1. 새 스펙 생성
/chobo:new user-login

# 2. PDCA 순서대로 작성
# requirements.md → design.md → tasks.md → acceptance.md

# 3. 진행 상태 확인
/chobo:status user-login
/chobo:next user-login

# 4. 검증
/chobo:validate user-login

# 5. 완료 후 개발자 인계
/chobo:convert user-login  # → GIDO 형식으로 변환
```

---

## Chobo → GIDO 변환

```
Chobo (초보)           →    GIDO (기도)
─────────────────────────────────────────
PDCA 5파일             →    EARS + RFC 2119
requirements.md (P)    →    requirements.md (EARS)
design.md (D)          →    design.md (아키텍처)
tasks.md (C)           →    tasks.md (티어별)
acceptance.md (A)      →    수용 기준 통합
report.md              →    status.toml
```

PM/기획자가 Chobo로 기획 → `/chobo:convert`로 변환 → 개발자가 GIDO로 구현

---

## Agents

### GIDO Agents (개발자용)

| 에이전트 | 설명 |
|----------|------|
| `spec-writer` | EARS + RFC 2119 스펙 작성 전문 |
| `tdd-implementer` | TDD 사이클 구현 전문 |

### Chobo Agents (비개발자용)

| 에이전트 | 설명 |
|----------|------|
| `pdca-guide` | PDCA 단계별 기획 가이드 - 친화적 질문으로 스펙 작성 도우미 |
| `spec-converter` | Chobo → GIDO 변환 전문 - EARS + RFC 2119 형식으로 자동 변환 |

### pdca-guide 사용 예시

```
사용자: "로그인 기능 기획해줘"
    ↓
에이전트 질문:
- "이 기능으로 해결하려는 문제가 뭔가요?"
- "어떤 사용자가 쓰나요?"
- "필수 기능과 선택 기능은?"
    ↓
requirements.md, design.md 자동 생성
```

### spec-converter 변환 예시

```markdown
# Chobo 원본
- 사용자가 로그인할 수 있어야 함

# GIDO 변환 결과
(MVP) **[G-SFR-AUTH-001]** User Login
- WHEN user submits valid credentials
  THE SYSTEM SHALL authenticate and return session (MUST)
```

---

## Directory Structure

```
marketplace/
├── .claude-plugin/
│   └── marketplace.json      # Marketplace manifest
├── plugins/
│   └── gido/                 # Plugin directory (v0.1.3)
│       ├── .claude-plugin/
│       │   └── plugin.json   # Plugin manifest
│       ├── skills/
│       │   ├── gido/         # GIDO skills (5개)
│       │   └── chobo/        # Chobo skills (1개)
│       ├── commands/
│       │   ├── gido/         # GIDO commands (18개)
│       │   └── chobo/        # Chobo commands (9개)
│       └── agents/
│           ├── gido/         # GIDO agents (2개)
│           └── chobo/        # Chobo agents (2개)
└── README.md
```

## Troubleshooting

### 커맨드가 인식되지 않는 경우

```bash
# 1. 플러그인 재설치
claude plugin uninstall gido
claude plugin install gido

# 2. Claude Code 재시작
# 터미널 종료 후 다시 시작

# 3. 캐시 확인
ls ~/.claude/plugins/cache/gido-marketplace/
```

### 마켓플레이스 등록 실패

```bash
# marketplace.json 검증
claude plugin marketplace validate /path/to/marketplace

# 경로 확인 (절대 경로 사용)
claude plugin marketplace add "$(pwd)/marketplace"
```

## Publishing

GitHub에 퍼블리시 후:

```bash
# 사용자가 등록
claude plugin marketplace add github:klic-sdd/gido-marketplace

# 플러그인 설치
claude plugin install gido
```

## License

MIT License - KLIC Engineering
