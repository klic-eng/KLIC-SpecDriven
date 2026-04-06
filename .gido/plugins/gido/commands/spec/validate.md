---
name: gido:spec:validate
description: 스펙 검증 (EARS + RFC 2119)
cli_command: gido spec validate [name]
category: spec
arguments:
  - name: name
    description: 기능명 (없으면 전체 검증)
    required: false
    type: string
  - name: --strict
    description: 엄격 모드 (경고도 오류 처리)
    required: false
    type: boolean
examples:
  - command: gido spec validate
    description: Validate all specs
  - command: gido spec validate user-auth
    description: Validate specific spec
  - command: gido spec validate --strict
    description: Strict validation (warnings as errors)
related:
  - gido:spec:new
  - gido:check:spec
  - gido:check:compliance
workflows:
  - name: "Spec Validation Workflow"
    steps:
      - gido:spec:validate
      - gido:check:spec
      - gido:check:compliance
---

# /gido:spec:validate - 스펙 검증

## 개요

EARS + RFC 2119 형식 준수 여부를 검증합니다.

## 사용 시점

**사용:**
- 스펙 작성 후 품질 확인
- 코드 생성 전 스펙 검증
- CI/CD 파이프라인 통합

**사용하지 않음:**
- 스펙 생성 (use `/gido:spec:new`)
- 코드 품질 검사 (use `/gido:check:quality`)

## CLI 명령어

```bash
gido spec validate [name] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|------|------|------|------|
| `name` | string | No | 기능명 (없으면 전체) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|------|--------|
| `--strict` | flag | 경고도 오류 처리 | false |

## 검증 항목

### EARS 패턴

| 패턴 | 형식 | 예시 |
|------|------|------|
| Ubiquitous | SHALL | 시스템은 **SHALL** 로깅한다 |
| Event-Driven | WHEN...SHALL | WHEN 오류 발생, 시스템은 **SHALL** 알림한다 |
| State-Driven | WHILE...SHALL | WHILE 활성 상태, 시스템은 **SHALL** 모니터링한다 |
| Optional | WHERE...SHALL | WHERE 설정 활성화, 시스템은 **SHALL** 처리한다 |

### RFC 2119 키워드

| 키워드 | 의미 |
|--------|------|
| **MUST** | 절대 요구사항 |
| **MUST NOT** | 절대 금지 |
| **SHALL** | 요구사항 |
| **SHALL NOT** | 금지 |
| **SHOULD** | 권장 |
| **SHOULD NOT** | 비권장 |
| **MAY** | 선택사항 |

## 사용 예시

### 전체 검증

```bash
gido spec validate
```

### 특정 스펙 검증

```bash
gido spec validate user-auth
```

### 엄격 모드

```bash
gido spec validate --strict
```

## 출력 예시

```markdown
## 스펙 검증 결과

### user-auth ✅
- EARS 패턴: 8/8 준수
- RFC 2119: 12/12 올바름
- 헌법 준수: G-COR-CONST 포함

### payment-api ⚠️
- EARS 패턴: 6/8 준수
  - G-SFR-PAY-003: WHEN 패턴 누락
  - G-SFR-PAY-007: SHALL 키워드 누락
- RFC 2119: 10/10 올바름

### data-sync ❌
- EARS 패턴: 3/8 준수
  - G-SFR-SYNC-001: 패턴 미식별
  - ...
```

## 헌법 준수

| 규칙 | 심각도 | 설명 |
|------|--------|------|
| **K-SPEC-002** | HIGH | EARS + RFC 2119 표기법 사용 |

## 관련 명령어

| 명령어 | 목적 |
|--------|------|
| `/gido:spec:new` | 스펙 생성 |
| `/gido:check:spec` | 스펙 품질 검사 |
| `/gido:check:compliance` | AI 기본법 준수 검사 |
