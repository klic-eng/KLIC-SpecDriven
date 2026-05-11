---
name: gido:code:tdd
description: TDD enforcer — RED→GREEN→REFACTOR 단계별 게이트 강제 실행
cli_command: gido code tdd [feature]
claude_only: true
category: development
arguments:
  - name: feature
    description: 구현할 기능 또는 수정할 버그
    required: false
    type: string
  - name: --spec
    description: 연결할 스펙 이름 (있을 경우)
    required: false
    type: string
  - name: --lang
    description: 테스트 프레임워크 언어 힌트 (rust|ts|py|go)
    required: false
    type: string
examples:
  - command: /gido:code:tdd user-login
    description: user-login 기능에 대한 TDD enforcer 시작
  - command: /gido:code:tdd "결제 실패 시 롤백" --spec payment-gateway
    description: 스펙 연결 후 TDD 강제 실행
  - command: /gido:code:tdd --spec user-auth
    description: 스펙 기반으로 다음 미구현 요구사항부터 TDD
related:
  - gido:code:create
  - gido:code:review
  - gido:check:gate
workflows:
  - name: "TDD Enforcement"
    steps:
      - gido:code:tdd
      - gido:code:review
      - gido:check:gate
---

# TDD enforcer — RED→GREEN→REFACTOR 게이트

## 역할

`gido:code:create`가 스펙 전체를 TDD로 생성한다면, `gido:code:tdd`는 **단일 동작(behavior) 하나**를
RED → GREEN → REFACTOR 3단계 게이트를 통해 강제 통과시키는 엔포서다.

- 각 단계는 **증거(실행 결과)**가 없으면 다음 단계로 진행 불가
- 스펙 유무와 관계없이 사용 가능 — 레거시 코드 패치, 버그 수정, 리팩터링 모두 적용

---

## 실행 흐름

### STEP 0 — 대상 결정

`--spec` 인자가 있으면 스펙에서 다음 미구현 요구사항을 자동 선택한다.
없으면 사용자가 입력한 `feature`를 자연어로 파싱하여 동작 하나를 도출한다.

```
구현 대상: <단일 동작>
예상 입력: <입력값>
예상 출력: <출력값>
파일 위치: <테스트 파일> / <구현 파일>
```

승인 전 진행하지 않는다. 모호하면 질문한다.

---

### 🔴 STEP 1 — RED (테스트 먼저)

**목표**: 구현 코드 없이 실패하는 테스트를 작성한다.

1. 테스트 파일에 실패 테스트 작성
2. **테스트 실행 — FAIL 확인 필수**
   ```
   ✅ 증거: <테스트 이름> FAILED (예상된 실패)
   ```
3. 테스트가 통과하면 **STOP** — 테스트가 아무것도 검증하지 않는 것이므로 재작성

**게이트**: FAIL 증거 없으면 GREEN 진입 불가.

---

### 🟢 STEP 2 — GREEN (최소 구현)

**목표**: 테스트를 통과시키는 최소한의 코드를 작성한다.

규칙:
- 요청된 동작만 구현 — 다른 기능 추가 금지 (YAGNI)
- 지저분해도 됨 — 정리는 REFACTOR에서

1. 구현 파일에 최소 코드 작성
2. **테스트 실행 — PASS 확인 필수**
   ```
   ✅ 증거: <테스트 이름> PASSED
   ```
3. 다른 테스트가 깨지면 즉시 수정 후 재확인

**게이트**: 전체 테스트 PASS 증거 없으면 REFACTOR 진입 불가.

---

### 🔵 STEP 3 — REFACTOR (코드 정리)

**목표**: 동작은 유지하면서 코드 품질을 높인다.

체크리스트:
- [ ] 중복 제거 (DRY)
- [ ] 함수/변수명 명확화
- [ ] 순환 복잡도 ≤ 10
- [ ] 린터 통과

1. 코드 정리 후 **테스트 재실행 — PASS 유지 확인**
   ```
   ✅ 증거: 전체 테스트 PASSED (REFACTOR 후)
   ```

**선택**: `gido:check:quality`로 정량 검증 가능.

---

### context7 (외부 라이브러리 사용 시)

새 외부 라이브러리/crate를 처음 사용하는 코드 작성 시:
```
context7 → resolve_library_id("<라이브러리명>") → get_library_docs(id, topic="<API 명")
```
fallback: context7 미설치 시 harness:coord에 에스컬레이션.

---

### STEP 4 — 완료 선언 (Corpus Output Format)

3단계 증거가 모두 갖춰진 후:

```
## TDD Cycle 완료

### Evidence
- 🔴 RED:      <테스트명> FAILED ✓
- 🟢 GREEN:    <테스트명> PASSED ✓
- 🔵 REFACTOR: 전체 테스트 PASSED ✓

### Verification Commands Run
- cargo test <test_name>: PASSED
- cargo clippy: 0 warnings

### Spec Compliance
- 연결 스펙: <spec_name 또는 없음>
- 구현 동작: <동작 설명>

다음: /gido:code:tdd (다음 동작) 또는 /gido:code:review
```

---

## 중단 조건 (STOP)

| 상황 | 조치 |
|------|------|
| RED에서 테스트가 통과함 | 테스트가 아무것도 검증하지 않음 → 재작성 |
| GREEN에서 다른 테스트가 깨짐 | REFACTOR 전에 먼저 수정 |
| REFACTOR 후 테스트가 깨짐 | 정리 전 상태로 롤백 후 재시도 |
| 동작 하나가 너무 크게 느껴짐 | 더 작은 단위로 분해 후 재시작 |

---

## code:create와의 차이

| | `gido:code:tdd` | `gido:code:create` |
|---|---|---|
| **입력** | 단일 동작 / 자연어 / 스펙 선택적 | 스펙 필수 |
| **범위** | 동작 하나씩 단계별 | 스펙 전체 요구사항 일괄 |
| **용도** | 버그 수정, 레거시 패치, 집중 구현 | 스펙에서 전체 기능 생성 |
| **게이트** | 단계별 증거 확인 후 수동 진행 | 자동 순환 |
