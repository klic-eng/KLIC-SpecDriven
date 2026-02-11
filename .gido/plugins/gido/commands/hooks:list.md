---
name: gido:hooks:list
description: 등록된 이벤트 훅 목록을 조회할 때 사용
cli_command: gido hooks list [options]
category: hooks
arguments: []
options:
  - name: --event
    description: 이벤트 타입으로 필터링 (PreToolUse, PostToolUse, Stop)
    required: false
    type: string
  - name: --enabled
    description: 활성화된 훅만 표시
    required: false
    type: boolean
  - name: --format
    description: 출력 형식 (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido hooks list
    description: 모든 등록된 훅 목록
  - command: gido hooks list --event PostToolUse
    description: 도구 실행 후 훅 목록
related:
  - gido:hooks:register
  - gido:hooks:run
  - gido:hooks:remove
workflows:
  - name: "훅 관리 워크플로우"
    steps:
      - gido hooks list
      - 관리할 훅 선택
      - gido hooks run (테스트) 또는 gido hooks remove
---

# /gido:hooks:list - 훅 목록

## 개요

등록된 Claude Code 호환 이벤트 훅을 표시합니다. 훅 구성, 상태, 트리거 조건을 보여줍니다.

**핵심 원칙**: 자동화 가시성. 활성화된 훅과 트리거 시점을 알 수 있어야 합니다.

## 사용 시점

**다음 경우에 사용:**
- 활성화된 훅 확인
- 훅 구성 검토
- 훅 동작 문제 해결
- 훅 관리 계획

**다음 경우에는 사용하지 마세요:**
- 새 훅 등록 (대신 `/gido:hooks:register` 사용)
- 훅 테스트 (대신 `/gido:hooks:run` 사용)
- 훅 삭제 (대신 `/gido:hooks:remove` 사용)

## CLI 명령어

```bash
gido hooks list [options]
```

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--event` | string | 필터: PreToolUse, PostToolUse, Stop | 모든 이벤트 |
| `--enabled` | flag | 활성화된 훅만 표시 | 모든 훅 |
| `--format` | string | 출력: text, json, markdown | text |
| `--verbose` | flag | 훅 상세 정보 표시 | false |

## 훅 이벤트

| 이벤트 | 설명 | 트리거 시점 |
|-------|-------------|----------------|
| PreToolUse | 도구 실행 전 | 모든 도구 사용 전 |
| PostToolUse | 도구 실행 후 | 도구 완료 후 |
| Stop | 세션 종료 | 세션 종료 시 |

## 사용 예시

### 모든 훅 목록

```bash
gido hooks list
```

**출력:**
```markdown
## 등록된 훅 (4개)

### PreToolUse 훅 (1개)

| ID | 이름 | 이벤트 | 트리거 | 활성화 |
|----|------|-------|---------|---------|
| pre-commit-01 | 스펙 검증 | PreToolUse | tool:Write, ext:.md | ✅ |

### PostToolUse 훅 (2개)

| ID | 이름 | 이벤트 | 트리거 | 활성화 |
|----|------|-------|---------|---------|
| post-edit-01 | 코드 포맷팅 | PostToolUse | tool:Write, ext:.rs | ✅ |
| post-edit-02 | TypeScript 검사 | PostToolUse | tool:Edit, ext:.ts | ✅ |

### Stop 훅 (1개)

| ID | 이름 | 이벤트 | 트리거 | 활성화 |
|----|------|-------|---------|---------|
| stop-01 | 세션 요약 | Stop | always | ✅ |

### 요약
  전체: 4개 훅
  활성화: 4개
  비활성화: 0개
```

### 이벤트별 필터링

```bash
gido hooks list --event PostToolUse
```

**출력:**
```markdown
## PostToolUse 훅 (2개)

### post-edit-01: 코드 포맷팅
- **ID**: post-edit-01
- **이벤트**: PostToolUse
- **활성화**: 예
- **트리거**: .rs 파일에서 Write 도구
- **동작**: Run rustfmt $FILE
- **생성일**: 2026-02-09 10:00

### post-edit-02: TypeScript 검사
- **ID**: post-edit-02
- **이벤트**: PostToolUse
- **활성화**: 예
- **트리거**: .ts 파일에서 Edit 도구
- **동작**: Run tsc --noEmit
- **생성일**: 2026-02-09 10:05
```

### 활성화된 훅만 표시

```bash
gido hooks list --enabled
```

**출력:**
```markdown
## 활성화된 훅 (4개)

1. **pre-commit-01** - 스펙 검증 (PreToolUse)
   트리거: .md 파일 Write
   동작: gido spec validate

2. **post-edit-01** - 코드 포맷팅 (PostToolUse)
   트리거: .rs 파일 Write
   동작: rustfmt $FILE

3. **post-edit-02** - TypeScript 검사 (PostToolUse)
   트리거: .ts 파일 Edit
   동작: tsc --noEmit

4. **stop-01** - 세션 요약 (Stop)
   트리거: 세션 종료
   동작: 요약 보고서 생성
```

### 상세 정보 표시

```bash
gido hooks list --verbose
```

**출력:**
```markdown
## 훅 상세 정보

### post-edit-01: 코드 포맷팅

**메타데이터**
- ID: post-edit-01
- 이름: 코드 포맷팅
- 이벤트: PostToolUse
- 활성화: 예
- 우선순위: 10
- 생성일: 2026-02-09 10:00:00Z

**트리거 조건**
- 도구: Write
- 파일 확장자: .rs
- 경로 패턴: src/

**동작**
- 타입: command
- 명령어: rustfmt
- 인자: $FILE
- 시간제한: 30초

**통계**
- 트리거 횟수: 42회
- 마지막 트리거: 2026-02-09 16:45
- 성공률: 100%
- 평균 소요시간: 0.3초

**구성**
```json
{
  "id": "post-edit-01",
  "event": "PostToolUse",
  "trigger": {
    "tool": "Write",
    "extension": ".rs",
    "path_pattern": "src/"
  },
  "action": {
    "type": "command",
    "command": "rustfmt",
    "args": ["$FILE"]
  }
}
```
```

### JSON 형식

```bash
gido hooks list --format json
```

**출력:**
```json
{
  "total": 4,
  "enabled": 4,
  "hooks": [
    {
      "id": "post-edit-01",
      "name": "코드 포맷팅",
      "event": "PostToolUse",
      "enabled": true,
      "trigger": {
        "tool": "Write",
        "extension": ".rs"
      },
      "action": {
        "command": "rustfmt",
        "args": ["$FILE"]
      },
      "stats": {
        "triggered": 42,
        "success_rate": 100
      }
    }
  ]
}
```

## 훅 구성

### 트리거 타입

| 트리거 타입 | 설명 | 예시 |
|--------------|-------------|---------|
| tool | 특정 도구 | Write, Edit, Read |
| extension | 파일 확장자 | .rs, .ts, .md |
| path_pattern | 경로 패턴 | src/, tests/ |
| always | 항상 트리거 | Stop 훅용 |

### 동작 타입

| 동작 타입 | 설명 | 예시 |
|-------------|-------------|---------|
| command | 명령어 실행 | rustfmt $FILE |
| script | 스크립트 파일 실행 | ./scripts/check.sh |
| validate | 조건 검사 | 스펙 검증 |
| notify | 알림 전송 | Slack 메시지 |

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:hooks:register` | 새 훅 등록 |
| `/gido:hooks:run` | 훅 실행 테스트 |
| `/gido:hooks:remove` | 훅 삭제 |

## 팁

- **이벤트 필터링**: 특정 훅에 집중하려면 `--event` 사용
- **상세 모드**: 상세 구성을 보려면 `--verbose` 사용
- **JSON 출력**: 프로그래밍 방식 접근을 위해 `--format json` 사용
- **통계 확인**: 트리거 횟수와 성공률 검토

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "훅을 찾을 수 없음" | `gido hooks register`로 훅 등록 |
| "훅이 트리거되지 않음" | `--verbose`로 트리거 조건 확인 |
| "높은 실패율" | `gido hooks run`으로 훅 테스트 |

## 종료 코드

| 코드 | 의미 | 작업 |
|------|---------|--------|
| 0 | 훅 목록 표시됨 | 출력 검토 |
| 1 | 훅을 찾을 수 없음 | 먼저 훅 등록 |
| 2 | 잘못된 이벤트 타입 | 유효한 이벤트 이름 사용 |

## 훅 파일 위치

```
.gido/muse/hooks/
├── pre-commit-01.json
├── post-edit-01.json
├── post-edit-02.json
└── stop-01.json
```

## 훅 상태

| 상태 | 설명 | 작업 |
|--------|-------------|--------|
| enabled | 활성화 및 트리거 중 | 성능 모니터링 |
| disabled | 등록됐지만 비활성 | 필요시 활성화 |
| error | 구성 오류 | 수정 후 재등록 |
| failed | 마지막 실행 실패 | 로그 확인 |

## 일반적인 훅 패턴

### 커밋 전 검증
```json
{
  "event": "PreToolUse",
  "trigger": {"tool": "Write", "extension": ".md"},
  "action": {"command": "gido", "args": ["spec", "validate"]}
}
```

### 편집 후 포맷팅
```json
{
  "event": "PostToolUse",
  "trigger": {"tool": "Write", "extension": ".rs"},
  "action": {"command": "rustfmt", "args": ["$FILE"]}
}
```

### 세션 요약
```json
{
  "event": "Stop",
  "trigger": {"always": true},
  "action": {"command": "gido", "args": ["session", "summary"]}
}
```
