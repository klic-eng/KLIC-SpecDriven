---
name: 기도:tdd
description: TDD(Test-Driven Development) 주기를 사용하여 기능이나 버그 수정을 구현할 때 사용
cli_command: gido tdd [feature]
category: development
arguments:
  - name: feature
    description: TDD 주기를 실행할 기능 이름
    required: false
    type: string
  - name: --coverage
    description: 커버리지 보고서 포함
    required: false
    type: boolean
  - name: --watch
    description: 파일 변경 감지 와치 모드
    required: false
    type: boolean
examples:
  - command: gido tdd user-auth
    description: 사용자 인증에 대한 TDD 주기 실행
  - command: gido tdd --watch
    description: TDD 와치 모드 시작
related:
  - gido:code:create
  - gido:code:review
  - superpowers:test-driven-development
workflows:
  - name: "TDD 개발"
    steps:
      - gido:spec
      - gido:tdd
      - gido:code:review
      - gido:verify
---

# /gido:tdd - TDD(Test-Driven Development) 주기

## 개요

TDD(Test-Driven Development) 주기를 실행합니다: RED(실패하는 테스트 작성) → GREEN(통과하게 만들기) → REFACTOR(코드 개선).

**핵심 원칙**: 테스트가 실패하는 것을 보지 못하면, 올바른 것을 테스트하는지 알 수 없습니다.

**규칙의 문자를 위반하는 것은 규칙의 정신을 위반하는 것입니다.**

## 사용 시기

**항상:**
- 새 기능
- 버그 수정
- 리팩토링
- 동작 변경

**예외 (먼저 물어보세요):**
- 일회용 프로토타입
- 생성된 코드
- 구성 파일

"이번만 TDD 건너뛰자"라고 생각하나요? 멈추세요. 그것은 합리화입니다.

## CLI 명령어

```bash
gido tdd [feature] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `feature` | string | 아니오 | 기능 이름 (와치 모드에서는 선택 사항) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--coverage` | flag | 커버리지 보고서 표시 | false |
| `--watch` | flag | 파일 변경 감지 | false |

## 강철 법칙

```
실패하는 테스트 없이 프로덕션 코드를 작성하지 마세요
```

테스트 전에 코드를 작성했나요? 삭제하세요. 처음부터 다시 시작하세요.

**예외 없음:**
- "참고용"으로 유지하지 마세요
- 테스트 작성 중 "적용"하지 마세요
- 보지 마세요
- 삭제는 삭제를 의미합니다

테스트에서 새로 구현합니다. 기간입니다.

## Red-Green-Refactor 주기

```dot
digraph tdd_cycle {
    rankdir=LR;
    red [label="RED\n실패하는 테스트 작성", shape=box, style=filled, fillcolor="#ffcccc"];
    verify_red [label="올바르게\n실패하는지 확인", shape=diamond];
    green [label="GREEN\n최소 코드", shape=box, style=filled, fillcolor="#ccffcc"];
    verify_green [label="통과하는지\n모두 초록색인지 확인", shape=diamond];
    refactor [label="REFACTOR\n정리", shape=box, style=filled, fillcolor="#ccccff"];
    next [label="다음", shape=ellipse];

    red -> verify_red;
    verify_red -> green [label="예"];
    verify_red -> red [label="잘못된\n실패"];
    green -> verify_green;
    verify_green -> refactor [label="예"];
    verify_green -> green [label="아니오"];
    refactor -> verify_green [label="초록색\n유지"];
    verify_green -> next;
    next -> red;
}
```

### RED - 실패하는 테스트 작성

무슨 일이 일어나야 하는지 보여주는 최소 테스트를 하나 작성하세요.

**좋은 테스트:**
```rust
#[test]
fn test_유효한_자격증명으로_로그인하면_토큰을_반환한다() {
    let response = auth::login("user@example.com", "validpass");
    assert!(response.token.is_some());
    assert_eq!(response.status, StatusCode::OK);
}
```
명확한 이름, 실제 동작 테스트, 한 가지만

**나쁜 테스트:**
```rust
#[test]
fn test_login_works() {
    // ... 모호한 구현 세부 정보
}
```
모호한 이름, 구현 테스트(동작 아님)

**요구사항:**
- 한 가지 동작
- 명확한 이름
- 실제 코드 (불가피한 경우가 아니면 모크 금지)

### RED 검증 - 실패하는 것 확인

**필수. 절대 건너뛰지 마세요.**

```bash
cargo test test_유효한_자격증명으로_로그인하면_토큰을_반환한다
```

확인:
- 테스트가 실패합니다 (오류 아님)
- 실패 메시지가 예상대로입니다
- 기능이 없어서 실패합니다 (오타 아님)

**테스트가 통과하나요?** 기존 동작을 테스트하고 있습니다. 테스트를 수정하세요.

**테스트가 오류가 나나요?** 오류를 수정하고 올바르게 실패할 때까지 다시 실행하세요.

### GREEN - 최소 코드

