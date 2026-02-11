---
name: gido:code:fix
description: console.log, TODO 주석, 포맷팅 문제 등 안전한 품질 이슈 자동 수정 시 사용
cli_command: gido code fix [path] [options]
category: code
arguments:
  - name: path
    description: 수정할 파일 또는 디렉토리 (기본값: .)
    required: false
    type: string
  - name: --dry-run
    description: 파일 수정 없이 변경 사항 미리보기
    required: false
    type: boolean
  - name: --severity
    description: 자동 수정할 최대 심각도 (low, medium, high)
    required: false
    type: string
  - name: --fix-all
    description: 포맷팅을 포함한 모든 안전한 문제 수정
    required: false
    type: boolean
examples:
  - command: gido code fix --dry-run
    description: 적용 전 수정 사항 미리보기
  - command: gido code fix src/
    description: src 디렉토리의 안전한 문제 수정
  - command: gido code fix . --fix-all
    description: 포맷팅을 포함한 모든 안전한 문제 수정
related:
  - gido:check:quality
  - gido:check:security
  - gido:code:review
workflows:
  - name: "자동 수정 워크플로우"
    steps:
      - gido:check:quality
      - gido:code:fix --dry-run
      - 변경 사항 검토
      - gido:code:fix
      - gido:check:quality (검증)
---

# /gido:code:fix - 품질 이슈 자동 수정

## 개요

console.log 문, TODO 주석, 포맷팅 문제와 같은 안전한 품질 이슈를 자동으로 수정합니다. 안전한 미리보기를 위해 기본적으로 dry-run을 사용합니다.

**핵심 원칙**: 안전한 것은 자동 수정, 중요한 것은 수동 수정. 먼저 미리보기, 그 다음 수정.

## 사용 시점

**다음 경우에 사용:**
- 품질 확인에서 LOW 심각도 이슈 발견 후
- 디버그 문 제거
- TODO/FIXME 주석 정리
- 포맷팅 문제 수정
- 커밋 전 정리

**다음 경우에는 사용하지 마세요:**
- 보안 이슈 발견 (수동 수정 필요)
- CRITICAL 위반 (수동으로 검토 후 수정)
- 복잡한 리팩토링 필요 (먼저 `/gido:code:review` 사용)

## CLI 명령어

```bash
gido code fix [path] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `path` | string | 아니오 | 수정할 파일 또는 디렉토리 (기본값: 현재 디렉토리) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--dry-run` | flag | 파일 수정 없이 변경 사항 미리보기 | true |
| `--severity` | string | 자동 수정할 최대 심각도 (low, medium, high) | low |
| `--fix-all` | flag | 포맷팅을 포함한 모든 안전한 문제 수정 | false |

## 자동 수정 가능한 이슈

### LOW 심각도 (자동 수정 안전)

| 이슈 | 패턴 | 수정 | 안전성 |
|-------|---------|-----|--------|
| **console.log** | `console.log(...)` | 라인 제거 | ✅ 안전 |
| **debug println** | `println!(...)` | 라인 제거 | ✅ 안전 |
| **TODO 주석** | `// TODO:` | 라인 제거 | ✅ 안전 |
| **FIXME 주석** | `// FIXME:` | 라인 제거 | ✅ 안전 |
| **HACK 주석** | `// HACK:` | 라인 제거 | ✅ 안전 |
| **후행 공백** | 공백으로 끝나는 라인 | 트림 | ✅ 안전 |
| **여러 빈 라인** | 3개 이상 연속 개행 | 2개로 줄이기 | ✅ 안전 |

### MEDIUM 심각도 (조건부 자동 수정)

| 이슈 | 패턴 | 수정 | 조건 |
|-------|---------|-----|-----------|
| **사용하지 않는 import** | `import { unused }` | 제거 | `--fix-all` 시 |
| **사용하지 않는 변수** | `const x = ...` (미사용) | 주석 처리 | `--fix-all` 시 |
| **일관성 없는 따옴표** | `'`와 `"` 혼용 | 표준화 | `--fix-all` 시 |
| **누락된 세미콜론** | ASI 위험 지점 | 세미콜론 추가 | `--fix-all` 시 |

### 절대 자동 수정 안됨 (수동 검토 필요)

