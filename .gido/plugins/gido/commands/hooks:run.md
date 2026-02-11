---
name: gido:hooks:run
description: 훅 실행을 테스트할 때 사용
cli_command: gido hooks run <id> [options]
category: hooks
arguments:
  - name: id
    description: 훅 식별자
    required: true
    type: string
options:
  - name: --event
    description: 특정 이벤트 타입 시뮬레이션
    required: false
    type: string
  - name: --file
    description: $FILE 변수용 테스트 파일 경로
    required: false
    type: string
  - name: --dry-run
    description: 실행 없이 실행될 내용 표시
    required: false
    type: boolean
examples:
  - command: gido hooks run fmt-rust-01
    description: 훅 실행 테스트
  - command: gido hooks run validate-spec --dry-run
    description: 실행 없이 훅 미리보기
related:
  - gido:hooks:list
  - gido:hooks:register
  - gido:hooks:remove
workflows:
  - name: "훅 테스트 워크플로우"
    steps:
      - gido hooks register
      - gido hooks run --dry-run
      - gido hooks run
      - 훅이 올바르게 작동하는지 확인
---

# /gido:hooks:run - 훅 실행

## 개요

등록된 훅을 테스트용으로 실행합니다. 훅 트리거를 시뮬레이션하고 테스트 데이터로 작업을 실행합니다.

**핵심 원칙**: 신뢰하기 전에 테스트하세요. 훅에 의존하기 전에 올바르게 작동하는지 확인하세요.

## 사용 시점

**사용 경우:**
- 새로 등록한 훅을 테스트할 때
- 훅 구성을 검증할 때
- 훅 동작을 디버깅할 때
- 훅 스크립트를 검증할 때

**사용하지 않는 경우:**
- 훅을 등록할 때 (대신 `/gido:hooks:register` 사용)
- 훅을 나열할 때 (대신 `/gido:hooks:list` 사용)
- 훅을 삭제할 때 (대신 `/gido:hooks:remove` 사용)

## CLI 명령어

```bash
gido hooks run <id> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `id` | string | 예 | 훅 식별자 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--event` | string | 이벤트 시뮬레이션: PreToolUse, PostToolUse, Stop | 훅의 이벤트 |
| `--file` | path | $FILE 변수용 테스트 파일 경로 | 현재 파일 |
| `--tool` | string | 도구 시뮬레이션: Write, Edit, Read | Write |
| `--dry-run` | flag | 실행될 내용 표시 | false |
| `--verbose` | flag | 상세 출력 표시 | false |

## 사용 예시

### 훅 실행

```bash
gido hooks run fmt-rust-01
```

**출력:**
```markdown
✅ 훅 실행 중: fmt-rust-01

### 훅 구성
  이름: Rust 코드 포맷팅
  이벤트: PostToolUse
  트리거: .rs 파일에 Write 도구

### 테스트 컨텍스트
  파일: src/main.rs
  도구: Write
  이벤트: PostToolUse
  타임스탬프: 2026-02-09T17:00:00Z

### 작업 실행 중
  명령어: rustfmt
  인자: src/main.rs

### 실행
  시작: 2026-02-09 17:00:00
  소요 시간: 0.3s
  종료 코드: 0

### 출력
  (rustfmt 출력이 있으면 표시)

### 결과: ✅ 성공
  훅이 성공적으로 실행됨
  파일이 포맷팅됨
```

### Dry Run (미리보기)

```bash
gido hooks run fmt-rust-01 --dry-run
```

**출력:**
```markdown
⚠️  Dry run 모드 - 변경사항 없음

### 훅: fmt-rust-01
  이름: Rust 코드 포맷팅
  이벤트: PostToolUse

### 실행할 내용:
  명령어: rustfmt
  인자: src/main.rs
  작업 디렉토리: /mnt/d/DEV/KLIC-SpecDriven/GIDO

### 환경 변수:
  $FILE = src/main.rs
  $TOOL = Write
  $EVENT = PostToolUse
  $SESSION = test-session-123
  $TIMESTAMP = 2026-02-09T17:00:00Z

### 실행하려면 --dry-run 없이 사용하세요
```

