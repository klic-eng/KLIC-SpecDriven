---
name: gido:hooks:register
description: 새 이벤트 훅을 등록할 때 사용 (JSON 파일 또는 대화형)
cli_command: gido hooks register [options]
category: hooks
arguments:
  - name: --file
    description: 훅 구성이 포함된 JSON 파일 경로
    required: false
    type: string
  - name: --id
    description: 훅 식별자
    required: false
    type: string
  - name: --name
    description: 훅 이름
    required: false
    type: string
  - name: --event
    description: 이벤트 타입 (PreToolUse, PostToolUse, Stop)
    required: false
    type: string
  - name: --script
    description: 실행할 스크립트 경로
    required: false
    type: string
examples:
  - command: gido hooks register --file my-hook.json
    description: JSON 파일에서 훅 등록
  - command: gido hooks register --id fmt-01 --name "Rust 포맷팅" --event PostToolUse
    description: 대화형 훅 등록
related:
  - gido:hooks:list
  - gido:hooks:run
  - gido:hooks:remove
workflows:
  - name: "훅 등록 워크플로우"
    steps:
      - 훅 구성 생성
      - gido hooks register
      - gido hooks run (테스트)
      - 훅이 올바르게 트리거되는지 검증
---

# /gido:hooks:register - 훅 등록

## 개요

Claude Code 호환 이벤트 훅을 등록합니다. 훅은 도구 사용 이벤트를 기반으로 동작을 자동화합니다.

**핵심 원칙**: 이벤트 기반 자동화. 개발 중 자동으로 동작을 트리거합니다.

## 사용 시점

**다음 경우에 사용:**
- 코드 포맷팅 자동화 설정
- 검사 추가
- 세션 워크플로우 구성
- 커스텀 트리거 생성

**다음 경우에는 사용하지 마세요:**
- 기존 훅 목록 (대신 `/gido:hooks:list` 사용)
- 훅 테스트 (대신 `/gido:hooks:run` 사용)
- 훅 삭제 (대신 `/gido:hooks:remove` 사용)

## CLI 명령어

```bash
gido hooks register [options]
```

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--file` | path | 훅 구성이 포함된 JSON 파일 | 대화형 모드 |
| `--id` | string | 훅 식별자 | 자동 생성 |
| `--name` | string | 훅 이름 | 필수 |
| `--event` | string | 이벤트: PreToolUse, PostToolUse, Stop | 필수 |
| `--script` | path | 실행할 스크립트 파일 | - |
| `--command` | string | 실행할 명령어 | - |
| `--trigger-tool` | string | 트리거할 도구 | 모든 도구 |
| `--trigger-ext` | string | 파일 확장자 필터 | 모든 파일 |
| `--enabled` | flag | 활성화된 상태로 등록 | true |

## 훅 이벤트

| 이벤트 | 설명 | 사용 사례 |
|-------|-------------|----------|
| PreToolUse | 도구 실행 전 | 검사, 확인 |
| PostToolUse | 도구 실행 후 | 포맷팅, 알림 |
| Stop | 세션 종료 | 요약, 정리 |

## 사용 예시

### JSON 파일에서 등록

```bash
gido hooks register --file format-hook.json
```

**format-hook.json:**
```json
{
  "id": "fmt-rust-01",
  "name": "Rust 코드 포맷팅",
  "event": "PostToolUse",
  "trigger": {
    "tool": "Write",
    "extension": ".rs"
  },
  "action": {
    "type": "command",
    "command": "rustfmt",
    "args": ["$FILE"]
  },
  "enabled": true
}
```

**출력:**
```markdown
✅ 파일에서 훅 등록 중...

### 구성 읽기
  파일: format-hook.json
  ID: fmt-rust-01
  이름: Rust 코드 포맷팅
  이벤트: PostToolUse

### 구성 검증
  ✅ 이벤트 타입 유효
  ✅ 트리거 조건 유효
  ✅ 동작 명령어 유효

