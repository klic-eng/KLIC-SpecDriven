---
name: gido:code:analyze
description: 코드 의존성 구조와 관계 분석 시 사용
cli_command: gido code analyze <path> [options]
category: analysis
arguments:
  - name: path
    description: 분석할 코드 경로
    required: true
    type: string
  - name: --format
    description: 출력 형식 (text, json, dot, svg)
    required: false
    type: string
  - name: --depth
    description: 분석 깊이 수준
    required: false
    type: number
examples:
  - command: gido code analyze src/
    description: 소스 코드 의존성 분석
  - command: gido code analyze lib/ --format dot
    description: 시각화를 위한 DOT 그래프 생성
related:
  - gido:analyze:mapping
  - gido:analyze:gap
  - gido:analyze:impact
workflows:
  - name: "코드 분석 워크플로우"
    steps:
      - gido code analyze <path>
      - 의존성 그래프 검토
      - 순환 의존성 식별
      - gido code analyze <path> --format svg
---

# /gido:code:analyze - 코드 의존성 분석

## 개요

코드베이스 의존성 구조와 관계를 분석합니다. 순환 의존성을 감지하고, 모듈 구조를 시각화하며, 의존성 그래프를 생성합니다.

**핵심 원칙**: 코드 구조를 이해하세요. 시각적 분석이 아키텍처 인사이트와 코드 품질 문제를 드러냅니다.

## 사용 시점

**다음 경우에 사용:**
- 코드 의존성 분석
- 순환 의존성 감지
- 모듈 구조 이해
- 리팩토링 계획
- 아키텍처 문서화

**다음 경우에는 사용하지 마세요:**
- 스펙 준수 분석 (대신 `/gido:analyze:gap` 사용)
- 코드 품질 확인 (대신 `gido check quality` 사용)
- 갭 분석 실행 (대신 `/gido:analyze:gap` 사용)

## CLI 명령어

```bash
gido code analyze <path> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `path` | string | 예 | 분석할 코드 경로 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--format` | string | 출력 형식: text, json, dot, svg | text |
| `--depth` | number | 분석 깊이 (1-10) | 5 |
| `--include-external` | flag | 외부 의존성 포함 | false |
| `--group-by` | string | 모듈 그룹화 기준 (module, domain, layer) | module |
| `--output` | path | 파일에 출력 쓰기 | stdout |

## 사용 예시

### 기본 분석

```bash
gido code analyze src/
```

**출력:**
```markdown
## 코드 의존성 분석: src/

### 개요
  모듈: 12
  의존성: 47
  순환 의존성: 2
  최대 깊이: 4

### 모듈 구조

#### 코어 레이어 (3개 모듈)
  - main.rs (루트)
  - lib.rs (내보내기)
  - mod.rs (내부)

#### 서비스 레이어 (5개 모듈)
  - auth.rs → user.rs, token.rs
  - user.rs → database.rs
  - token.rs → crypto.rs
  - content.rs → user.rs
  - database.rs → [external: diesel]

#### API 레이어 (4개 모듈)
  - handlers.rs → service layer (all)
  - middleware.rs → auth.rs
  - routes.rs → handlers.rs
  - ws.rs → handlers.rs

### 순환 의존성 ⚠️

1. **auth.rs ↔ user.rs**
   - auth.rs 사용: user::User, user::find_by_id
   - user.rs 사용: auth::authenticate, auth::Token
   - 영향: 중간
   - 제안: 인증을 별도 모듈로 추출

2. **content.rs ↔ handlers.rs**
   - content.rs 사용: handlers::Response
   - handlers.rs 사용: content::Content
   - 영향: 낮음
   - 제안: 공유 타입 모듈 생성

### 의존성 메트릭
  - 모듈당 평균 의존성: 3.9
  - 최대 의존성: auth.rs (8)
  - 최소 의존성: lib.rs (0)
  - 결합도: 중간

### 권장사항
  - [ ] auth.rs ↔ user.rs 순환 의존성 분리
  - [ ] 공유 타입 추출로 결합도 감소
  - [ ] 서비스를 위한 의존성 주입 고려
```

### DOT 그래프 생성

```bash
gido code analyze src/ --format dot
```

**출력:**
```dot
digraph "Code Dependencies" {
  rankdir=TB;
  node [shape=box, style=rounded];

  // Core Layer
  main [label="main.rs", layer=core];
  lib [label="lib.rs", layer=core];

  // Service Layer
  auth [label="auth.rs", layer=service];
  user [label="user.rs", layer=service];
  token [label="token.rs", layer=service];

  // API Layer
  handlers [label="handlers.rs", layer=api];
  routes [label="routes.rs", layer=api];

  // Dependencies
  auth -> user;
  auth -> token;
  user -> database;
  handlers -> auth;
  handlers -> user;
  routes -> handlers;

  // Circular dependencies (highlighted)
  auth -> user [color=red, penwidth=2];
  user -> auth [color=red, penwidth=2];
}
```

### SVG 시각화 생성

```bash
gido code analyze src/ --format svg --output deps.svg
```

