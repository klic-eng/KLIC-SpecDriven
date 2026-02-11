---
name: gido:muse:analyze
description: 자기강화 학습(MUSE 시스템)을 위한 개발 패턴 분석 시 사용
cli_command: gido analyze muse [action] [options]
category: muse
arguments:
  - name: action
    description: 수행할 작업 (analyze, extract, learn, suggest)
    required: false
    type: string
  - name: --domain
    description: 분석할 도메인 (authentication, database, api 등)
    required: false
    type: string
  - name: --pattern
    description: 패턴 타입 (instinct, skill, rule, hook)
    required: false
    type: string
  - name: --confidence
    description: 최소 신뢰도 임계값 (0.0-1.0)
    required: false
    type: number
  - name: --output
    description: 분석 결과를 파일로 저장
    required: false
    type: string
  - name: --format
    description: 출력 형식 (json, jsonl, markdown)
    required: false
    type: string
examples:
  - command: gido analyze muse analyze --domain authentication
    description: 인증 도메인 패턴 분석
  - command: gido analyze muse extract --pattern skill --output SKILL.md
    description: 패턴에서 재사용 가능한 스킬 추출
  - command: gido analyze muse learn --confidence 0.8
    description: 80%+ 신뢰도 패턴 학습
related:
  - gido:muse:suggest
  - gido:muse:status
  - gido:spec
  - gido:quality:report
workflows:
  - name: "MUSE 학습 워크플로우"
    steps:
      - gido:muse:analyze
      - gido:muse:extract
      - gido:muse:learn
      - gido:muse:suggest
---

# /gido:muse:analyze - MUSE 패턴 분석

## 개요

자기강화 학습을 위한 개발 패턴을 분석합니다. 코드와 세션에서 재사용 가능한 지식(본능, 스킬, 규칙, 훅)을 추출합니다.

**핵심 원칙**: 모든 세션에서 학습하세요. 패턴이 지식이 되고, 지식이 자동화가 됩니다.

**MUSE** = Meta-cognitive Universal Self-improvement Engine - 개발 패턴을 관찰, 학습, 진화하는 시스템

## 사용 시점

**사용 경우:**
- 코드에서 재사용 가능한 패턴을 추출할 때
- 성공적인 구현에서 스킬을 생성할 때
- 코딩 습관과 본능을 학습할 때
- 자동화된 제안을 빌드할 때
- 도메인별 패턴을 분석할 때
- 세션 후 지식 추출 시

**사용하지 않는 경우:**
- 단순히 코드를 볼 때 (대신 에디터 사용)
- 빠른 코드 리뷰 (대신 `/gido:code:review` 사용)
- 스펙 검증 (대신 `/gido:check:spec` 사용)

## CLI 명령어

```bash
gido analyze muse <action> [options]
```

## 작업

| 작업 | 설명 | 기본값 |
|--------|-------------|---------|
| `analyze` | 코드베이스 패턴 분석 | analyze |
| `extract` | 특정 패턴 타입 추출 | - |
| `learn` | MUSE 메모리에 패턴 학습 | - |
| `suggest` | 패턴에서 제안 생성 | - |
| `status` | MUSE 학습 상태 표시 | - |

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `action` | string | 아니오 | 수행할 작업 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--domain` | string | 분석할 도메인 | 모든 도메인 |
| `--pattern` | string | 패턴 타입: instinct, skill, rule, hook | 모든 타입 |
| `--confidence` | number | 최소 신뢰도 (0.0-1.0) | 0.5 |
| `--output` | string | 결과를 파일로 저장 | stdout |
| `--format` | string | 출력: json, jsonl, markdown | jsonl |
| `--verbose` | flag | 상세 분석 출력 | false |

## MUSE 패턴 타입

### 1. 본능 (Instincts)

무의식적인 코딩 습관과 마이크로 패턴:

```json
{
  "id": "instinct_001",
  "pattern": "error_handling",
  "trigger": "function that returns Result",
  "action": "use ? operator for propagation",
  "confidence": 0.95,
  "occurrences": 42
}
```

**예시:**
- 오류 처리 패턴 (Result/Option 전파)
- 명명 규칙 (Rust용 snake_case)
- 가져오기 순서 패턴
- 주석 스타일 선호도

### 2. 스킬 (Skills)

상위 수준 재사용 가능 기능:

```markdown
# SKILL.md

## 패턴: 인증 흐름

### 사용 시점
사용자 로그인, 토큰 검증, 세션 관리

