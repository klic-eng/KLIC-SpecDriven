---
name: gido:fix
description: 빌드 오류, 타입 오류, 런타임 문제를 수정할 때 사용
cli_command: gido fix [type] [options]
category: fix
arguments:
  - name: type
    description: 오류 타입 (build, type, runtime, test, all)
    required: false
    type: string
  - name: --error
    description: 수정할 특정 오류 메시지
    required: false
    type: string
  - name: --file
    description: 오류가 포함된 파일
    required: false
    type: string
  - name: --dry-run
    description: 적용 없이 수정 내역 미리보기
    required: false
    type: boolean
examples:
  - command: gido fix build
    description: 빌드 오류 수정
  - command: gido fix type --file src/auth.rs
    description: auth.rs의 타입 오류 수정
  - command: gido fix --error "Cannot find module"
    description: 특정 오류 메시지 수정
related:
  - gido:debug
  - gido:code:fix
  - gido:validate
workflows:
  - name: "수정 워크플로우"
    steps:
      - gido:fix
      - 수정 사항 적용
      - gido:validate
      - 테스트
---

# /gido:fix - 오류 수정

## 개요

빌드 오류, 타입 오류, 런타임 문제, 테스트 실패를 체계적인 분석과 최소한의 변경으로 수정합니다.

**핵심 원칙**: 코드가 아니라 문제를 수정하세요. 최소한의 변경, 최대한의 효과.

## 사용 시점

**다음 경우에 사용:**
- 빌드/컴파일 오류
- 타입 검사 오류
- 런타임 예외
- 테스트 실패
- 임포트/모듈 문제

**다음 경우에는 사용하지 마세요:**
- 체계적인 디버깅 (대신 `gido debug` 사용)
- 보안 취약점 (대신 `gido check security` 사용)
- 코드 품질 문제 (대신 `gido quality fix` 사용)

## CLI 명령어

```bash
gido fix [type] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `type` | string | 아니오 | 오류 타입: build, type, runtime, test, all |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--error` | string | 수정할 특정 오류 메시지 | 모든 오류 |
| `--file` | string | 오류가 포함된 파일 | 모든 파일 |
| `--dry-run` | flag | 적용 없이 수정 내역 미리보기 | false |
| `--interactive` | flag | 대화형 수정 모드 | false |
| `--verbose` | flag | 상세한 수정 과정 출력 | false |

## 오류 타입

### 1. 빌드 오류

컴파일 및 빌드 오류:

```bash
gido fix build
```

**일반적인 빌드 오류:**
| 오류 | 패턴 | 수정 |
|-------|---------|-----|
| 모듈 없음 | `Cannot find module './utils'` | 임포트 경로 수정 |
| 정의되지 않은 변수 | `Cannot find name 'x'` | 변수 선언 |
| 타입 불일치 | `Type 'X' is not assignable to 'Y'` | 타입 캐스팅 또는 인터페이스 |
| 문법 오류 | `Unexpected token` | 문법 수정 |

### 2. 타입 오류

타입 검사 오류:

```bash
gido fix type
```

**일반적인 타입 오류:**
| 오류 | 패턴 | 수정 |
|-------|---------|-----|
| 잘못된 타입 | `Type 'string' is not assignable to 'number'` | 타입 수정 |
| 속성 없음 | `Property 'x' does not exist on type 'Y'` | 속성 추가 |
| Any 타입 | `Variable is implicitly 'any'` | 타입 주석 추가 |
| 제네릭 불일치 | `Expected X but got Y` | 제네릭 타입 수정 |

### 3. 런타임 오류

런타임 예외:

```bash
gido fix runtime
```

**일반적인 런타임 오류:**
| 오류 | 패턴 | 수정 |
|-------|---------|-----|
| Null 참조 | `Cannot read property 'x' of undefined` | Null 체크 추가 |
| 정의되지 않은 함수 | `is not defined` | 임포트 또는 정의 |
| 배열 범위 | `Cannot read property 'x' of undefined` | 범위 체크 |

### 4. 테스트 실패

테스트 실패:

```bash
gido fix test
```

**일반적인 테스트 실패:**
| 오류 | 패턴 | 수정 |
|-------|---------|-----|
| 단언 실패 | `Expected X to equal Y` | 구현 또는 테스트 수정 |
| 시간 초과 | `Test timed out after 5000ms` | 최적화 또는 타임아웃 증가 |
| 의존성 누락 | `Test setup failed` | 의존성 추가 |

## 수정 프로세스

### 1. 오류 분석

```
오류 감지 → 오류 분석 → 근본 원인 식별 → 수정 전략 결정 → 수정 적용 → 검증
```

### 2. 근본 원인 분석

```bash
gido fix --error "Cannot find module" --verbose
```

**출력:**
```markdown
## 오류 분석

### 오류 메시지
`Cannot find module './utils'`

### 위치
파일: src/template/renderer.ts:42
줄: import { validate } from './utils'

### 근본 원인
- 모듈 './utils'가 존재하지 않음
- 올바른 경로는 '../utils'

### 수정 전략
임포트 경로 업데이트: './utils' → '../utils'

### 신뢰도
95% - 프로젝트 구조 기반 높은 신뢰도
```