| 이슈 | 심각도 | 이유 |
|-------|----------|--------|
| 하드코딩된 시크릿 | CRITICAL | 보안 위험 |
| SQL 인젝션 | CRITICAL | 로직 변경 필요 |
| XSS 취약점 | CRITICAL | 보안 검토 필요 |
| 깊은 중첩 | HIGH | 리팩토링 판단 필요 |
| 긴 함수 | HIGH | 추출 결정 필요 |

## 사용 예시

### Dry Run (미리보기)

```bash
gido code fix --dry-run
```

**출력:**
```markdown
## 자동 수정 미리보기 (Dry Run)

### 안전하게 수정 가능: 4개 이슈

#### src/utils.rs
- 라인 5: `console.log("debug")` 제거
- 라인 12: `// TODO: Refactor this` 제거
- 라인 23: 후행 공백 트림

#### src/api.rs
- 라인 8: `println!("Request: {:?}", req)` 제거

### 수동 수정 필요: 2개 이슈

#### src/auth.rs
- 라인 15: 하드코딩된 JWT 시크릿 (CRITICAL)
  제안: `let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");`

#### src/db.rs
- 라인 42: 중첩 깊이 6 (HIGH)
  제안: Early Return 패턴 적용

### 요약
- 자동 수정 가능: 4
- 수동 수정 필요: 2
- 영향받은 파일: 3

### 다음으로 수정 적용: gido code fix
```

### 수정 적용

```bash
# 먼저 미리보기 (권장)
gido code fix --dry-run

# 수정 적용
gido code fix
```

### 특정 디렉토리 수정

```bash
gido code fix src/commands/
```

### MEDIUM 심각도 이슈 수정

```bash
gido code fix . --severity medium
```

LOW 및 MEDIUM 심각도 이슈를 수정합니다 (MEDIUM은 `--fix-all` 필요).

### 모든 안전한 이슈 수정

```bash
gido code fix . --fix-all
```

포맷팅, 사용하지 않는 import, 따옴표 표준화 포함.

## 수정 프로세스

### 1. Dry Run (항상 먼저)

```bash
gido code fix --dry-run
```

**표시 내용:**
- 수정될 파일
- 제거될 라인
- 수동 수정이 필요한 이슈

**진행 전 출력을 주의 깊게 검토하세요.**

### 2. 수정 적용

```bash
gido code fix
```

**수행 내용:**
- 디버그 문 제거
- TODO/FIXME 주석 제거
- 공백 트림
- 수정된 파일의 백업 생성

### 3. 검증

```bash
# 품질 재확인
gido check quality

# 테스트 실행
cargo test

# 변경 사항 검토
git diff
```

## 수정 전후 비교

### 수정 전

```rust
// src/auth.rs
pub fn login(email: &str, password: &str) -> Result<AuthResponse> {
    console.log("Login attempt");  // ← 제거됨
    let user = db::find_user(email)?;
    // TODO: 속도 제한 추가  // ← 제거됨

    if verify_password(&user, password) {
        println!("User logged in");  // ← 제거됨
        Ok(AuthResponse { token: generate_token(user.id) })
    } else {
        Err(Error::Unauthorized)
    }
}
```

### 수정 후

```rust
// src/auth.rs
pub fn login(email: &str, password: &str) -> Result<AuthResponse> {
    let user = db::find_user(email)?;

    if verify_password(&user, password) {
        Ok(AuthResponse { token: generate_token(user.id) })
    } else {
        Err(Error::Unauthorized)
    }
}
```

## 안전 원칙

### 1. 먼저 Dry Run

적용 전 항상 변경 사항 미리보기:
```bash
gido code fix --dry-run  # 출력 검토
gido code fix            # 적용
```

### 2. 보안 변경 없음

보안 이슈는 절대 자동 수정되지 않음:
- 하드코딩된 시크릿 → 수동 검토 필요
- SQL 인젝션 → 수동 수정 필요
- XSS 취약점 → 수동 수정 필요

### 3. 로직 변경 없음

자동 수정은 제거/조정만 하며 로직은 변경하지 않음:
- ✅ `console.log` 제거
- ✅ `// TODO:` 제거
- ✅ 공백 트림
- ❌ 함수 리팩토링 금지
- ❌ 조건부 변경 금지
- ❌ 새 코드 추가 금지