### 사용자 정의 파일로 실행

```bash
gido hooks run validate-spec --file .gido/specs/example/requirements.md
```

**출력:**
```markdown
✅ 훅 실행 중: validate-spec

### 훅 구성
  이름: 스펙 검증
  이벤트: PreToolUse
  트리거: .md 파일에 Write 도구

### 테스트 컨텍스트
  파일: .gido/specs/example/requirements.md
  도구: Write
  이벤트: PreToolUse

### 작업 실행 중
  명령어: gido
  인자: spec validate .gido/specs/example/requirements.md

### 실행
  시작: 2026-02-09 17:00:00
  소요 시간: 1.2s
  종료 코드: 0

### 출력
  ✅ 스펙이 유효함
  모든 요구사항이 EARS 형식을 따름
  RFC 2119 키워드가 올바르게 사용됨

### 결과: ✅ 성공
  스펙 검증 통과
```

### 다른 이벤트 시뮬레이션

```bash
gido hooks run session-summary --event Stop
```

**출력:**
```markdown
✅ 훅 실행 중: session-summary

### 훅 구성
  이름: 세션 요약
  이벤트: Stop
  트리거: 항상

### 테스트 컨텍스트
  이벤트: Stop
  타임스탬프: 2026-02-09T17:00:00Z

### 작업 실행 중
  명령어: gido
  인자: session summary

### 실행
  시작: 2026-02-09 17:00:00
  소요 시간: 0.8s
  종료 코드: 0

### 출력
  세션 요약:
  - 사용된 도구: 42
  - 편집된 파일: 15
  - 소요 시간: 2시간 30분

### 결과: ✅ 성공
  세션 요약 생성됨
```

### 상세 출력

```bash
gido hooks run fmt-rust-01 --verbose
```

**출력:**
```markdown
✅ 훅 실행 중: fmt-rust-01 (상세 모드)

### 훅 상세정보
  ID: fmt-rust-01
  이름: Rust 코드 포맷팅
  이벤트: PostToolUse
  우선순위: 10
  생성일: 2026-02-09 10:00:00Z

### 트리거 조건
  도구: Write ✅
  확장자: .rs ✅
  경로 패턴: src/ ✅
  파일: src/main.rs ✅

### 훅이 트리거 조건과 일치함

### 작업 구성
  타입: command
  명령어: rustfmt
  인자: ["$FILE"]
  타임아웃: 30s

### 환경
  PWD: /mnt/d/DEV/KLIC-SpecDriven/GIDO
  PATH: /usr/local/bin:/usr/bin:/...
  RUST_BACKTRACE: 1

### 변수 확장
  $FILE → src/main.rs
  $TOOL → Write
  $EVENT → PostToolUse
  $SESSION → test-session-123
  $TIMESTAMP → 2026-02-09T17:00:00Z

### 실행할 명령어
  rustfmt src/main.rs

### 실행 타임라인
  [0.000s] 명령어 시작
  [0.100s] 파일 읽기 중...
  [0.250s] 포맷팅 중...
  [0.300s] 파일 쓰기 중...
  [0.300s] 명령어 완료

### 결과: ✅ 성공
  종료 코드: 0
  소요 시간: 0.300s
  출력: 42줄
  오류: 0
```

### 실패한 훅 실행

```bash
gido hooks run broken-hook
```

**출력:**
```markdown
❌ 훅 실행 중: broken-hook

### 훅 구성
  이름: Broken Hook
  이벤트: PostToolUse

### 테스트 컨텍스트
  파일: src/test.rs
  도구: Write

### 작업 실행 중
  명령어: nonexistent-command
  인자: src/test.rs

### 실행
  시작: 2026-02-09 17:00:00
  소요 시간: 0.0s
  종료 코드: 127

### 오류 출력
  bash: nonexistent-command: command not found

### 결과: ❌ 실패
  훅 실행 실패
  종료 코드: 127
  이유: 명령어를 찾을 수 없음

### 수정 방법:
  1. 명령어 존재 확인
  2. PATH 확인
  3. 필요한 경우 절대 경로 사용
```