### 3. 수정 적용

```diff
- import { validate } from './utils'
+ import { validate } from '../utils'
```

### 4. 검증

```bash
✅ 수정 적용 완료
✅ 빌드: 성공
✅ 테스트: 24/24 통과
```

## 사용 예시

### 모든 빌드 오류 수정

```bash
gido fix build
```

모든 빌드 오류를 자동 감지하고 수정합니다.

### 파일의 타입 오류 수정

```bash
gido fix type --file src/auth.rs
```

특정 파일의 타입 오류를 수정합니다.

### 특정 오류 수정

```bash
gido fix --error "Cannot find module"
```

이 오류의 모든 인스턴스를 수정합니다.

### 미리보기 실행

```bash
gido fix build --dry-run
```

적용 없이 수정 내역을 표시합니다.

**출력:**
```markdown
## 수정 미리보기 (Dry Run)

### 적용될 변경사항:

1. src/template/renderer.ts:42
   ```diff
   - import { validate } from './utils'
   + import { validate } from '../utils'
   ```

2. src/auth/login.rs:15
   ```diff
   - let token = createToken();
   + let token: Token = createToken();
   ```

### 요약
- 영향받은 파일: 2개
- 변경된 줄: 2개
- 신뢰도: 90%
```

### 대화형 수정

```bash
gido fix type --interactive
```

확인과 함께 각 수정을 안내합니다.

## 수정 원칙

### 1. 최소한의 변경

```diff
# 좋음: 최소 수정
- return x + y
+ return (x as number) + (y as number)

# 나쁨: 과도한 엔지니어링
- return x + y
+ function add(a: any, b: any): number {
    return Number(a) + Number(b);
  }(x, y)
```

### 2. 아키텍처 변경 없음

- ✅ 임포트 경로 수정
- ✅ 타입 주석 추가
- ✅ 문법 오류 수정
- ❌ 코드 구조 리팩토링
- ❌ 알고리즘 변경
- ❌ 새 기능 추가

### 3. 스펙 준수

**K-SPEC-001**: 깨진 것만 수정하세요. 기능을 추가하지 마세요.

```rust
// ✅ 좋음: 오류 수정
- pub fn authenticate(user: &str) -> Token {
+ pub fn authenticate(user: &str) -> Result<Token, AuthError> {

// ❌ 나쁨: 로깅 추가 (K-SPEC-001 위반)
- pub fn authenticate(user: &str) -> Token {
+ pub fn authenticate(user: &str) -> Token {
+     println!("Authenticating: {}", user);  // 스펙에 없음!
```

### 4. 테스트 우선

수정 후 테스트를 실행하여 검증:

```bash
✅ 수정 적용 완료
✅ cargo test: 성공
✅ 모든 테스트 통과
```

## 수정 전략

### 임포트 경로 수정

```diff
# 상대 경로 문제
- import { foo } from './foo'
+ import { foo } from '../foo'

# 확장자 수정
- import { Component } from './Button'
+ import { Component } from './Button.tsx'
```

### 타입 주석 수정

```diff
# 변수 타입
- let result = calculate();
+ let result: number = calculate();

# 함수 매개변수
- fn process(data) {
+ fn process(data: UserData) {

# 반환 타입
- fn getUser() {
+ fn getUser(): User | null {
```

### Null 안전성 수정

```diff
# Null 체크
- const value = obj.property;
+ const value = obj?.property ?? defaultValue;

# 옵셔널 체이닝
- if (user.address.city) {
+ if (user.address?.city) {
```

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:debug` | 체계적인 디버깅 |
| `/gido:code:fix` | 품질 문제 자동 수정 |
| `/gido:validate` | 수정 후 검증 |

## 팁

- **먼저 미리보기**: 수정 미리보기에 `--dry-run` 사용
- **특정 오류**: 특정 문제 타겟팅에 `--error` 사용
- **파일 범위**: 수정 범위 제한에 `--file` 사용
- **대화형 모드**: 검토를 위해 `--interactive` 사용
- **검증**: 수정 후 항상 테스트 실행

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "자동 수정 불가" | 수동 수정 필요, `gido debug` 사용 |
| "여러 수정 가능" | 선택에 `--interactive` 사용 |
| "수정으로 테스트 실패" | 수정 전략 검토 |
| "신뢰도 낮음" | 수동 검토 권장 |

## 종료 코드

| 코드 | 의미 | 작업 |
|------|---------|--------|
| 0 | 수정 성공 적용 | 테스트 실행 |
| 1 | 오류 없음 | 수정할 것 없음 |
| 2 | 수정 실패 | 수동 수정 필요 |
| 3 | 빌드 여전히 실패 | 다른 접근 방식 시도 |

## 수정 워크플로우

```
오류 → gido fix → 분석 → 수정 → 검증 → 완료
                                ↓
                         여전히 깨진 상태?
                                ↓
                          gido debug
```
