---
name: gido:check:quality
description: 복잡도, 보안, 유지보수성 표준을 포함한 10가지 규칙에 대해 코드 품질을 분석할 때 사용
cli_command: gido check quality [path]
category: check
arguments:
  - name: path
    description: 검사할 파일 또는 디렉토리 (기본값: .)
    required: false
    type: string
  - name: --max-complexity
    description: 최대 순환 복잡도 임계값
    required: false
    type: number
  - name: --max-nesting
    description: 최대 중첩 깊이 임계값
    required: false
    type: number
  - name: --max-function-size
    description: 최대 함수 크기 (라인 수)
    required: false
    type: number
  - name: --severity
    description: 보고할 최소 심각도 (low, medium, high, critical)
    required: false
    type: string
  - name: --verbose
    description: 라인 번호와 함께 상세 출력
    required: false
    type: boolean
examples:
  - command: gido check quality
    description: 전체 프로젝트 품질 검사
  - command: gido check quality src/ --max-complexity 8
    description: 더 엄격한 복잡도 제한으로 src 검사
  - command: gido check quality . --severity high
    description: 높음 및 중요 이슈만 보고
related:
  - gido:check:compliance
  - gido:check:security
  - gido:code:review
  - gido:code:fix
workflows:
  - name: "품질 검사 워크플로우"
    steps:
      - gido:code:create
      - gido:check:quality
      - gido:code:fix
      - gido:code:review
---

# /gido:check:quality - 코드 품질 분석

## 개요

복잡도, 보안, 유지보수성, 모범 사례를 포함하는 10가지 규칙에 대해 코드 품질을 분석합니다. 실행 가능한 개선 제안을 제공합니다.

**핵심 원칙**: 품질이 중요합니다. 기술 부채는 생산성을 죽입니다.

## 사용 시점

**다음 경우에 사용:**
- 기능 구현 후
- 코드 리뷰 전
- 복잡도가 증가할 때
- CI/CD 파이프라인에서
- 레거시 코드 리팩토링 시

**다음 경우에 사용하지 마세요:**
- 단순 테스트 실행 (테스트 러너 직접 사용)
- 준수만 확인 (대신 `/gido:check:compliance` 사용)
- 보안만 확인 (대신 `/gido:check:security` 사용)

## CLI 명령어

```bash
gido check quality [path] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `path` | string | 아니요 | 검사할 파일 또는 디렉토리 (기본값: 현재 디렉토리) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--max-complexity` | number | 최대 순환 복잡도 | 10 |
| `--max-nesting` | number | 최대 중첩 깊이 | 4 |
| `--max-function-size` | number | 최대 함수 크기 (라인 수) | 50 |
| `--severity` | string | 최소 심각도 (low, medium, high, critical) | low |
| `--verbose` | flag | 라인 번호와 함께 상세 출력 | false |

## 품질 규칙 (10개 전체)

### CRITICAL (즉시 수정 필요)

| 규칙 | 패턴 | 수정 |
|------|---------|-----|
| **하드코딩된 시크릿** | `password = "xxx"`, `API_KEY = "sk-..."` | 환경 변수 사용 |
| **SQL 인젝션** | `format!("SELECT ... {}", input)` | 매개변수화된 쿼리 |
| **명령 인젝션** | `Command::new("sh").arg(format!(...))` | 입력 검증 |
| **XSS 취약점** | `.innerHTML = userInput` | DOMPurify 또는 이스케이프 |

### HIGH (빠른 수정 권장)

| 규칙 | 임계값 | 수정 |
|------|-----------|-----|
| **깊은 중첩** | > 4레벨 | 조기 반환, 가드 절 |
| **긴 함수** | > 50라인 | 메서드 추출 |
| **오류 처리 없음** | `unwrap()`, `expect()` | 적절한 오류 전파 |

### MEDIUM (개선 권장)

| 규칙 | 임계값 | 수정 |
|------|-----------|-----|
| **높은 복잡도** | 순환 복잡도 > 10 | 조건 분리, 전략 패턴 |
| **너무 많은 매개변수** | > 5개 매개변수 | 매개변수 객체 |
| **코드 중복** | DRY 위반 | 함수/모듈로 추출 |