## 테스트 컨텍스트 변수

| 변수 | 설명 | 기본값 |
|----------|-------------|---------|
| $FILE | 파일 경로 | 현재 디렉토리 |
| $TOOL | 도구 이름 | Write |
| $EVENT | 이벤트 타입 | 훅의 이벤트 |
| $SESSION | 세션 ID | test-session-{random} |
| $TIMESTAMP | 이벤트 시간 | 현재 시간 |

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:hooks:list` | 등록된 훅 목록 |
| `/gido:hooks:register` | 새 훅 등록 |
| `/gido:hooks:remove` | 훅 삭제 |

## 팁

- **먼저 Dry Run**: 실행을 미리보려면 `--dry-run` 사용
- **테스트 파일**: 특정 파일로 테스트하려면 `--file` 사용
- **상세 모드**: 디버깅을 위해 `--verbose` 사용
- **다양한 이벤트**: 다양한 시나리오 테스트를 위해 `--event` 사용

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "Hook not found" | `gido hooks list`로 훅 ID 확인 |
| "Command not found" | PATH에 명령어가 있는지 확인 |
| "Permission denied" | 스크립트 권한 확인 |
| "Hook timeout" | 훅 구성에서 타임아웃 증가 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 훅 실행 성공 | 훅 작동 중 |
| 1 | 훅을 찾을 수 없음 | ID 확인 |
| 2 | 훅 실행 실패 | 훅 구성 수정 |
| 3 | 타임아웃 오류 | 타임아웃 증가 |
| 4 | 권한 거부 | 권한 확인 |

## 테스트 워크플로우

### 훅 사용 전

```bash
# 1. ID를 얻기 위해 훅 목록 확인
gido hooks list

# 2. 미리보기를 위해 dry run
gido hooks run <id> --dry-run

# 3. 실제 실행으로 테스트
gido hooks run <id> --verbose

# 4. 특정 파일로 테스트
gido hooks run <id> --file path/to/file.rs

# 5. 성공하면 훅 사용 준비 완료
```

### 다양한 시나리오 테스트

```bash
# 다른 파일 타입으로 테스트
gido hooks run fmt-rust-01 --file src/lib.rs
gido hooks run fmt-rust-01 --file tests/integration_test.rs

# 다른 이벤트로 테스트
gido hooks run validate-spec --event PreToolUse
gido hooks run session-summary --event Stop

# 엣지 케이스 테스트
gido hooks run fmt-rust-01 --file /tmp/test.rs
gido hooks run fmt-rust-01 --file ""
```

## 훅 테스트 체크리스트

훅에 의존하기 전:

- [ ] Dry run 성공
- [ ] 실제 실행 성공
- [ ] 올바른 파일 타입으로 테스트
- [ ] 다양한 시나리오로 테스트
- [ ] 상세 출력이 올바른 동작 표시
- [ ] 오류 처리 작동
- [ ] 성능이 허용 가능함
- [ ] 로그가 명확하고 유용함

## 일반적인 훅 테스트

### 포맷 훅 테스트
```bash
gido hooks run fmt-rust-01 --file src/main.rs --verbose
# 파일이 올바르게 포맷팅되었는지 확인
```

### 검증 훅 테스트
```bash
gido hooks run validate-spec --file specs/feature/requirements.md
# 검증 출력 확인
```

### 스크립트 훅 테스트
```bash
gido hooks run custom-script --file test.data
# 스크립트가 올바른 인자로 실행되는지 확인
```

## 일괄 테스트

```bash
# 모든 훅 테스트
gido hooks list --format json | \
  jq -r '.hooks[].id' | \
  xargs -I {} gido hooks run {} --dry-run

# PostToolUse 훅만 테스트
gido hooks list --event PostToolUse --format json | \
  jq -r '.hooks[].id' | \
  xargs -I {} gido hooks run {} --dry-run
```