### 구현
1. 자격증명 검증
2. JWT 토큰 생성
3. 클라이언트에 반환

### 파일
- src/auth/login.rs
- src/auth/token.rs
- tests/auth_test.rs
```

**예시:**
- API 엔드포인트 패턴
- 데이터베이스 쿼리 패턴
- 프론트엔드 컴포넌트 패턴
- 테스트 구성 패턴

### 3. 규칙 (Rules)

강제 가능한 코딩 표준:

```json
{
  "rule": "K-QUAL-001",
  "name": "순환 복잡도 제한",
  "check": "함수 내 의사결정점 계산",
  "limit": 10,
  "severity": "high",
  "autofix": "더 작은 함수 추출"
}
```

**예시:**
- 복잡도 제한
- 보안 요구사항
- 성능 가이드라인
- 테스트 표준

### 4. 훅 (Hooks)

자동화용 트리거 포인트:

```json
{
  "event": "pre_tool_use",
  "condition": "tool == 'Write' && file.endsWith('.ts')",
  "action": "run_prettier",
  "enabled": true
}
```

**예시:**
- 사전 커밋 검증
- 사후 편집 포맷팅
- 테스트 실행 트리거
- 문서 생성

## 사용 예시

### 도메인 패턴 분석

```bash
gido analyze muse analyze --domain authentication
```

**출력:**
```markdown
## MUSE 분석: authentication

### 발견된 패턴: 12개

#### 본능 (8개)
| 패턴 | 신뢰도 | 발생 횟수 |
|---------|------------|-------------|
| JWT 토큰 생성 | 95% | 42 |
| Argon2id로 비밀번호 해싱 | 88% | 15 |
| ? 연산자로 오류 전파 | 92% | 67 |
| 검증 실패 시 조기 반환 | 85% | 23 |

#### 스킬 (3개)
| 스킬 | 파일 | 재사용성 |
|-------|-------|-------------|
| 로그인 흐름 | auth/login.rs, api/auth.rs | 높음 |
| 토큰 갱신 | auth/refresh.rs, tests/ | 중간 |
| 비밀번호 재설정 | auth/reset.rs | 높음 |

#### 규칙 (1개)
| 규칙 | 심각도 | 강제화 |
|------|----------|-------------|
| 평문 비밀번호 금지 | 중요 | ✅ 활성 |

### 학습 기회
- 로그인 흐름을 재사용 가능한 스킬로 추출
- 토큰 만료 처리 규칙 생성
- OAuth 통합 본능 추가

### 다음 단계
1. 추출: `gido analyze muse extract --pattern skill --domain auth`
2. 학습: `gido analyze muse learn --confidence 0.8`
3. 제안: `gido analyze muse suggest --domain auth`
```

### 패턴 추출

```bash
gido analyze muse extract --pattern skill --domain authentication --output SKILL.md
```

분석된 패턴에서 재사용 가능한 스킬을 추출합니다.

### 패턴 학습

```bash
gido analyze muse learn --confidence 0.8
```

**출력:**
```markdown
## MUSE 학습 상태

### 새로 학습된 패턴: 8개

#### 높은 신뢰도 (≥80%)
- ✅ JWT 토큰 생성 (95%)
- ✅ Argon2id로 비밀번호 해싱 (88%)
- ✅ 오류 전파 (92%)

#### 중간 신뢰도 (60-79%)
- ⚠️ 토큰 갱신 로테이션 (75%)
- ⚠️ OAuth 통합 (68%)

### 메모리 업데이트
- instincts.jsonl: +8개 항목
- skills/: +3개 새 스킬
- rules/: +1개 새 규칙

### 신뢰도 점수: 82/100
```

### 제안 생성

```bash
gido analyze muse suggest --domain authentication
```

**출력:**
```markdown
## MUSE 제안: authentication

패턴을 기반으로 제안:

### 1. 토큰 갱신 로테이션 구현
**신뢰도**: 95% (42회 발생)
**패턴**: 항상 사용 시 갱신 토큰 로테이션

```rust
// auth/refresh.rs에서 감지된 패턴
pub fn rotate_refresh_token(old: Token) -> NewToken {
    // 일관된 접근 방식
}
```

### 2. 오류 응답 표준화
**신뢰도**: 88% (23회 발생)
**패턴**: 인증 실패용 ApiError enum 사용

```rust
// 표준화된 패턴
pub enum AuthError {
    InvalidCredentials,
    TokenExpired,
    AccountLocked,
}
```