### LOW (정리 권장)

| 규칙 | 패턴 | 수정 |
|------|---------|-----|
| **TODO/FIXME** | `// TODO:`, `// FIXME:` | 이슈 생성, 주석 제거 |
| **console.log** | `console.log()`, `println!` | `/gido:code:fix` 자동 제거 |

## 사용 예시

### 전체 프로젝트 검사

```bash
gido check quality
```

**출력:**
```markdown
## 코드 품질 분석

### 요약
- 스캔된 파일: 42개
- 발견된 위반: 7개
  - CRITICAL: 1개
  - HIGH: 2개
  - MEDIUM: 1개
  - LOW: 3개

### 위반 상세
| 파일 | 라인 | 규칙 | 심각도 | 메시지 |
|------|------|------|----------|---------|
| src/auth.rs | 15 | no-hardcoded-secrets | CRITICAL | 하드코딩된 시크릿 감지됨 |
| src/db.rs | 42 | max-nesting-depth | HIGH | 중첩 깊이 6가 최대 4 초과 |
| src/api.rs | 88 | long-function | HIGH | 함수 67라인이 50 초과 |
| src/utils.rs | 12 | high-complexity | MEDIUM | 복잡도 12가 10 초과 |
| src/main.rs | 5 | console-log | LOW | console.log 발견 |
| src/lib.rs | 23 | todo-comment | LOW | TODO 주석 발견 |

### 권장사항
1. src/auth.rs:15 - 환경 변수로 대체: `std::env::var("AUTH_SECRET")`
2. src/db.rs:42 - 조기 반환 패턴 적용
3. src/api.rs:88 - 메서드 추출: 더 작은 함수로 분할
4. src/utils.rs:12 - 가드 절로 복잡도 감소
5. LOW 심각도 자동 수정을 위해 `/gido:code:fix` 실행
```

### 특정 디렉토리

```bash
gido check quality src/commands/
```

### 사용자 정의 임계값

```bash
# 더 엄격한 복잡도 제한
gido check quality src/ --max-complexity 8

# 더 엄격한 중첩 제한
gido check quality src/ --max-nesting 3

# 더 엄격한 함수 크기
gido check quality src/ --max-function-size 40
```

### 심각도 필터

```bash
# 높음 및 중요 이슈만
gido check quality . --severity high

# 중요 이슈만
gido check quality . --severity critical
```

### 상세 출력

```bash
gido check quality . --verbose
```

라인 번호와 코드 스니펫이 포함된 상세 컨텍스트를 표시합니다.

## 순환 복잡도

**정의**: 소스 코드를 통과하는 선형 독립 경로의 수.

| 복잡도 | 등급 | 조치 |
|------------|--------|--------|
| 1-10 | 양호 | 없음 |
| 11-20 | 보통 | 리팩토링 고려 |
| 21-50 | 높음 | 리팩토링 권장 |
| 50+ | 매우 높음 | 리팩토링 필수 |

**계산:**
```
복잡도 = 결정 수 + 1

각 결정점은 1을 추가:
- if/else
- case/switch/match
- for/while/loop
- catch
- &&, || (불리언 연산자)
- ?: (삼항 연산자)
```

**예시:**
```rust
// 복잡도 = 4 (3개 결정 + 1)
fn calculate_discount(user: &User, amount: f64) -> f64 {
    if user.is_vip {                      // +1
        if amount > 100 {                 // +1
            return amount * 0.8;
        }
    } else if user.is_new {               // +1
        return amount * 0.9;
    }
    amount                                // +1 기본
}
```

## 중첩 깊이

**정의**: 중첩된 블록의 최대 레벨.

| 깊이 | 등급 | 조치 |
|-------|--------|--------|
| 1-2 | 양호 | 없음 |
| 3-4 | 허용 가능 | 모니터링 |
| 5+ | 높음 | 리팩토링 필요 |

**리팩토링 패턴 - 조기 반환:**