**출력:**
```markdown
✅ SVG 시각화 생성 중...

### 분석 완료
  모듈: 12
  의존성: 47

### SVG 생성
  경로: deps.svg
  형식: SVG
  크기: 800x600

### 시각화 기능:
  - 레이어별 색상 코딩
  - 순환 의존성 강조
  - 방향 화살표
  - LOC 기반 모듈 크기

### 브라우저에서 열기:
  open deps.svg
  # 또는
  xdg-open deps.svg
```

### JSON 형식

```bash
gido code analyze src/ --format json
```

**출력:**
```json
{
  "path": "src/",
  "modules": [
    {
      "name": "auth.rs",
      "layer": "service",
      "dependencies": ["user.rs", "token.rs", "crypto.rs"],
      "dependents": ["handlers.rs", "middleware.rs"],
      "lines_of_code": 245,
      "circular": true
    }
  ],
  "metrics": {
    "total_modules": 12,
    "total_dependencies": 47,
    "circular_dependencies": 2,
    "max_depth": 4,
    "avg_coupling": 3.9
  },
  "issues": [
    {
      "type": "circular_dependency",
      "severity": "medium",
      "modules": ["auth.rs", "user.rs"],
      "suggestion": "인증을 별도 모듈로 추출"
    }
  ]
}
```

### 도메인별 그룹화

```bash
gido code analyze src/ --group-by domain
```

**출력:**
```markdown
## 도메인별 코드 분석

### 인증 도메인
  모듈: auth.rs, token.rs, crypto.rs
  내부 의존성: 5
  외부 의존성: 2

### 사용자 도메인
  모듈: user.rs, profile.rs
  내부 의존성: 3
  외부 의존성: 1

### 콘텐츠 도메인
  모듈: content.rs, draft.rs, publish.rs
  내부 의존성: 7
  외부 의존성: 3

### 교차 도메인 의존성
  auth → user (순환)
  content → user
  publish → auth
```

## 의존성 유형

| 유형 | 기호 | 설명 |
|------|--------|-------------|
| 내부 | → | 코드베이스 내부 |
| 외부 | ⇒ | 외부 라이브러리 |
| 순환 | ↔ | 양방향 의존성 |
| 테스트 | → (test) | 테스트 전용 의존성 |

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:analyze:mapping` | 스펙-코드 매핑 |
| `/gido:analyze:gap` | 갭 분석 |
| `/gido:analyze:impact` | 영향 분석 |

## 팁

- **먼저 시각화**: 시각적 인사이트를 위해 `--format dot` 또는 `--format svg` 사용
- **순환성 확인**: 순환 의존성은 설계 문제를 나타냅니다
- **레이어별 그룹화**: 아키텍처 조직 이해
- **스크립트용 JSON**: 프로그래매틱 분석을 위해 `--format json` 사용

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "경로를 찾을 수 없음" | 경로가 존재하고 코드 파일이 포함되어 있는지 확인 |
| "의존성을 찾을 수 없음" | 언어가 지원되는지 확인 |
| "Graphviz를 찾을 수 없음" | SVG 출력을 위해 graphviz 설치 |
| "모듈이 너무 많음" | `--depth`로 분석 제한 |

## 종료 코드

| 코드 | 의미 | 동작 |
|------|---------|--------|
| 0 | 분석 완료 | 결과 검토 |
| 1 | 경로를 찾을 수 없음 | 경로 확인 |
| 2 | 코드 파일 없음 | 디렉토리 내용 확인 |
| 3 | 분석 에러 | 파일 형식 확인 |

## 아키텍처 인사이트

### 건전한 아키텍처

**특징:**
- 단방향 의존성
- 명확한 레이어 분리
- 최소 순환 의존성
- 모듈 간 낮은 결합도

**예시:**
```
API → Service → Repository → Database
```

### 문제 있는 아키텍처

**경고 신호:**
- 순환 의존성
- 양방향 의존성
- 깊은 의존성 체인
- 높은 결합도

**예시:**
```
API ↔ Service ↔ Repository (순환)
```

## 리팩토링 권장사항

### 순환 의존성 분리

```rust
// 이전 (순환)
// auth.rs가 user::User 사용
// user.rs가 auth::Token 사용

// 이후 (분리)
// auth.rs가 user::UserId 사용
// user.rs가 auth::TokenId 사용
// 공유 타입 모듈 생성
```

### 서비스 추출

```rust
// 이전: 높은 결합도
handlers.rs → auth, user, content, database

// 이후: 서비스 레이어
handlers.rs → services
services → auth, user, content, database
```

## 분석 깊이

| 깊이 | 범위 | 사용 사례 |
|-------|-------|----------|
| 1 | 직접 의존성만 | 빠른 확인 |
| 3 | 모듈 수준 분석 | 표준 검토 |
| 5 | 깊은 의존성 체인 | 전체 분석 |
| 10 | 완전한 추적적 폐쇄 | 포괄적 감사 |

## 다른 도구와 통합

```bash
# 분석 후 시각화
gido code analyze src/ --format dot | dot -Tsvg > deps.svg

# 스펙과 비교
gido code analyze src/ --format json > code-deps.json
gido analyze mapping --format json > spec-mapping.json
# 두 파일 비교
```
