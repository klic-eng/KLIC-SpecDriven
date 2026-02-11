---
name: 기도:검증
description: 스펙 형식(EARS + RFC 2119 준수)을 검증할 때 사용
cli_command: gido validate [feature] [options]
category: check
arguments:
  - name: feature
    description: 검증할 스펙 이름 (생략 시 모두 검증)
    required: false
    type: string
  - name: --all
    description: 모든 스펙 검증
    required: false
    type: boolean
  - name: --strict
    description: 엄격 모드 (경고를 오류로 처리)
    required: false
    type: boolean
  - name: --fix
    description: 일반적인 문제 자동 수정
    required: false
    type: boolean
  - name: --format
    description: 출력 형식 (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido validate user-auth
    description: user-auth 스펙 검증
  - command: gido validate --all --strict
    description: 엄격 모드로 모든 스펙 검증
  - command: gido validate user-auth --fix
    description: 검증 및 문제 자동 수정
related:
  - gido:check:spec
  - gido:spec
  - gido:quality:report
workflows:
  - name: "검증 워크플로우"
    steps:
      - 스펙 작성
      - gido:validate
      - 문제 수정
      - gido:check:spec
---

# /gido:validate - 스펙 검증

## 개요

EARS + RFC 2119 형식 준수를 위해 스펙 문서를 검증합니다. 요구사항이 잘 구성되고, 테스트 가능하며, 모호하지 않은지 확인합니다.

**핵심 원칙**: 품질은 스펙에서 시작됩니다. 잘못된 스펙은 잘못된 코드를 만듭니다.

## 사용 시점

**다음 경우에 사용:**
- 스펙 작성 또는 편집 후
- 구현 전
- 스펙 검토 중
- 사전 커밋 검증
- 품질 게이트 확인

**다음 경우에는 사용하지 않음:**
- 빠른 형식 확인 (대신 `gido check spec` 사용)
- 전체 품질 평가 (대신 `gido quality:report` 사용)

## CLI 명령어

```bash
gido validate [feature] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `feature` | string | 아니오 | 검증할 스펙 이름 (생략 시 모두 검증) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--all` | flag | 모든 스펙 검증 | false |
| `--strict` | flag | 경고를 오류로 처리 | false |
| `--fix` | flag | 일반적인 문제 자동 수정 | false |
| `--format` | string | 출력: text, json, markdown | text |
| `--verbose` | flag | 상세 검증 출력 | false |

## 검증 카테고리

### 1. EARS 형식 검증

적절한 EARS (Easy Approach to Requirements Syntax) 형식 확인:

| 확인 | 설명 | 예시 |
|-------|-------------|---------|
| WHEN 절 | 조건/이벤트 지정 | `WHEN user submits credentials` |
| THE SYSTEM SHALL | 적절한 주어 구문 | `THE SYSTEM SHALL authenticate` |
| RFC 2119 키워드 | MUST/SHOULD/MAY 존재 | `(MUST)` |
| 동사 형태 | 기본 동사 사용 | `authenticate` not `authenticating` |

**유효한 예:**
```markdown
✅ WHEN user submits valid credentials THE SYSTEM SHALL authenticate (MUST)
```

**유효하지 않은 예:**
```markdown
❌ User authentication should be implemented
❌ WHEN login, auth happens
❌ THE SYSTEM SHOULD authenticate properly
```

### 2. RFC 2119 검증

적절한 RFC 2119 키워드 사용 확인:

| 키워드 | 의미 | 사용 |
|---------|---------|-------|
| MUST/SHALL | 절대 요구사항 | 예외 허용 안 함 |
| SHOULD | 강력히 권장 | 건너뛸 유효한 이유 |
| MAY | 선택적 | 선택적 기능 |

**규칙:**
- 키워드는 대문자여야 함
- 요구사항당 키워드 하나
- 키워드는 끝에 괄호로 표시
- 혼합 키워드 금지 (MUST/SHOULD)

### 3. 완전성 검증

요구사항이 완전하고 테스트 가능한지 확인:

| 확인 | 설명 |
|-------|-------------|
| 고유 ID | 모든 요구사항이 고유 ID 보유 |
| 테스트 가능성 | 요구사항을 테스트할 수 있음 |
| 모호함 없음 | 모호한 용어 없음 ("빠르게", "적절하게") |
| 검증 | 인수 기준 지정 |

**모호성 감지:**
```
❌ "빠르게 응답해야 한다" → "Must respond quickly"
✅ "100ms 이내에 응답해야 한다" → "Must respond within 100ms"

❌ "적절한 에러 처리" → "Proper error handling"
✅ "400 Bad Request와 에러 메시지 반환" → "Return 400 Bad Request with error message"
```

### 4. 일관성 검증

내부 일관성 확인:

| 확인 | 설명 |
|-------|-------------|
| 충돌 없음 | 요구사항이 모순되지 않음 |
| 용어 | 일관된 용어 사용 |
| ID 형식 | 일관된 ID 체계 (G-XXX-YYY-ZZZ) |
| 티어 일관성 | 티어가 우선순위와 일치 |

## 사용 예시

### 단일 스펙 검증

```bash
gido validate user-auth
```

**출력:**
```markdown
## Spec Validation: user-auth

### Format Validation
✅ EARS Format: 8/8 requirements compliant
✅ RFC 2119: 8/8 keywords correct

### Quality Validation
✅ Completeness: PASS
⚠️ Ambiguity: 1 issue found
  - AUTH-003: "빠르게" → Replace with specific time

### Consistency Validation
✅ No conflicts detected
✅ Terminology consistent
✅ ID format correct

### Detailed Results
| ID | EARS | RFC | Testable | Status |
|----|------|-----|----------|--------|
| G-SFR-AUTH-001 | ✅ | ✅ | ✅ | PASS |
| G-SFR-AUTH-002 | ✅ | ✅ | ✅ | PASS |
| G-SFR-AUTH-003 | ✅ | ✅ | ⚠️ | REVIEW |

### Overall Score: 95/100
```

### 모든 스펙 검증

```bash
gido validate --all
```

`.gido/specs/`의 모든 스펙을 검증합니다.

### 엄격 모드

```bash
gido validate user-auth --strict
```

경고를 오류로 처리합니다. 문제가 있으면 0이 아닌 종료.

### 자동 수정 모드

```bash
gido validate user-auth --fix
```

일반적인 문제를 자동으로 수정:
- 소문자 키워드 → 대문자
- 누락된 괄호 → 추가
- 일반적인 모호성 → 검토용 표시

### JSON 출력

```bash
gido validate user-auth --format json
```

**출력:**
```json
{
  "spec": "user-auth",
  "valid": false,
  "score": 95,
  "issues": [
    {
      "id": "AUTH-003",
      "severity": "warning",
      "category": "ambiguity",
      "message": "Ambiguous term: '빠르게'",
      "suggestion": "Use specific time: '100ms 이내에'"
    }
  ],
  "summary": {
    "ears_compliance": "100%",
    "rfc_compliance": "100%",
    "completeness": "PASS",
    "consistency": "PASS"
  }
}
```

## 검증 규칙

### EARS 패턴

| 패턴 | 구조 | 예시 |
|---------|-----------|---------|
| Ubiquity | THE SYSTEM SHALL [behavior] (MUST) | 시스템 전체 요구사항 |
| Event-driven | WHEN [event] THE SYSTEM SHALL [behavior] (MUST) | 이벤트에 대한 응답 |
| State-driven | WHILE [state] THE SYSTEM SHALL [behavior] (MUST) | 지속적인 동작 |
| Optional | WHERE [condition] THE SYSTEM MAY [behavior] (MAY) | 조건부 기능 |

### 일반적인 문제

| 문제 | 패턴 | 수정 |
|-------|---------|-----|
| WHEN 누락 | `User login` | `WHEN user logs in THE SYSTEM SHALL...` |
| 잘못된 키워드 | `should` | `SHOULD` (대문자) |
| 모호함 | "fast" | 특정 메트릭 |
| 여러 키워드 | "MUST AND SHOULD" | 하나 선택 |
| 괄호 누락 | `THE SYSTEM SHALL do MUST` | `THE SYSTEM SHALL do (MUST)` |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 모든 스펙 유효 | 구현 진행 |
| 1 | 검증 실패 | 문제 수정 |
| 2 | 스펙을 찾을 수 없음 | 스펙 이름 확인 |
| 3 | 구문 분석 오류 | 스펙 구문 수정 |
| 4 | 엄격 모드 실패 | 모든 경고 수정 |

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:check:spec` | 포괄적인 스펙 확인 |
| `/gido:spec` | 스펙 편집 |
| `/gido:quality:report` | 전체 품질 보고서 |

## 팁

- **조기 실행**: 각 스펙 작성 후 검증
- **엄격 모드 사용**: 품질 게이트용 `--strict`
- **먼저 자동 수정**: 빠른 수정을 위해 `--fix`
- **출력 검토**: 문제를 위해 상세 결과 확인
- **모호성 수정**: 모호한 용어를 메트릭으로 대체

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "Parse error" | YAML frontmatter 및 markdown 구문 확인 |
| "Invalid ID format" | G-XXX-YYY-ZZZ 형식 사용 |
| "Ambiguous term" | 특정 메트릭으로 대체 |
| "Conflicting requirements" | 모순을 위해 요구사항 검토 |

## 검증 워크플로우

```
Write Spec → gido validate → Issues? → Fix → gido validate → Valid
                                     ↓
                               gido check spec
```

## 모범 사례

### 1. 유효한 요구사항 작성

```markdown
✅ **[G-SFR-AUTH-001]** MVP
WHEN user submits valid email and password
THE SYSTEM SHALL authenticate and return JWT token (MUST)

❌ **[G-SFR-AUTH-001]** MVP
User login with JWT
```

### 2. 특정 메트릭 사용

```markdown
✅ THE SYSTEM SHALL respond within 100ms (MUST)
❌ THE SYSTEM SHALL respond quickly (MUST)
```

### 3. 요구사항당 키워드 하나

```markdown
✅ THE SYSTEM SHALL authenticate users (MUST)
❌ THE SYSTEM SHALL authenticate users (MUST/SHOULD)
```

### 4. 테스트 가능한 요구사항

```markdown
✅ WHEN input is invalid THE SYSTEM SHALL return 400 error (MUST)
❌ THE SYSTEM SHALL handle errors gracefully (SHOULD)
```

## 자동 수정 가능한 문제

`--fix` 옵션은 다음을 자동으로 수정할 수 있습니다:

| 문제 | 자동 수정 |
|-------|----------|
| 소문자 키워드 | ✅ 대문자로 변환 |
| 누락된 괄호 | ✅ 키워드 주변에 추가 |
| 추가 공백 | ✅ 자름 |
| 일반적인 오타 | ✅ 수정 |

**자동 수정 안 됨** (수동 검토 필요):
- 모호한 용어
- 충돌하는 요구사항
- 테스트 가능성 문제
- 누락된 인수 기준