```rust
// 나쁨: 중첩 깊이 4
fn process(user: Option<User>) {
    if let Some(u) = user {
        if u.is_active {
            if u.has_permission {
                do_action();
            }
        }
    }
}

// 좋음: 중첩 깊이 1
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

## 함수 크기

| 라인 | 등급 | 조치 |
|-------|--------|--------|
| 1-25 | 양호 | 없음 |
| 26-50 | 허용 가능 | 모니터링 |
| 51-100 | 큼 | 분할 고려 |
| 100+ | 매우 큼 | 리팩토링 필수 |

**리팩토링 패턴 - 메서드 추출:**

```rust
// 나쁨: 87라인
fn process_order(order: Order) -> Result<Response> {
    // ... 87라인의 코드
}

// 좋음: 더 작은 함수로 분할
fn process_order(order: Order) -> Result<Response> {
    validate_order(&order)?;
    let items = fetch_items(&order)?;
    let total = calculate_total(&items)?;
    create_payment(total)?;

    Ok(Response::success())
}

fn validate_order(order: &Order) -> Result<()> {
    // 12라인
}

fn fetch_items(order: &Order) -> Result<Vec<Item>> {
    // 18라인
}

fn calculate_total(items: &[Item]) -> Result<f64> {
    // 15라인
}

fn create_payment(amount: f64) -> Result<()> {
    // 10라인
}
```

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:check:compliance` | 헌법 준수 |
| `/gido:check:security` | 보안 중심 검사 |
| `/gido:code:review` | 품질 검사 후 코드 리뷰 |
| `/gido:code:fix` | 품질 이슈 자동 수정 |

## 워크플로우 맥락

```mermaid
graph LR
    A["/gido:code:create"] --> B["/gido:check:quality"]
    B -->|통과| C["/gido:code:review"]
    B -->|실패| D["/gido:code:fix"]
    D --> B
    C --> E["/gido:verify"]
```

## 팁

- **조기 확인**: PR 전뿐만 아니라 개발 중 실행
- **중요 먼저 수정**: CRITICAL 및 HIGH 이슈 우선
- **자동 수정 사용**: LOW 심각도 이슈는 `/gido:code:fix` 실행
- **복잡도 모니터링**: 높은 복잡도 = 버그 발생지
- **점진적 리팩토링**: 기술 부채가 쌓이지 않도록

## 문제 해결

| 이슈 | 해결책 |
|-------|----------|
| "너무 많은 위반" | CRITICAL만 시작, 점진적 진행 |
| "복잡도가 항상 높음" | 전략 패턴, 상태 머신 고려 |
| "중첩을 줄일 수 없음" | 조기 반환, 메서드 추출 사용 |
| "함수가 너무 김" | 책임별 분할 |
| "오탐" | --max-* 옵션으로 임계값 조정 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 위반 없음 | 모두 좋음 |
| 1 | CRITICAL 위반 | 수정 필수 |
| 2 | HIGH 위반 | 수정 권장 |
| 3 | 경로를 찾을 수 없음 | 경로 확인 |
| 4 | 유효하지 않은 임계값 | 유효한 숫자 사용 |

## 품질 메트릭

### 수정 전

```markdown
## 품질 메트릭
- 평균 복잡도: 14.2 (목표: < 10)
- 최대 중첩 깊이: 6 (목표: < 4)
- 평균 함수 크기: 67 (목표: < 50)
- 코드 중복: 8%
```

### 수정 후

```markdown
## 품질 메트릭
- 평균 복잡도: 7.8 ✅
- 최대 중첩 깊이: 3 ✅
- 평균 함수 크기: 38 ✅
- 코드 중복: 2%
```

## CI/CD 통합

```yaml
# .github/workflows/quality.yml
name: 코드 품질 검사
on: [pull_request]
jobs:
  quality:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: GIDO 품질 검사
        run: |
          cargo install gido
          gido check quality . --severity high --strict
```

## 피해야 할 안티패턴

| 안티패턴 | 왜 나쁜지 | 더 나은 접근 |
|--------------|---------|-----------------|
| 신 함수 | 200+라인, 테스트 불가 | 더 작은 함수 추출 |
| 화살표 코드 | 깊은 중첩, 읽기 어려움 | 조기 반환, 가드 절 |
| 매직 넘버 | `if x > 42` | 명명된 상수 |
| 복사-붙여넣기 | 중복 = 버그 | 함수로 추출 |
| 조기 최적화 | 이유 없는 복잡함 | 단순 유지 |
