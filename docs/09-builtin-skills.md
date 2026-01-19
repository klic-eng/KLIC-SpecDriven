# 9. 내장 스킬 & 자동 품질

## 9.1 내장 스킬 시스템 (Built-in Skills)

### 개요

GIDO는 **All-in-One** 패키지로, 별도 스킬 설치 없이 모든 핵심 기능을 제공한다.

```
┌─────────────────────────────────────────────────────────────┐
│                      GIDO Package                           │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐          │
│  │  Core       │  │  Quality    │  │  Workflow   │          │
│  ├─────────────┤  ├─────────────┤  ├─────────────┤          │
│  │ • gido-plan │  │ • Linter    │  │ • gido-spec │          │
│  │ • gido-bootstrap│ • Formatter│  │ • gido-amen │          │
│  │ • gido-reverse│  │ • TDD      │  │ • gido-review│         │
│  └─────────────┘  └─────────────┘  └─────────────┘          │
│                                                              │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐          │
│  │  Guidelines │  │  Hooks      │  │  Updater    │          │
│  ├─────────────┤  ├─────────────┤  ├─────────────┤          │
│  │ • TypeScript│  │ • PostWrite │  │ • Version   │          │
│  │ • Python    │  │ • PreCommit │  │ • Auto-fix  │          │
│  │ • React     │  │ • OnSave    │  │ • Migration │          │
│  └─────────────┘  └─────────────┘  └─────────────┘          │
└─────────────────────────────────────────────────────────────┘
```

### 내장 스킬 목록

#### Core Skills

| 스킬 | 명령어 | 설명 |
|------|--------|------|
| Plan | `/gido-plan` | 21개 질문 기반 기획 |
| Hada | `/gido-hada` | 창의적 도메인 연결 (10개 분야) |
| Bootstrap | `/gido-bootstrap` | 프로젝트 초기화 |
| Reverse | `/gido-reverse` | 레거시 역공학 |

#### Quality Skills

| 스킬 | 명령어 | 설명 |
|------|--------|------|
| Linter | (자동) | 코드 작성 후 자동 린팅 |
| Formatter | (자동) | 코드 작성 후 자동 포맷팅 |
| Debug | `/gido-debug` | 체계적 디버깅 |
| Review | `/gido-review` | 2단계 코드 리뷰 |

#### Workflow Skills

| 스킬 | 명령어 | 설명 |
|------|--------|------|
| Spec | `gido spec` | 스펙 관리 |
| Amen | `gido amen` | 기도 강림 (코드 생성) |
| Trust | `/gido-trust` | TRUST 5 검증 |

---

## 9.2 자동 코드 품질 시스템

### Post-Write Hook (자동 린팅/포맷팅)

```
코드 작성 완료
       │
       ▼
 파일 확장자 확인
       │
  ┌────┴────┐
  │         │
.py       .ts/.tsx
  │         │
  ▼         ▼
ruff      eslint
mypy      tsc
       │
       ▼
  문제 발견?
       │
  ┌────┴────┐
 No        Yes
  │         │
  ▼         ▼
✅ 통과   ⚠️ 알림 + 자동 수정
```

### 지원 도구

| 언어 | 린터 | 포맷터 |
|------|------|--------|
| Python | ruff, mypy | ruff format, black |
| TypeScript | eslint, tsc | biome, prettier |
| Go | golangci-lint | gofmt |
| Rust | clippy | rustfmt |

---

[← 설정](./08-preferences.md) | [목차](../SKILL-DESIGN.md) | [가이드라인 →](./10-guidelines.md)
