# 9. 내장 스킬 & 자동 품질

## 15. 내장 스킬 시스템 (Built-in Skills)

### 15.1 개요

KLIC/GIDO는 **All-in-One** 패키지로, 별도 스킬 설치 없이 모든 핵심 기능을 제공한다.

```
┌─────────────────────────────────────────────────────────────┐
│                    KLIC / GIDO Package                       │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐          │
│  │  Core       │  │  Quality    │  │  Workflow   │          │
│  ├─────────────┤  ├─────────────┤  ├─────────────┤          │
│  │ • *-plan    │  │ • Linter    │  │ • *-spec    │          │
│  │ • *-bootstrap│  │ • Formatter │  │ • *-run     │          │
│  │ • *-reverse │  │ • TDD       │  │ • *-review  │          │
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

* = klic 또는 gido
```

### 15.2 내장 스킬 목록

#### Core Skills

| 스킬 | KLIC | GIDO | 설명 |
|------|------|------|------|
| Plan | `/klic-plan` | `/gido-plan` | 21개 질문 기반 기획 |
| Hada | `/klic-hada` | `/gido-hada` | 창의적 도메인 연결 (10개 분야) |
| Bootstrap | `/klic-bootstrap` | `/gido-bootstrap` | 프로젝트 초기화 |
| Reverse | `/klic-reverse` | `/gido-reverse` | 레거시 역공학 |

#### Quality Skills

| 스킬 | KLIC | GIDO | 설명 |
|------|------|------|------|
| Linter | (자동) | (자동) | 코드 작성 후 자동 린팅 |
| Formatter | (자동) | (자동) | 코드 작성 후 자동 포맷팅 |
| Debug | `/klic-debug` | `/gido-debug` | 체계적 디버깅 |
| Review | `/klic-review` | `/gido-review` | 2단계 코드 리뷰 |

#### Workflow Skills

| 스킬 | KLIC | GIDO | 설명 |
|------|------|------|------|
| Spec | `/klic-spec` | `/gido-spec` | 스펙 관리 |
| Run | `/klic-run` | `/gido-run` | 스펙 기반 구현 |
| Trust | `/klic-trust` | `/gido-trust` | TRUST 5 검증 |

---

## 16. 자동 코드 품질 시스템

### 16.1 Post-Write Hook (자동 린팅/포맷팅)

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

### 16.2 지원 도구

| 언어 | 린터 | 포맷터 |
|------|------|--------|
| Python | ruff, mypy | ruff format, black |
| TypeScript | eslint, tsc | biome, prettier |
| Go | golangci-lint | gofmt |
| Rust | clippy | rustfmt |

---

[← 설정](./08-preferences.md) | [목차](../SKILL-DESIGN.md) | [가이드라인 →](./10-guidelines.md)