### 3. OAuth 통합 추가
**유사성**: 기존 인증 패턴과 78% 유사
**신뢰도**: 중간 - 수동 검토 필요
```

### 상태 보고서

```bash
gido analyze muse status
```

**출력:**
```markdown
## MUSE 학습 상태

### 메모리
| 타입 | 개수 | 마지막 업데이트 |
|------|-------|--------------|
| 본능 | 156 | 2분 전 |
| 스킬 | 42 | 1시간 전 |
| 규칙 | 15 | 어제 |
| 훅 | 8 | 3일 전 |

### 신뢰도 분포
| 범위 | 개수 |
|-------|-------|
| 90-100% | 45 |
| 80-89% | 38 |
| 70-79% | 27 |
| < 70% | 46 |

### 상위 도메인
| 도메인 | 패턴 | 평균 신뢰도 |
|--------|----------|----------------|
| authentication | 42 | 85% |
| database | 38 | 82% |
| api | 35 | 78% |
| testing | 31 | 91% |

### 학습 추세
```
학습된 패턴
      |
  180  |                    ●
      |               ●
  120  |          ●
      |     ●
   60  |●
      +---------------------
        W1  W2  W3  W4  오늘
```

## 신뢰도 수준

| 수준 | 범위 | 설명 | 조치 |
|-------|-------|-------------|--------|
| **숙련** | 90-100% | 일관되고 증명된 패턴 | 자동 적용 |
| **강력** | 80-89% | 신뢰할 수 있는 패턴 | 능동적 제안 |
| **개발 중** | 70-79% | 발전 중인 패턴 | 확인 후 제안 |
| **탐색 중** | < 70% | 실험적 패턴 | 수동 검토만 |

## MUSE 데이터 구조

### 본능 (`.gido/muse/instincts.jsonl`)

```json
{"id": "instinct_001", "pattern": "jwt_creation", "trigger": "user_authenticated", "action": "generate_token", "confidence": 0.95, "created_at": "2026-02-09T14:30:00Z"}
{"id": "instinct_002", "pattern": "error_propagation", "trigger": "Result_return", "action": "use_question_operator", "confidence": 0.92, "created_at": "2026-02-09T14:31:00Z"}
```

### 스킬 (`.gido/muse/skills/*.md`)

재사용 가능한 패턴이 포함된 Markdown 파일.

### 규칙 (`.gido/muse/rules/*.toml`)

```toml
[[rule]]
id = "K-AUTH-001"
name = "JWT 만료 확인"
severity = "critical"
check = "token.expires_at > now()"
autofix = "return Err(AuthError::TokenExpired)"
```

### 훅 (`.gido/muse/hooks/*.json`)

```json
{
  "event": "pre_commit",
  "condition": "files_changed('*.rs')",
  "action": ["cargo test", "cargo fmt --check"],
  "enabled": true
}
```

## MUSE 학습 주기

```
┌─────────────────────────────────────────────────────────────┐
│                    MUSE 학습 주기                           │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│   1. 분석          2. 추출       3. 학습            │
│   ┌─────────┐        ┌─────────┐      ┌─────────┐         │
│   │ 패턴    │  ──▶   │재사용   │  ──▶  │ 메모리  │         │
│   │ 감지    │       │포맷     │      │저장    │         │
│   └─────────┘        └─────────┘      └─────────┘         │
│        │                  │                 │               │
│        ▼                  ▼                 ▼               │
│   코드 + 세션    SKILL.md       instincts.jsonl            │
│   관찰           추출됨       학습된 패턴                   │
│                                             │               │
│                                             ▼               │
│                                       4. 제안              │
│                                       ┌─────────┐           │
│                                       │능동적   │           │
│                                       │힌트     │           │
│                                       └─────────┘           │
│                                             │               │
│                                             ▼               │
│                                       더 나은 코드          │
│                                       (피드백 루프)        │
└─────────────────────────────────────────────────────────────┘
```

## 헌법 준수

MUSE 학습은 다음을 강제합니다:

