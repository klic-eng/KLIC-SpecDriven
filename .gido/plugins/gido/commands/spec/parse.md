---
name: gido:spec:parse
description: 스펙 파싱 (마크다운 → JSON)
cli_command: gido spec parse [name]
category: spec
arguments:
  - name: name
    description: 특정 스펙만 파싱 (없으면 전체)
    required: false
    type: string
  - name: --output
    description: 출력 디렉토리 (기본: .gido/data)
    required: false
    type: string
examples:
  - command: gido spec parse
    description: Parse all specs
  - command: gido spec parse user-auth
    description: Parse specific spec
  - command: gido spec parse --output ./parsed
    description: Parse to custom directory
related:
  - gido:spec:validate
  - gido:analyze:mapping
workflows:
  - name: "Spec Parse Workflow"
    steps:
      - gido:spec:parse
      - gido:analyze:mapping
---

# /gido:spec:parse - 스펙 파싱

## 개요

마크다운 스펙을 JSON으로 파싱합니다.

## CLI 명령어

```bash
gido spec parse [name] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|------|------|------|------|
| `name` | string | No | 스펙명 (없으면 전체) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|------|--------|
| `--output` | string | 출력 디렉토리 | .gido/data |

## 사용 예시

### 전체 파싱

```bash
gido spec parse
```

`.gido/specs/*.md` → `.gido/data/parsed/*.json`

### 특정 스펙 파싱

```bash
gido spec parse user-auth
```

### 출력 경로 지정

```bash
gido spec parse --output ./parsed-specs
```

## 출력 형식

```json
{
  "spec_id": "user-auth",
  "requirements": [
    {
      "id": "G-SFR-AUTH-001",
      "pattern": "event-driven",
      "keyword": "MUST",
      "when": "사용자가 유효한 자격증명을 제출하면",
      "shall": "JWT 토큰을 발급한다"
    }
  ]
}
```

## 관련 명령어

| 명령어 | 목적 |
|--------|------|
| `/gido:spec:validate` | 스펙 검증 |
| `/gido:analyze:mapping` | 스펙-코드 매핑 |
