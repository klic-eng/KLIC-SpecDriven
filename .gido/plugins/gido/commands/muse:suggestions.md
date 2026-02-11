---
name: gido:muse:suggestions
description: 보류 중인 MUSE 제안 나열 시 사용 (SKILL.md, rules, hooks)
cli_command: gido muse suggestions [options]
category: muse
arguments: []
options:
  - name: --type
    description: 유형별 필터링 (skill, rule, hook, all)
    required: false
    type: string
  - name: --pending
    description: 보류 중인 (적용되지 않은) 제안만 표시
    required: false
    type: boolean
  - name: --format
    description: 출력 형식 (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido muse suggestions
    description: 모든 보류 중인 제안 나열
  - command: gido muse suggestions --type skill
    description: 스킬 제안만 나열
related:
  - gido:muse:suggest
  - gido:muse:analyze
  - gido:muse:evolve
workflows:
  - name: "MUSE 검토 워크플로우"
    steps:
      - gido:muse:suggest
      - gido:muse:suggestions
      - 검토 및 선택
      - 적용 또는 기각
---

# /gido:muse:suggestions - 제안 나열

## 개요

보류 중인 MUSE 제안을 나열합니다. 검토 대기 중인 생성된 SKILL.md 파일, 규칙, 훅을 표시합니다.

**핵심 원칙**: 보류 중인 개선 사항에 대한 가시성. 적용 전에 제안을 검토하세요.

## 사용 시기

**다음 경우에 사용:**
- 생성된 제안 검토 시
- 보류 중인 항목 확인 시
- 유형별 제안 필터링 시
- 제안 적용 준비 시

**다음 경우에 사용하지 마세요:**
- 제안 생성 시 (`/gido:muse:suggest` 사용)
- 제안 적용 시 (`gido muse suggest --apply` 사용)
- 패턴 분석 시 (`/gido:muse:analyze` 사용)

## CLI 명령어

```bash
gido muse suggestions [options]
```

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|-------------|---------|
| `--type` | string | 필터: skill, rule, hook, all | all |
| `--pending` | flag | 보류 중인 (적용되지 않은)만 표시 | true |
| `--format` | string | 출력: text, json, markdown | text |
| `--details` | flag | 제안 세부 정보 표시 | false |

## 사용 예시

### 모든 제안 나열

```bash
gido muse suggestions
```

**출력:**
```markdown
## 보류 중인 MUSE 제안

### 요약
  전체: 8개 제안
  스킬: 5개
  규칙: 2개
  훅: 1개

### SKILL 제안 (5개)

| ID | 이름 | 신뢰도 | 패턴 | 도메인 | 경과 시간 |
|----|------|------------|----------|--------|-----|
| S001 | error-handling | 95% | 10 | rust | 2시간 |
| S002 | authentication | 92% | 12 | auth | 2시간 |
| S003 | database | 88% | 18 | db | 2시간 |
| S004 | testing | 85% | 8 | test | 2시간 |
| S005 | api-endpoint | 83% | 15 | api | 2시간 |

### 규칙 제안 (2개)

| ID | 이름 | 신뢰도 | 발생 | 심각도 |
|----|------|------------|-------------|----------|
| R001 | K-ERROR-001 | 95% | 67 | high |
| R002 | K-AUTH-001 | 88% | 42 | high |

### 훅 제안 (1개)

| ID | 이벤트 | 신뢰도 | 작업 |
|----|-------|------------|--------|
| H001 | PostToolUse | 82% | format-code |

### 작업:
  세부 정보 보기: gido muse suggestions --details
  모두 적용: gido muse suggest --apply
  ID로 적용: gido muse apply <id>
  기각: gido muse dismiss <id>
```

### 유형별 필터

```bash
gido muse suggestions --type skill
```

**출력:**
```markdown
## 스킬 제안 (5개)

### S001: error-handling
**신뢰도**: 95%
**패턴**: 10개
**발생**: 67회
**도메인**: rust
**경과 시간**: 2시간

**포함된 패턴:**
- `?` 연산자로 Result 전파 (95%, 67회 발생)
- 경계에서 오류 매핑 (88%, 23회 발생)
- 사용자 정의 오류 타입 (82%, 15회 발생)

**미리보기:**
```rust
fn authenticate(id: Uuid) -> Result<Token, Error> {
    let user = get_user(id)?;
    create_token(user)
}
```

### S002: authentication
**신뢰도**: 92%
**패턴**: 12개
**도메인**: auth

**포함된 패턴:**
- JWT 토큰 생성 (95%, 42회 발생)
- 비밀번호 해싱 (88%, 15회 발생)
- 토큰 검증 (82%, 28회 발생)

### S003: database
**신뢰도**: 88%
**패턴**: 18개
**도메인**: db

**포함된 패턴:**
- Diesel ORM 패턴 (91%, 38회 발생)
- 트랜잭션 블록 (85%, 23회 발생)
- 연결 풀링 (78%, 12회 발생)

### S004: testing
**신뢰도**: 85%
**패턴**: 8개
**도메인**: test

### S005: api-endpoint
**신뢰도**: 83%
**패턴**: 15개
**도메인**: api
```

### 세부 정보 표시

```bash
gido muse suggestions --details
```

**출력:**
```markdown
## S001: error-handling (SKILL)

### 메타데이터
- **ID**: S001
- **유형**: SKILL
- **신뢰도**: 95%
- **패턴**: 10개
- **발생**: 67회
- **도메인**: rust
- **생성일**: 2026-02-09 15:30
- **출처**: 코드 분석

### 패턴

1. **Result 전파** (95%, 67회 발생)
   ```rust
   let result = operation()?;
   ```
   Result 타입 오류 전파에 `?` 연산자 사용

2. **오류 매핑** (88%, 23회 발생)
   ```rust
   .map_err(|e| Error::Authentication(e.to_string()))?
   ```
   모듈 경계에서 오류 변환

3. **사용자 정의 오류 타입** (82%, 15회 발생)
   ```rust
   #[derive(Debug, thiserror::Error)]
   enum Error { ... }
   ```
   도메인 특정 오류 타입 정의

### 권장 SKILL.md

```markdown
# Rust 오류 처리

## 패턴: Result 전파

오류 전파에 `?` 연산자를 사용하세요.

## 패턴: 오류 매핑

`.map_err()`로 경계에서 오류를 변환하세요.

## 패턴: 사용자 정의 오류

`thiserror`로 도메인 오류를 정의하세요.
```

### 적용 또는 기각
  적용: gido muse apply S001
  기각: gido muse dismiss S001
  원본 보기: gido muse suggestions S001 --raw
```

### JSON 형식

```bash
gido muse suggestions --format json
```

**출력:**
```json
{
  "total": 8,
  "skills": [
    {
      "id": "S001",
      "name": "error-handling",
      "type": "skill",
      "confidence": 0.95,
      "patterns": 10,
      "occurrences": 67,
      "domain": "rust",
      "created_at": "2026-02-09T15:30:00Z",
      "status": "pending"
    }
  ],
  "rules": [
    {
      "id": "R001",
      "name": "K-ERROR-001",
      "type": "rule",
      "confidence": 0.95,
      "occurrences": 67,
      "severity": "high",
      "created_at": "2026-02-09T15:30:00Z",
      "status": "pending"
    }
  ],
  "hooks": [
    {
      "id": "H001",
      "name": "post-edit:format",
      "type": "hook",
      "event": "PostToolUse",
      "confidence": 0.82,
      "created_at": "2026-02-09T15:30:00Z",
      "status": "pending"
    }
  ]
}
```

### 적용된 항목도 표시

```bash
gido muse suggestions --no-pending
```

**출력:**
```markdown
## 모든 제안 (적용된 항목 포함)

### 보류 중 (8개)
  [위와 동일]

### 적용됨 (3개)

| ID | 이름 | 유형 | 적용일 |
|----|------|------|------------|
| S010 | logging | SKILL | 2026-02-08 10:00 |
| R010 | K-LOG-001 | Rule | 2026-02-08 10:05 |
| H010 | pre-commit:check | Hook | 2026-02-08 10:10 |

### 기각됨 (2개)

| ID | 이름 | 유형 | 기각일 |
|----|------|------|-------------|
| S009 | unused-pattern | SKILL | 2026-02-08 09:00 |
| R009 | K-OLD-001 | Rule | 2026-02-08 09:05 |
```

## 제안 상태

| 상태 | 설명 | 작업 |
|--------|-------------|--------|
| pending | 검토 대기 중 | 적용 또는 기각 |
| applied | 생성되고 활성화됨 | 보기 또는 제거 |
| dismissed | 거부됨 | 복원 가능 |

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:muse:suggest` | 제안 생성 |
| `/gido:muse:analyze` | 패턴 분석 |
| `/gido:muse:evolve` | 명령어/에이전트로 진화 |

## 팁

- **세부 정보 검토**: 전체 제안 내용 보기에 `--details` 사용
- **유형별 필터**: 특정 영역 집중에 `--type` 사용
- **JSON 출력**: 프로그래밍 방식 액세스에 `--format json` 사용
- **경과 시간**: 오래된 제안은 부실할 수 있음

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "제안 없음" | 먼저 `gido muse suggest` 실행 |
| "빈 목록" | 보류 중인 제안 없음, `--no-pending`로 확인 |
| "유효하지 않은 형식" | 유효한 형식 사용: text, json, markdown |

## 종료 코드

| 코드 | 의미 | 작업 |
|------|---------|--------|
| 0 | 제안 나열됨 | 출력 검토 |
| 1 | 제안을 찾을 수 없음 | `gido muse suggest` 실행 |
| 2 | 유효하지 않은 유형 필터 | 유효한 유형 이름 사용 |

## 제안 수명주기

```
패턴 분석
    ↓
생성 (gido muse suggest)
    ↓
보류 중 (gido muse suggestions)
    ↓
    ├─→ 적용 (gido muse apply) → 활성
    ├─→ 기각 (gido muse dismiss) → 기각됨
    └─→ 무시 → 부실
```

## 대량 작업

```bash
# 높은 신뢰도 스킬 모두 적용
gido muse suggestions --type skill --format json | \
  jq '.skills[] | select(.confidence >= 0.90)' | \
  xargs -I {} gido muse apply {}

# 낮은 신뢰도 모두 기각
gido muse suggestions --format json | \
  jq '.[] | select(.confidence < 0.70)' | \
  xargs -I {} gido muse dismiss {}
```

## Claude Code와의 통합

```bash
# Claude Code 검토를 위해 제안 내보내기
gido muse suggestions --format json > suggestions.json

# Claude Code에서:
# "suggestions.json의 제안을 검토하고 어떤 것을 적용할지 추천하세요"
```