테스트를 통과하는 가장 간단한 코드를 작성하세요.

**좋은 구현:**
```rust
pub fn login(email: &str, password: &str) -> AuthResponse {
    if validate_credentials(email, password) {
        AuthResponse { token: Some(generate_jwt()), status: StatusCode::OK }
    } else {
        AuthResponse { token: None, status: StatusCode::UNAUTHORIZED }
    }
}
```
통과하기에 충분합니다

**나쁜 구현:**
```rust
// ... 옵션, 구성, 추상화로 과잉 엔지니어링
```
과잉 엔지니어링

테스트 이상의 기능을 추가하거나, 다른 코드를 리팩토링하거나, 테스트 이상으로 "개선"하지 마세요.

### GREEN 검증 - 통과하는 것 확인

**필수.**

```bash
cargo test
```

확인:
- 테스트가 통과합니다
- 다른 테스트도 여전히 통과합니다
- 출력이 깨끗합니다 (오류, 경고 없음)

**테스트가 실패하나요?** 코드를 수정하세요, 테스트를 말고.

**다른 테스트가 실패하나요?** 지금 수정하세요.

### REFACTOR - 정리

초록색이 된 후에만:
- 중복 제거
- 이름 개선
- 헬퍼 추출

테스트를 초록색으로 유지하세요. 동작을 추가하지 마세요.

## 사용 예시

### 기본 TDD 주기

```bash
gido tdd user-auth
```

**출력:**
```markdown
## TDD 주기: user-auth

### 현재: AUTH-001 - 사용자 로그인

| 단계 | 상태 | 파일 |
|-------|--------|------|
| RED | ✅ 완료 | tests/auth_test.rs |
| GREEN | 🔄 실행 중 | src/auth.rs |
| REFACTOR | ⏳ 대기 중 | - |

### 테스트 결과
- 통과: 12 / 실패: 1
- 커버리지: 72% → 목표: 80%
```

### 커버리지 보고서 포함

```bash
gido tdd user-auth --coverage
```

모듈별 상세 커버리지 breakdown을 표시합니다.

### 와치 모드

```bash
gido tdd --watch
```

파일이 변경되면 자동으로 테스트를 다시 실행합니다.

## 헌법 준수

| 규칙 | 심각도 | 설명 |
|------|----------|-------------|
| **K-TDD-001** | CRITICAL | 프로덕션 코드 전에 실패하는 테스트 작성 |
| **K-TDD-002** | CRITICAL | 테스트 없이 머지 금지 |
| **K-SPEC-001** | CRITICAL | 스펙에 있는 기능만 구현 |

## 일반적인 합리화

| 변명 | 현실 |
|--------|---------|
| "너무 간단해서 테스트할 필요가 없어" | 간단한 코드도 깨집니다. 테스트는 30초 걸립니다. |
| "나중에 테스트할게" | 즉시 통과하는 테스트는 아무것도 증명하지 않습니다. |
| "테스트 후에도 같은 목표를 달성해" | 테스트 후 = "이게 뭐야?" 테스트 먼저 = "이게 뭘 해야 해?" |
| "이미 수동으로 테스트했어" | 임시적 ≠ 체계적. 기록 없음, 재실행 불가. |
| "X시간 삭제는 낭비야" | 매몰 비용 오류. 테스트되지 않은 코드 유지는 기술 부채입니다. |
| "TDD는 독단적, 나는 실용적이야" | TDD가 실용적입니다. 디버깅보다 버그를 더 빨리 찾습니다. |

## 적신호 - 멈추고 처음부터 다시 시작

- 테스트 전 코드
- 구현 후 테스트
- 테스트가 즉시 통과
- 테스트가 실패한 이유를 설명할 수 없음
- "나중에" 테스트 추가
- "이번만" 합리화
- "이미 수동으로 테스트했어"
- "의식이 아니라 정신"
- "참고용으로 유지" 또는 "기존 코드 적용"
- "이미 X시간을 썼는데, 삭제는 낭비야"
- "이건 다른 이유 때문에..."

**모든 이것은 의미합니다: 코드를 삭제하세요. TDD로 처음부터 다시 시작하세요.**

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:code:create` | TDD로 스펙에서 코드 생성 |
| `/gido:code:review` | TDD 후 코드 검토 |
| `/gido:verify` | 구현 완료 검증 |
| `superpowers:test-driven-development` | 전체 TDD 방법론 |

## 워크플로우 컨텍스트

```mermaid
graph LR
    A["/gido:spec"] --> B["/gido:tdd"]
    B --> C["/gido:code:review"]
    C --> D["/gido:verify"]
```

## 팁

- **테스트당 하나의 동작**: 이름에 "and"가 있나요? 나누세요
- **명확한 이름**: `test_login_works` → `test_유효한_자격증명으로_로그인하면_토큰을_반환한다`
- **실제 코드**: 가능하면 모크 피하기
- **실패하는 것 확인**: RED 검증 건너뛰지 마기
