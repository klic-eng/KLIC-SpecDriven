---
name: gido:harness:build
description: GIDO harness 구현 - corpus/tdd-implementer 패턴으로 테스트 우선 구현
cli_command: gido harness build <spec>
category: harness
arguments:
  - name: spec
    description: 구현할 스펙명 또는 작업 설명
    required: true
    type: string
examples:
  - command: gido harness build "user-auth"
    description: user-auth 스펙 기반 TDD 구현
related:
  - gido:harness:coord
  - gido:harness:plan
  - gido:harness:verify
---

# GIDO harness 구현

## 역할

TDD RED→GREEN→REFACTOR로 코드를 구현한다.
**5단계를 중단 없이 순서대로 실행하고, 완료 후 Evidence Contract를 반환한다.**
verify는 coord가 실행한다. build가 직접 verify를 호출하지 않는다.

## 실행 규칙

각 단계 사이에 멈추지 않는다. 단계 완료 즉시 다음 단계로 진행한다.

```
스펙 파싱 → RED → GREEN → REFACTOR → lint 확인 (중단 없이)
```

Iteration N 이면 coord로부터 받은 Must-Fix 목록을 먼저 확인하고 시작한다.

## 5단계 실행

**1. 스펙 파싱** — coord 지시에 명시된 스펙/파일 범위를 읽고 이번에 구현할 요구사항을 확정한다.

**2. RED** — 실패하는 테스트를 먼저 작성한다. 테스트를 실행하여 FAIL을 확인한다.

**3. GREEN** — 테스트를 통과시키는 최소 코드를 작성한다. 다른 테스트가 깨지면 즉시 수정한다.

**4. REFACTOR** — 동작 유지하며 코드 정리 (중복 제거, 명확한 이름, 복잡도 ≤ 10).

**5. lint 확인** — `cargo clippy -- -D warnings` + `cargo fmt --check` 통과 확인.

## Evidence Contract (출력 형식)

5단계 완료 후 반드시 이 형식으로 출력하고 종료한다. coord와 verify가 이 출력을 소비한다.

```
## Build Evidence

- Iteration: N/3
- Files Changed:
  - path/to/file.rs (+N/-M)
  - path/to/test.rs (+N/-M)

- RED:      <테스트명> → FAIL ✓
- GREEN:    <테스트명> → PASS ✓
- REFACTOR: 완료

- cargo test 2>&1 (last 10 lines):
  ```
  ...
  test result: ok. N passed
  ```
- cargo clippy: PASS | FAIL
- cargo fmt --check: PASS | FAIL

- Spec mapping:
  - <요구사항ID> → file:line

- Known risks: <없으면 none>
```
