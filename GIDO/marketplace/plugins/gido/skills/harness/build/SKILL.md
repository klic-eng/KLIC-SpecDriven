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
**태스크 완성 직후 즉시 mini-verify를 실행한다. 최종 통합 verify는 coord가 실행한다.**
build가 최종 통합 verify를 직접 호출하지 않는다.

---

## 실행 모드

coord로부터 받은 지시의 `모드` 값에 따라 분기한다:

| 모드 | 조건 | 동작 |
|------|------|------|
| **FULL** | Iteration 1 (최초 실행), NEW/EXTEND | 전체 태스크 목록 처음부터 구현 |
| **PARTIAL** | Iteration 2+ (재실행) | Must-Fix/Should-Fix 파일:라인만 수정. 나머지 건드리지 않음 |
| **OPERATE** | OPERATE 모드 진입 | 요청된 버그/수정 파일만 타겟 수정. Phase Gate 적용 |

---

## Phase Gate (구현 시작 전 0번 단계)

> **이 게이트는 coord가 이미 확인했으나 build가 독립 실행될 경우를 위한 방어 확인이다.**
> coord를 통해 정상 호출된 경우 이미 coord가 통과시킨 상태다.

tasks.md가 있으면 반드시 실행:

```bash
cat .gido/specs/<spec>/tasks.md
```

1. 현재 구현할 작업의 Phase 번호 확인
2. 이전 Phase의 모든 태스크 ✅ 확인
3. **미완료 태스크가 있으면 즉시 STOP — 구현하지 않고 coord에 반환**

```
🚫 Phase Gate BLOCKED

구현 요청: Phase N — <작업명>
블로킹 태스크:
  - Phase N-1 / Task X.Y: <태스크명> — 미완료

이전 Phase 완료 전 구현 불가. coord에 반환.
```

> tasks.md가 없으면 Phase Gate skip (출력에 "tasks.md 없음 - Phase Gate skip" 명시).

---

## 실행 흐름

**FULL 모드:**
```
Phase Gate → 스펙 파싱 → [태스크 루프: RED→GREEN→REFACTOR→mini-verify] → lint → Evidence Contract
```

**PARTIAL 모드 (Iteration 2+):**
```
Must-Fix 체크리스트 확인 → 해당 파일만 수정 → 관련 테스트만 재실행 → Evidence Contract
```

**OPERATE 모드:**
```
Phase Gate → 버그/수정 대상 파악 → 해당 파일 타겟 수정 → mini-verify → Evidence Contract
```

---

## FULL 모드 — 태스크 루프

**1. 스펙 파싱** — coord 지시의 스펙/파일 범위를 읽고 구현 태스크 목록을 확정한다.

### Trace Adaptation Contract

- 구현 중 `requirements.md`를 임의 수정하지 않는다.
- 누락된 하위 작업이 발견되면 `tasks.md`에 append-only로 추가하고, 기존 태스크 의미를 바꾸지 않는다.
- 파생 태스크는 깊이 1까지만 허용한다. 파생 태스크가 다시 파생되면 coord에 반환한다.
- acceptance 변경이 필요하면 STOP하고 `gido spec edit` 경로로 회귀한다.
- 모든 새 태스크는 `fulfills:`로 requirement/acceptance를 참조해야 한다.

**2. 태스크별 RED→GREEN→REFACTOR→mini-verify (중단 없이 반복)**

각 태스크에 대해:

### a. RED — 실패 테스트 작성

해당 태스크의 요구사항만 커버하는 테스트를 작성한다.

```bash
cargo test <test_name> 2>&1
# FAIL 확인 필수. FAIL 없으면 GREEN 진입 불가.
```

### b. GREEN — 최소 구현

테스트가 PASS할 때까지만 코드를 쓴다.

```bash
cargo test <test_name> 2>&1
# PASS 확인.
```

### c. REFACTOR — 코드 정리

동작 유지하며 정리. 중복 제거, 명확한 이름, 복잡도 ≤ 10.

```bash
cargo test <test_name> 2>&1
# REFACTOR 후에도 PASS 유지 확인.
```

### d. 태스크 mini-verify — 다음 태스크 진입 전 필수

> **mini-verify = 이 태스크 범위의 테스트만 실행하는 즉각 확인.**
> 전체 cargo test가 아니며, 최종 통합 verify(coord가 실행)와 다르다.

```bash
cargo test <this_task_module_or_test_filter> 2>&1
```

| 결과 | 액션 |
|------|------|
| PASS | 다음 태스크로 즉시 진행 |
| FAIL | **지금 즉시 수정. 다음 태스크 진입 금지.** 수정 후 mini-verify 재실행. |

**태스크 N이 FAIL인 채로 태스크 N+1을 시작하지 않는다.**

**3. 통합 lint** — 모든 태스크 완료 후 1회:

```bash
cargo clippy -- -D warnings 2>&1
cargo fmt --check 2>&1
```

---

## PARTIAL 모드 — 타겟 재수정 (Iteration 2+)

coord로부터 Must-Fix 목록을 받은 경우:

1. verify.md 출력의 `### Must Fix` 섹션에서 `file:line` 체크리스트를 작성한다
2. **해당 파일만 수정한다 — 나머지 파일 절대 건드리지 않는다**
3. 수정한 파일의 관련 테스트만 재실행한다
4. 각 Must-Fix 항목에 수정 증거(커맨드 + 출력)를 기록한다
5. 동일 Must-Fix가 이전 Iteration에도 있었으면 → `[반복 이슈]` 태그 + coord에 에스컬레이션 신호

```bash
# Must-Fix 파일만 타겟
cargo test <related_test_module> 2>&1
```

**전체 cargo test 재실행 금지** — 이미 PASS한 테스트는 건드리지 않는다.

---

## OPERATE 모드 — 버그/수정 타겟

1. 요청된 버그/수정 파일을 파악한다
2. 해당 파일만 수정한다
3. 관련 테스트 실행 후 mini-verify
4. 다른 파일은 건드리지 않는다

---

## Evidence Contract (출력 형식)

모든 작업 완료 후 반드시 이 형식으로 출력하고 종료한다.
**coord와 verify가 이 출력을 소비한다.**

```
## Build Evidence

- Iteration: N/3
- Mode: FULL | PARTIAL | OPERATE
- Files Changed:
  - path/to/file.rs (+N/-M)
  - path/to/test.rs (+N/-M)

### 태스크별 mini-verify (FULL 모드)
- Task N.1: <태스크명> / fulfills: <요구사항ID>, <Acceptance ID> → PASS ✓ / evidence: <test_name 또는 command output>
- Task N.2: <태스크명> / fulfills: <요구사항ID>, <Acceptance ID> → PASS ✓ (수정 1회) / evidence: <test_name 또는 command output>
- Task N.3: <태스크명> / fulfills: <요구사항ID>, <Acceptance ID> → PASS ✓ / evidence: <test_name 또는 command output>

### lint
- cargo clippy: PASS | FAIL
- cargo fmt --check: PASS | FAIL

### Spec mapping
- <요구사항ID> / <Acceptance ID> / <Task ID> → file:line / evidence: <test_name 또는 command output>

### PARTIAL/OPERATE 처리 결과 (해당 시)
- [완료] src/auth.rs:87 — JWT 만료 처리 추가
- [반복 이슈] src/auth.rs:142 — 이전 Iteration 동일 문제 → 에스컬레이션 필요

- Known risks: <없으면 none>
```