### 훅 등록
  ✅ 생성됨: .gido/muse/hooks/fmt-rust-01.json
  ✅ 훅 시스템에 등록됨
  ✅ 활성화됨

### 훅 요약
  ID: fmt-rust-01
  트리거: .rs 파일에서 Write 도구
  동작: rustfmt $FILE
  상태: 활성

### 훅 테스트:
  gido hooks run fmt-rust-01

### 모든 훅 목록:
  gido hooks list
```

### 대화형 등록

```bash
gido hooks register --id "validate-spec" --name "스펙 검증" --event PreToolUse
```

**출력:**
```markdown
✅ 대화형 훅 등록...

### 훅 구성
  ID: validate-spec
  이름: 스펙 검증
  이벤트: PreToolUse

### 트리거 조건 구성:
  트리거할 도구? (Write/Edit/Read/All): Write
  파일 확장자 필터? (.md/.rs/.ts/All): .md
  경로 패턴? (src/tests/All): All

### 동작 구성:
  동작 타입? (command/script/validate): command
  실행할 명령어: gido
  인자: spec validate $FILE

### 요약:
  트리거: .md 파일에서 Write 도구
  동작: gido spec validate $FILE

### 등록하시겠습니까? [Y/n]: Y

✅ 훅 등록됨: validate-spec
  위치: .gido/muse/hooks/validate-spec.json

### 테스트 방법:
  gido hooks run validate-spec
```

### 스크립트 훅 등록

```bash
gido hooks register \
  --id "session-summary" \
  --name "세션 요약" \
  --event Stop \
  --script ./scripts/session-summary.sh
```

**출력:**
```markdown
✅ 스크립트 훅 등록 중...

### 훅 구성
  ID: session-summary
  이름: 세션 요약
  이벤트: Stop
  스크립트: ./scripts/session-summary.sh

### 스크립트 검증
  ✅ 스크립트 존재
  ✅ 실행 가능: 예

### 훅 등록
  ✅ 생성됨: .gido/muse/hooks/session-summary.json
  ✅ 스크립트 등록됨
  ✅ 활성화됨

### 훅 트리거 시점: 세션 종료
### 실행할 스크립트: ./scripts/session-summary.sh
```

### 명령어 훅 등록

```bash
gido hooks register \
  --id "ts-check" \
  --name "TypeScript 검사" \
  --event PostToolUse \
  --trigger-tool Edit \
  --trigger-ext .ts \
  --command "tsc --noEmit"
```

**출력:**
```markdown
✅ 명령어 훅 등록 중...

### 훅 구성
  ID: ts-check
  이름: TypeScript 검사
  이벤트: PostToolUse
  트리거: .ts 파일에서 Edit 도구
  명령어: tsc --noEmit

### 훅 등록
  ✅ 생성됨: .gido/muse/hooks/ts-check.json
  ✅ 등록됨
  ✅ 활성화됨

### .ts 파일 편집 후 TypeScript 검사 실행
```

### 비활성화된 훅 등록

```bash
gido hooks register \
  --id "future-hook" \
  --name "미래 기능" \
  --event PostToolUse \
  --command "echo 'not ready'" \
  --no-enabled
```

**출력:**
```markdown
✅ 비활성화된 훅 등록 중...

### 훅 구성
  ID: future-hook
  이름: 미래 기능
  상태: 비활성화 (등록됐지만 비활성)

### 훅 등록
  ✅ 생성됨: .gido/muse/hooks/future-hook.json
  ⚠️  상태: 비활성화

### 활성화 방법:
  gido hooks enable future-hook