### 4. 백업 생성

수정된 파일은 백업됨:
```
src/auth.rs → src/auth.rs.backup
src/api.rs → src/api.rs.backup
```

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:check:quality` | 수정할 이슈 찾기 |
| `/gido:check:security` | 보안 이슈 찾기 (수동 수정) |
| `/gido:code:review` | 자동 수정 후 검토 |

## 워크플로우 컨텍스트

```mermaid
graph LR
    A["/gido:check:quality"] --> B["/gido:code:fix --dry-run"]
    B --> C{검토}
    C -->|승인| D["/gido:code:fix"]
    C -->|우려| E[수동 검토]
    D --> F["/gido:check:quality"]
    F -->|통과| G["커밋"]
    F -->|실패| E
```

## 팁

- **항상 Dry Run**: 적용 전 변경 사항 미리보기
- **단계별 수정**: 먼저 LOW 수정, `--fix-all`로 MEDIUM 수정
- **Diff 검토**: 자동 수정 후 `git diff` 확인
- **테스트 실행**: 수정 후에도 테스트 통과 확인
- **별도 커밋**: 자동 수정 변경사항을 별도로 커밋

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "변경 사항이 너무 많음" | 먼저 `--dry-run`으로 실행, 주의 깊게 검토 |
| "수정으로 테스트 실패" | 백업에서 복원: `*.backup` 파일 |
| "오탐 양성" | 제외를 위한 패턴 보고 |
| "시크릿이 수정되지 않음" | 시크릿은 수동 수정 필요 (보안) |
| "수정된 것이 없음" | 심각도 수준 확인, `--severity medium` 사용 |

## 백업에서 복원

자동 수정으로 문제가 발생한 경우:

```bash
# 단일 파일 복원
mv src/auth.rs.backup src/auth.rs

# 모든 백업 복원
find . -name "*.backup" | while read f; do
  mv "$f" "${f%.backup}"
done
```

## 종료 코드

| 코드 | 의미 | 동작 |
|------|---------|--------|
| 0 | 수정 성공 적용 | 변경 사항 검토 |
| 1 | 수정 가능한 이슈 없음 | 모두 정상 |
| 2 | 경로를 찾을 수 없음 | 경로 확인 |
| 3 | 이슈 있는 Dry run | 검토 후 `--dry-run` 없이 재실행 |
| 4 | 수동 수정 필요 | 제안 사항 검토 |

## 수정 빈도

### 자동 수정 실행 시기

- **커밋 전**: 커밋 전 정리
- **PR 전**: 코드 검토 준비
- **리팩토링 후**: 잔여물 제거
- **정기적으로**: 주간 정리

### 실행하지 않을 시기

- **활성 디버깅 중**: 디버그 문 유용
- **검토 전**: TODO 주석에 정보 포함
- **기능 개발 중**: 진행 중인 작업

## 고급 사용법

### 특정 패턴만 수정

```bash
# console.log만 (사용자 정의 grep + sed)
grep -r "console.log" src/ | cut -d: -f1 | sort -u | xargs sed -i '/console.log/d'

# TODO 주석만
grep -r "// TODO:" src/ | cut -d: -f1 | sort -u | xargs sed -i '/\/\/ TODO:/d'
```

### Git과 결합

```bash
# 스테이징된 변경만 수정
git diff --name-only --cached | xargs gido code fix

# 수정 및 커밋
gido code fix
git add .
git commit -m "chore: 품질 이슈 자동 수정"
```

## 수동 수정 가이드

자동 수정할 수 없는 이슈의 경우 도구가 가이드를 제공합니다:

### 하드코딩된 시크릿

```rust
// BAD
const API_KEY = "sk-proj-abc123";

// GOOD
let api_key = std::env::var("OPENAI_API_KEY")
    .expect("OPENAI_API_KEY must be set");
```

### 깊은 중첩

```rust
// BAD (중첩 깊이 4)
fn process(user: Option<User>) {
    if let Some(u) = user {
        if u.is_active {
            if u.has_permission {
                do_action();
            }
        }
    }
}

// GOOD (중첩 깊이 1)
fn process(user: Option<User>) {
    let user = match user {
        Some(u) if u.is_active => u,
        _ => return,
    };

    if !user.has_permission {
        return;
    }

    do_action();
}
```
