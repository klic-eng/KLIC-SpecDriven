---
name: impact
description: 영향 분석. 스펙/코드 변경이 프로젝트에 미치는 영향 범위 분석.
disable-model-invocation: true
argument-hint: "<spec|file|symbol|graph> <target> [options]"
---

# GIDO Impact - 영향 분석

스펙 변경 또는 코드 변경이 프로젝트에 미치는 영향을 분석합니다.

## 사용법

```bash
/gido:impact <subcommand> <target> [options]

# 서브커맨드
spec <name>       스펙 변경 영향 분석
file <path>       파일 변경 영향 분석
symbol <name>     심볼(함수/클래스) 변경 영향 분석
graph <path>      의존성 그래프 생성

# 옵션
--simulate        시뮬레이션 모드
--reverse         역방향 분석 (이 파일에 영향 주는)
-o, --output      출력 파일
--format          그래프 형식 (mermaid, dot)
```

## 영향 범위

| 범위 | 설명 |
|------|------|
| 직접 영향 | 직접 참조하는 파일/함수 |
| 간접 영향 | 전이적으로 영향받는 코드 |
| 테스트 영향 | 관련 테스트 파일 |

## 예시

```bash
# 스펙 변경 영향 분석
/gido:impact spec user-auth

# 시뮬레이션 모드
/gido:impact spec user-auth --simulate

# 파일 변경 영향 분석
/gido:impact file src/auth.rs

# 역방향 분석
/gido:impact file src/auth.rs --reverse

# 심볼 영향 분석
/gido:impact symbol login

# 의존성 그래프 생성
/gido:impact graph src/ -o deps.md
```

## 출력 예시

```
🔍 Impact Analysis: user-auth
═══════════════════════════════════════════════

  직접 영향 (5개 파일):
  ─────────────────────────────────────────────
  src/auth/login.rs         → 수정 필요
  src/auth/jwt.rs           → 수정 필요
  src/middleware/auth.rs    → 확인 필요
  src/routes/user.rs        → 확인 필요
  src/models/user.rs        → 영향 없음

  간접 영향 (3개 파일):
  ─────────────────────────────────────────────
  src/routes/api.rs         → 전이적 영향
  src/main.rs               → 전이적 영향
  src/config.rs             → 전이적 영향

  테스트 영향 (2개 파일):
  ─────────────────────────────────────────────
  tests/auth_test.rs        → 테스트 수정 필요
  tests/integration.rs      → 확인 필요

  📊 영향도 요약: 10개 파일, 5개 함수
```

## 시각화

### Mermaid (기본)

```mermaid
graph TD
    A[user-auth] --> B[login.rs]
    A --> C[jwt.rs]
    B --> D[middleware/auth.rs]
    C --> D
    D --> E[routes/user.rs]
```

### DOT (Graphviz)

`--format dot` 옵션으로 PDF/SVG/PNG 변환 가능

## CLI 동일 명령어

```bash
gido impact spec user-auth
gido impact spec user-auth --simulate
gido impact file src/auth.rs
gido impact file src/auth.rs --reverse
gido impact symbol login
gido impact graph src/ -o deps.md
```
