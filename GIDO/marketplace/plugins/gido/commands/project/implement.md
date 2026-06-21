---
name: gido:project:implement
description: 스펙 티어별 순차 TDD 구현
cli_command: /gido:project:implement [feature] [options]
category: implementation
arguments:
  - name: feature
    description: Feature name (e.g., draft-publish)
    required: false
    type: string
options:
  - name: --task
    description: Start from specific task (e.g., 2.1)
    required: false
    type: string
  - name: --continue
    description: Continue from previous task
    required: false
    type: boolean
  - name: --dry-run
    description: Show execution plan without running
    required: false
    type: boolean
examples:
  - command: /gido:project:implement draft-publish
    description: Implement all tasks sequentially
  - command: /gido:project:implement --task 2.1
    description: Start from specific task
related:
  - gido:harness:plan
  - gido:harness:build
  - gido:harness:verify
  - gido:harness:review
workflows:
  - name: "Sequential Implementation Workflow"
    steps:
      - /gido:project:plan <feature>
      - /gido:project:implement <feature>
      - gido harness verify
      - gido harness review
---

# 스펙 티어별 순차 TDD 구현

## 실행 규칙

**각 태스크 사이에 멈추지 않는다. 전체 태스크 목록을 완주한 뒤 결과를 보고한다.**

`--dry-run` 플래그가 있을 때만 각 태스크 전에 미리보기를 출력하고 실제 실행은 생략한다.

멈추는 유일한 조건:
- 테스트 실패 3회 반복 (에스컬레이션)
- `--dry-run` 모드
- 파괴적 변경 감지 (사용자 한 문장 확인)

---

## Phase Gate (태스크 실행 전 — 필수)

tasks.md 로드 후 **반드시 실행**:

```bash
cat .gido/specs/<feature>/tasks.md
```

1. 실행 대상 태스크의 **Phase 번호** 확인
2. 해당 Phase보다 **낮은 모든 Phase의 태스크** ✅ 상태 확인
3. 미완료(✅ 없음) 태스크가 하나라도 있으면 → **즉시 STOP**

```
🚫 Phase Gate BLOCKED

구현 요청: Phase N — <작업명>
미완료 선행 태스크:
  - Phase N-1: <태스크명> (미완료)

Phase N-1을 먼저 완료해야 Phase N 진행 가능.
먼저 진행할 작업: <다음 미완료 태스크>
```

모든 선행 Phase ✅ 확인된 경우에만 아래 단계 진행.

> **`--task N.M` 사용 시**: 해당 태스크의 Phase Gate도 반드시 확인한다. Phase가 건너뛰어지면 이전 Phase 완료 여부를 검사한다.

> tasks.md가 없으면 Phase Gate를 skip하고 진행 (출력에 "tasks.md 없음 - Phase Gate skip" 명시).

---

## 실행 단계

**1. tasks.md 로드** — `.gido/specs/{feature}/tasks.md` 로드. 없으면 Phase Gate skip 후 `gido:code:create <feature>`로 폴백 (출력에 "tasks.md 없음 — code:create 폴백" 명시).

**2. Phase Gate 실행** — 위 Phase Gate 절차 수행. BLOCKED이면 즉시 중단.

**3. 태스크별 TDD 반복** — 각 미완료 태스크에 대해 중단 없이 순서대로:

  > **harness 컨텍스트**: `gido:harness:build`가 활성화된 경우 `Task(corpus)`로 위임한다.
  > 단독 실행(harness 없음): 아래 RED/GREEN/REFACTOR 직접 수행.

  - **RED**: 실패하는 테스트 작성 → 실행하여 FAIL 확인 (RED 건너뜀 금지)
  - **GREEN**: 최소 코드 작성 → 테스트 통과 확인
  - **REFACTOR**: 코드 정리 (복잡도 ≤ 10, 중복 제거)
  - **context7**: 새 외부 라이브러리 사용 시 `resolve_library_id` → `get_library_docs` 먼저 실행
  - **Gate check**: `cargo test` 통과 + 커버리지 ≥ 80% 확인 후 태스크 ✅ 표시

**4. 완료 보고** — 전체 태스크 완주 후:

```
## Implement 완료: <feature>

- 완료 태스크: N개
- 변경 파일: <목록>
- 테스트: N passed
- 커버리지: N%
- 다음 권장: <있으면>
```

> 📎 [Project Implement (Reference)](references/project-implement-reference.md)