```

## 훅 구성 형식

### 완전한 훅 JSON

```json
{
  "id": "hook-id",
  "name": "훅 이름",
  "description": "이 훅이 하는 일",
  "event": "PostToolUse",
  "enabled": true,
  "priority": 10,
  "trigger": {
    "tool": "Write",
    "extension": ".rs",
    "path_pattern": "src/",
    "condition": "file_exists"
  },
  "action": {
    "type": "command",
    "command": "rustfmt",
    "args": ["$FILE", "--emit", "files"],
    "timeout": 30,
    "env": {
      "RUST_BACKTRACE": "1"
    }
  },
  "failure": {
    "on_error": "continue",
    "log": true,
    "notify": false
  }
}
```

### 트리거 필드

| 필드 | 타입 | 설명 | 예시 |
|-------|------|-------------|----------|
| tool | string | 도구 이름 | Write, Edit, Read, Bash |
| extension | string | 파일 확장자 | .rs, .ts, .md |
| path_pattern | string | 경로 정규식 | src/, tests/, .* |
| condition | string | 커스텀 조건 | file_exists, spec_complete |

### 동작 타입

#### 명령어 동작
```json
{
  "type": "command",
  "command": "rustfmt",
  "args": ["$FILE"]
}
```

#### 스크립트 동작
```json
{
  "type": "script",
  "script": "./scripts/check.sh",
  "args": ["$FILE"]
}
```

#### 검증 동작
```json
{
  "type": "validate",
  "check": "spec_compliance",
  "on_fail": "warn"
}
```

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:hooks:list` | 등록된 훅 목록 |
| `/gido:hooks:run` | 훅 실행 테스트 |
| `/gido:hooks:remove` | 훅 삭제 |

## 팁

- **JSON 파일 사용**: 복잡한 훅의 경우 더 나은 구성을 위해 `--file` 사용
- **등록 후 테스트**: 항상 `gido hooks run`으로 테스트
- **설명적인 이름**: 쉬운 식별을 위해 명확한 이름 사용
- **특정 트리거**: 더 나은 제어를 위해 좁은 트리거
- **실패 처리**: `failure` 동작 구성

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "잘못된 이벤트" | PreToolUse, PostToolUse, Stop 사용 |
| "스크립트를 찾을 수 없음" | 스크립트 경로와 권한 확인 |
| "훅이 이미 존재" | 다른 ID 사용 또는 기존 훅 먼저 삭제 |
| "명령어를 찾을 수 없음" | PATH에 명령어가 있는지 확인 |

## 종료 코드

| 코드 | 의미 | 작업 |
|------|---------|--------|
| 0 | 훅 등록됨 | `gido hooks run`으로 테스트 |
| 1 | 구성 오류 | JSON 또는 매개변수 수정 |
| 2 | 훅 존재 | 다른 ID 사용 |
| 3 | 파일을 찾을 수 없음 | 스크립트 경로 확인 |
| 4 | 쓰기 실패 | 권한 확인 |

## 일반적인 훅 템플릿

### 커밋 전 스펙 검증
```json
{
  "id": "pre-spec-validate",
  "name": "커밋 전 스펙 검증",
  "event": "PreToolUse",
  "trigger": {
    "tool": "Write",
    "extension": ".md"
  },
  "action": {
    "type": "command",
    "command": "gido",
    "args": ["spec", "validate", "$FILE"]
  }
}
```

### 편집 후 Rust 포맷팅
```json
{
  "id": "post-rustfmt",
  "name": "Rust 자동 포맷",
  "event": "PostToolUse",
  "trigger": {
    "tool": "Write",
    "extension": ".rs"
  },
  "action": {
    "type": "command",
    "command": "rustfmt",
    "args": ["$FILE"]
  }
}
```

### 세션 요약
```json
{
  "id": "session-summary",
  "name": "세션 요약",
  "event": "Stop",
  "trigger": {
    "always": true
  },
  "action": {
    "type": "command",
    "command": "gido",
    "args": ["session", "summary"]
  }
}
```

## 훅 변수

| 변수 | 설명 | 예시 |
|----------|-------------|---------|
| $FILE | 영향받은 파일 경로 | /path/to/file.rs |
| $TOOL | 사용된 도구 | Write, Edit |
| $EVENT | 이벤트 타입 | PostToolUse |
| $SESSION | 세션 ID | abc-123 |
| $TIMESTAMP | 이벤트 타임스탬프 | 2026-02-09T17:00:00Z |