| 규칙 | 확인 |
|------|-------|
| **K-THINK-001** | 영어로 AI 사고 |
| **K-SPEC-002** | EARS + RFC 2119 형식 |
| **K-QUAL-001** | 복잡도 제한 |
| **K-TDD-001** | 테스트 우선 패턴 |

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:muse:suggest` | 학습된 패턴에서 제안 생성 |
| `/gido:muse:status` | MUSE 학습 상태 표시 |
| `/gido:spec` | 새 스펙 생성 |
| `/gido:quality:report` | 품질 메트릭 |
| `/gido:code:review` | 코드 패턴 리뷰 |

## 워크플로우 컨텍스트

```mermaid
graph LR
    A[코드/세션] --> B["/gido:muse:analyze"]
    B --> C[발견된 패턴]
    C --> D[스킬 추출]
    D --> E[패턴 학습]
    E --> F[메모리 업데이트]
    F --> G["/gido:muse:suggest"]
    G --> H[더 나은 코드]
    H --> A
```

## 팁

- **본능부터 시작**: 마이크로 패턴을 먼저 추출, 가장 신뢰할 수 있음
- **높은 신뢰도만**: 90%+ 신뢰도 패턴만 자동 적용
- **도메인별**: 더 나은 관련성을 위해 도메인별 분석
- **정기 학습**: 메모리 업데이트를 위해 매주 학습 명령 실행
- **제안 검토**: 적용 전 항상 제안 검토

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "패턴을 찾을 수 없음" | 도메인이 너무 새로움, 더 넓은 도메인 시도 |
| "신뢰도 낮음" | 패턴이 일관되지 않음, 더 많은 발생 필요 |
| "제안이 너무 많음" | `--confidence` 임계값 증가 |
| "패턴 추출 실패" | 패턴 구문 확인, 수동 추출 검토 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 분석 완료 | 결과 검토 |
| 1 | 도메인을 찾을 수 없음 | 도메인 이름 확인 |
| 2 | 잘못된 패턴 타입 | instinct, skill, rule, 또는 hook 사용 |
| 3 | 메모리 쓰기 실패 | 권한 확인 |

## 사용 사례

### 사용 사례 1: 재사용 가능한 스킬 추출

```bash
# 인증 구현 후
gido analyze muse analyze --domain authentication
# 일관된 패턴 표시

gido analyze muse extract --pattern skill --domain auth --output auth-skill.md
# 재사용 가능한 스킬 파일 생성
```

### 사용 사례 2: 코딩 습관 학습

```bash
# 오류 처리 패턴 학습
gido analyze muse learn --confidence 0.8

# 결과: 23개 오류 처리 본능 추출
# - Result 전파용 ? 연산자 사용 (95%)
# - 검증 실패 시 조기 반환 (88%)
# - 도메인 오류용 사용자 정의 오류 타입 (76%)
```

### 사용 사례 3: 제안 생성

```bash
# 새 기능 구현 전
gido analyze muse suggest --domain authentication

# 결과: 학습된 패턴 기반 5개 제안
# - 15분 만료의 JWT 사용
# - Argon2id로 비밀번호 해싱
# - 일관된 오류 응답 반환
```

## 모범 사례

### 1. 점진적 학습

높은 신뢰도 패턴부터 시작:
```bash
# 검증된 패턴만 학습 (90%+)
gido analyze muse learn --confidence 0.9

# 나중에 개발 중 패턴으로 확장
gido analyze muse learn --confidence 0.7
```

### 2. 도메인 구성

더 나은 컨텍스트를 위해 도메인별 구성:
```bash
# 특정 도메인 분석
gido analyze muse analyze --domain authentication
gido analyze muse analyze --domain database
gido analyze muse analyze --domain testing
```

### 3. 정기 업데이트

MUSE 메모리를 최신으로 유지:
```bash
# 주간 학습
gido analyze muse learn --all

# 주요 기능 후
gido analyze muse analyze --domain <new-feature>
gido analyze muse extract --pattern skill
```

### 4. 검증

항상 학습된 패턴 검증:
```bash
# 적용 전 검토
gido analyze muse suggest --domain auth

# 높은 영향 패턴 수동 검증
gido analyze muse status --verbose
```

## MUSE 시스템 아키텍처

```
.gido/muse/
├── instincts.jsonl       # 원자적 패턴 (한 줄에 하나)
├── skills/               # 재사용 가능한 스킬 (Markdown)
│   ├── authentication.md
│   ├── database.md
│   └── testing.md
├── rules/                # 강제 가능한 규칙 (TOML)
│   ├── quality.toml
│   └── security.toml
├── hooks/                # 이벤트 훅 (JSON)
│   ├── pre-commit.json
│   └── post-edit.json
└── memory.md             # 사람이 읽을 수 있는 메모리 요약
```
