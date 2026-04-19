---
name: gido:project:implement
description: 스펙 티어별 순차 TDD 구현
cli_command: gido implement [feature] [options]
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
  - name: --skip-to
    description: Skip to specific tier (mvp, core, product)
    required: false
    type: string
  - name: --dry-run
    description: Show execution plan without running
    required: false
    type: boolean
examples:
  - command: gido implement draft-publish
    description: Implement all tasks sequentially
  - command: gido implement --task 2.1
    description: Start from specific task
related:
  - gido:plan
  - gido:amen
  - gido:verify
  - gido:review
workflows:
  - name: "Sequential Implementation Workflow"
    steps:
      - gido plan <feature>
      - gido implement <feature>
      - Review progress at each task
      - gido verify
      - gido review
---

## 요구사항 (EARS + RFC 2119)

🟢 **[G-SFR-IMPL-001]** MVP
WHEN 사용자가 `gido project implement <feature>` 커맨드를 실행하면,
시스템은 `.gido/specs/{feature}/tasks.md` 파일을 탐색하여 작업 목록을 로드하고
첫 번째 대기 중인 작업부터 TDD 사이클(RED→GREEN→REFACTOR)을 **MUST** 시작한다.

🟢 **[G-SFR-IMPL-002]** MVP
WHEN `--continue` 플래그가 지정되면,
시스템은 마지막 체크포인트에서 중단된 작업을 복원하여 구현을 **MUST** 재개한다.
IF 체크포인트가 존재하지 않으면, 시스템은 에러 메시지를 출력하고 종료 코드 1을 **MUST** 반환한다.

🟢 **[G-SFR-IMPL-003]** MVP
WHEN 각 작업의 TDD 사이클이 완료되면,
시스템은 테스트 통과 여부와 커버리지(80% 이상)를 **MUST** 검증한 후,
`tasks.md` 파일의 해당 작업 상태를 완료로 **SHALL** 업데이트한다.

🔵 **[G-SFR-IMPL-004]** Core
WHEN `--task <번호>` 옵션이 지정되면,
시스템은 해당 작업 번호로 직접 이동하여 구현을 **MUST** 시작한다.
IF 지정된 작업 번호가 존재하지 않으면, 유효한 작업 번호 목록을 **SHOULD** 제시한다.

🔵 **[G-SFR-IMPL-005]** Core
WHEN `--skip-to <번호>` 옵션이 지정되면,
시스템은 중간 작업을 건너뛰고 지정 작업으로 이동하되,
건너뛴 작업 목록을 경고로 **MUST** 출력하고 해당 작업들의 상태를 대기중으로 **SHALL** 유지한다.

🟡 **[G-SFR-IMPL-006]** Product
WHEN 작업 실행 중 테스트가 실패하면,
시스템은 실패 원인을 분석하여 사용자에게 수정 가이드를 **SHOULD** 제공하고,
사용자가 수정 완료를 확인할 때까지 다음 작업으로 진행하지 **MUST NOT** 않는다.

---

# /gido:implement - Sequential Implementation

## Overview

Implement planned tasks sequentially using TDD methodology. Executes tasks one by one with RED-GREEN-REFACTOR cycles, updating progress as you go.

**Core principle**: Methodical, sequential implementation. One task at a time with full test coverage.

## 실행 흐름

```
사용자: gido implement <feature>
    ↓
tasks.md 탐색 (.gido/specs/{feature}/tasks.md 또는 ./tasks.md)
    ↓ [파일 없음 → 에러: "No tasks found", 종료 코드 1]
작업 목록 로드 + 체크포인트 확인
    ↓
--continue? ──YES──→ 마지막 체크포인트에서 재개
    ↓ NO
--task N? ──YES──→ 작업 N으로 직접 이동
    ↓ NO
--skip-to N? ──YES──→ 중간 작업 건너뛰기 (⚠️ 경고 출력) → 작업 N
    ↓ NO
첫 번째 대기 작업 선택
    ↓
┌─────── TDD 사이클 루프 ───────┐
│  1. RED: 실패하는 테스트 작성    │
│      ↓                        │
│  2. GREEN: 최소 구현            │
│      ↓                        │
│  3. REFACTOR: 코드 최적화       │
│      ↓                        │
│  [Gate] 테스트 통과? ──NO──→ 수정 필요 (다음 작업 진행 금지)
│      ↓ YES                    │
│  [Gate] 커버리지 ≥ 80%? ──NO──→ 추가 테스트 필요
│      ↓ YES                    │
│  tasks.md 상태 업데이트 (완료)  │
│      ↓                        │
│  체크포인트 저장               │
│      ↓                        │
│  다음 작업 있음? ──NO──→ 구현 완료 → 최종 출력
│      ↓ YES                    │
│  "계속하시겠습니까? [Y/n/q]"   │
│      ├─ Y → 다음 작업으로 루프  │
│      ├─ n → 현재 위치에서 중단   │
│      └─ q → 진행 저장 후 종료   │
└───────────────────────────────┘
```

## 금지 사항 (Prohibitions)

- 테스트가 실패한 상태에서 다음 작업으로 진행하는 것은 **절대 금지** (NEVER)
- 커버리지 80% 미만인 작업을 완료 처리하는 것은 **금지**
- `tasks.md` 없이 구현을 시작하는 것은 **금지** — 반드시 `/gido:plan` 먼저 실행
- RED 단계를 건너뛰고 바로 구현 코드를 작성하는 것은 **절대 금지** (K-TDD-001 위반)
- 스펙에 정의되지 않은 기능을 작업 중 추가하는 것은 **금지** (K-SPEC-001 위반)

## When to Use

**사용 시점:**
- `/gido:plan`에서 생성된 작업 목록 실행
- 순차적이고 제어된 구현 선호
- 각 작업 진행 전 검토 필요
- 체크포인트가 있는 대화형 개발

**사용하지 않을 때:**
- 전체 자동화 필요 (`gido auto` 사용)
- 구현 계획 (`/gido:plan` 먼저)
- 빠른 탐색 필요 (`/gido:amen` 사용)

## CLI Command

```bash
gido implement [feature] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `feature` | string | No* | Feature name (uses current dir if omitted) |

*If omitted, searches current directory for task file

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--task` | string | Start from specific task (e.g., 2.1) | First pending |
| `--continue` | flag | Continue from last checkpoint | false |
|| `--list` | flag | List all tasks and status | false |
| `--skip-to` | string | Skip to task (don't execute intermediate) | - |

## Task Discovery

```bash
# Looks for tasks in:
.gido/specs/{feature}/tasks.md
# Or current directory:
./tasks.md
```

## Usage Examples

### Start Implementation

```bash
gido implement draft-publish
```

**출력:**
```markdown
✅ 순차적 구현 시작: draft-publish

### 작업 로딩
  파일: .gido/specs/draft-publish/tasks.md
  전체 작업: 7개
  대기중: 7개
  완료됨: 0개

### 현재 진행률

#### 완료됨
  (없음)

#### 대기중
  - [ ] 1.1 초안 데이터 모델
  - [ ] 1.2 초안 저장소
  - [ ] 2.1 초안 생성 API
  - [ ] 2.2 초안 수정 API
  - [ ] 2.3 초안 삭제 API
  - [ ] 3.1 초안 검증

### 작업 1.1 시작: 초안 데이터 모델

**요구사항**: DRAFT-001
WHEN 사용자가 초안 콘텐츠를 생성하면
THE SYSTEM SHALL 버전과 함께 콘텐츠를 저장하고 초안 ID를 반환해야 한다 (MUST)

### TDD 사이클

#### 1. RED: 실패하는 테스트 작성
  파일: src/content/draft.test.ts
  테스트: 'should create draft with ID'
  상태: ✅ 작성됨

#### 2. GREEN: 최소 코드 구현
  파일: src/content/draft.ts
  구현: ID 생성이 포함된 초안 모델
  상태: ✅ 구현됨

#### 3. REFACTOR: 코드 최적화
  변경사항: 검증 추출, 타입 안전성 추가
  상태: ✅ 리팩토링됨

### 작업 1.1 완료: ✅

**결과**:
  생성된 파일: 2개
  테스트: 3개 assertion
  커버리지: 91%

### 다음 작업: 1.2 초안 저장소

계속하시겠습니까? [Y/n/q]
```

### Continue from Last Task

```bash
gido implement --continue
```

**출력:**
```markdown
✅ 구현 재개: draft-publish

### 체크포인트 상태
  마지막 완료: 작업 1.1
  현재: 작업 1.2
  진행률: 14% (1/7 작업)

### 현재 작업: 1.2 초안 저장소

**요구사항**: DRAFT-002
WHEN 초안이 저장되면
THE SYSTEM SHALL 타임스탬프와 함께 데이터베이스에 영구 저장해야 한다 (MUST)

### TDD 사이클

#### 1. RED: 실패하는 테스트 작성
  파일: src/content/storage.test.ts
  테스트: 'should persist draft to database'
  상태: ✅ 작성됨

#### 2. GREEN: 최소 코드 구현
  파일: src/content/storage.ts
  구현: 데이터베이스 저장 계층
  상태: ✅ 구현됨

#### 3. REFACTOR: 코드 최적화
  변경사항: 커넥션 풀링 추가, 오류 처리
  상태: ✅ 리팩토링됨

### 작업 1.2 완료: ✅

**결과**:
  생성된 파일: 2개
  테스트: 4개 assertion
  커버리지: 88%

### 다음 작업: 2.1 초안 생성 API

계속하시겠습니까? [Y/n/q]
```

### Step 1: 작업 목록 로드 및 상태 확인

커맨드 실행 시 가장 먼저 `tasks.md`를 탐색하고 현재 진행 상태를 파악한다.
`--list` 플래그 사용 시 이 단계의 출력만 표시하고 종료한다.

### Step 2: TDD 사이클 실행 (RED → GREEN → REFACTOR)

각 작업에 대해 순차적으로 TDD 3단계를 실행한다.
[Gate: 테스트 통과 + 커버리지 80% 이상] 충족 시에만 작업 완료 처리.

### Step 3: 체크포인트 저장 및 다음 작업 전환

완료된 작업의 상태를 `tasks.md`에 기록하고 체크포인트를 저장한다.
사용자에게 계속 여부를 확인한 후 다음 작업으로 전환한다.

### Start from Specific Task

```bash
gido implement draft-publish --task 2.1
```

**출력:**
```markdown
✅ 작업 2.1에서 시작

### 작업 로딩
  파일: .gido/specs/draft-publish/tasks.md
  전체 작업: 7개

### 작업 상태
  [✓] 1.1 초안 데이터 모델
  [✓] 1.2 초안 저장소
  [ ] 2.1 초안 생성 API ← 현재
  [ ] 2.2 초안 수정 API
  [ ] 2.3 초안 삭제 API
  [ ] 3.1 초안 검증

### 현재 작업: 2.1 초안 생성 API

**요구사항**: DRAFT-010
WHEN 클라이언트가 POST /api/draft를 요청하면
THE SYSTEM SHALL 초안을 생성하고 초안 ID를 반환해야 한다 (MUST)

### TDD 사이클

#### 1. RED: 실패하는 테스트 작성
  파일: src/api/draft.test.ts
  테스트: 'POST /api/draft should create draft'
  상태: ✅ 작성됨

#### 2. GREEN: 최소 코드 구현
  파일: src/api/handlers.ts
  구현: POST 엔드포인트 핸들러
  상태: ✅ 구현됨

#### 3. REFACTOR: 코드 최적화
  변경사항: 핸들러 추출, 미들웨어 추가
  상태: ✅ 리팩토링됨

### 작업 2.1 완료: ✅

**결과**:
  생성된 파일: 2개
  테스트: 5개 assertion
  커버리지: 85%

### 다음 작업: 2.2 초안 수정 API

계속하시겠습니까? [Y/n/q]
```

### List All Tasks

```bash
gido implement --list
```

**출력:**
```markdown
## 구현 현황: draft-publish

### 작업 개요
  전체: 7개 작업
  완료됨: 3개 (43%)
  대기중: 4개 (57%)

### 작업 목록

#### 1. 데이터 계층 (2개 작업)
  [✓] 1.1 초안 데이터 모델
    - 상태: 완료
    - 파일: 2개
    - 테스트: 3개 assertion
    - 커버리지: 91%

  [✓] 1.2 초안 저장소
    - 상태: 완료
    - 파일: 2개
    - 테스트: 4개 assertion
    - 커버리지: 88%

#### 2. API 계층 (3개 작업)
  [✓] 2.1 초안 생성 API
    - 상태: 완료
    - 파일: 2개
    - 테스트: 5개 assertion
    - 커버리지: 85%

  [ ] 2.2 초안 수정 API
    - 상태: 대기중
    - 요구사항: DRAFT-011

  [ ] 2.3 초안 삭제 API
    - 상태: 대기중
    - 요구사항: DRAFT-012

#### 3. 검증 (1개 작업)
  [ ] 3.1 초안 검증
    - 상태: 대기중
    - 요구사항: DRAFT-020

### 다음 단계
  계속: gido implement --continue
  건너뛰기: gido implement --task 2.2
```

### Skip to Task

```bash
gido implement --skip-to 3.1
```

**출력:**
```markdown
⚠️  작업 3.1로 건너뜀

### 건너뛴 작업:
  - 2.2 초안 수정 API (대기중으로 유지됨)
  - 2.3 초안 삭제 API (대기중으로 유지됨)

### 현재 작업: 3.1 초안 검증

**요구사항**: DRAFT-020
WHEN 초안이 저장되면
THE SYSTEM SHALL 필수 필드를 검증해야 한다 (MUST)

### TDD 사이클

#### 1. RED: 실패하는 테스트 작성
  파일: src/validators/draft.test.ts
  테스트: 'should validate required fields'
  상태: ✅ 작성됨

#### 2. GREEN: 최소 코드 구현
  파일: src/validators/draft.ts
  구현: 필수 필드 검증
  상태: ✅ 구현됨

#### 3. REFACTOR: 코드 최적화
  변경사항: 검증 패턴 추출
  상태: ✅ 리팩토링됨

### 작업 3.1 완료: ✅

**결과**:
  생성된 파일: 2개
  테스트: 4개 assertion
  커버리지: 89%

### 참고: 작업 2.2와 2.3은 대기중으로 유지됨
```

## 에러 처리 (Error Handling)

| 상황 | 에러 메시지 | 종료 코드 | 복구 방법 |
|------|-------------|-----------|-----------|
| `tasks.md` 없음 | "No tasks found" | 1 | `/gido:plan` 실행 후 재시도 |
| 잘못된 작업 번호 | "Task not found: {번호}" | 2 | `--list`로 유효 번호 확인 |
| 테스트 실패 | "Tests failing: {상세}" | 3 | 구현 코드 수정 후 재실행 |
| 커버리지 부족 | "Coverage {N}% < 80%" | 3 | 추가 테스트 작성 |
| 체크포인트 없음 (`--continue`) | "No checkpoint found" | 1 | `--task`로 시작점 지정 |
| 빌드 오류 | "Build failed: {상세}" | 3 | 컴파일 에러 수정 |
| 디스크 공간 부족 | "Disk space insufficient" | 5 | 디스크 정리 후 `--continue` |

### 엣지 케이스

- **모든 작업이 이미 완료된 경우**: "All tasks complete" 메시지 출력 + `/gido:verify` 실행 안내
- **의존성 작업이 미완료인 상태에서 `--task`로 후속 작업 시작**: 경고 출력 후 사용자 확인 요청
- **동일 feature에 대해 여러 세션이 동시 실행**: 잠금 파일(`.gido/specs/{feature}/.lock`)로 충돌 방지
- **tasks.md 형식이 올바르지 않은 경우**: 파싱 에러 + 올바른 형식 예시 제시
- **중간 작업에서 `q`로 종료 후 tasks.md가 손상된 경우**: 체크포인트에서 복원
- **작업 세트가 비어있는 경우**: tasks.md는 존재하나 작업이 0개인 경우 "No tasks defined" 메시지 출력 + `/gido:plan` 안내
- **구현 중 스펙 변경 요청이 발생한 경우**: 현재 작업을 체크포인트로 저장 후 중단, 스펙 갱신 후 `--continue`로 재개 안내
- **대안 브랜치에서 실행 시**: 메인 브랜치가 아닌 feature 브랜치에서 실행 시 현재 브랜치 이름을 확인하고 경고 없이 진행
- **작업 변경 요청 (순서 변경)**: 사용자가 `--task`로 순서를 변경하려 할 때 건너뛴 작업 대안 목록을 **SHOULD** 제시

## TDD Cycle Details

Each task follows the TDD cycle:

### RED Phase
```typescript
// Write failing test
describe('Draft API', () => {
  it('should create draft and return ID', () => {
    const result = createDraft(content);
    expect(result.id).toBeDefined();
    expect(result.status).toBe('draft');
  });
});
```

### GREEN Phase
```typescript
// Minimal implementation to pass
function createDraft(content: string): Draft {
  return {
    id: generateId(),
    status: 'draft',
    content,
    createdAt: new Date()
  };
}
```

### REFACTOR Phase
```typescript
// Optimized implementation
interface DraftRepository {
  save(draft: Draft): Promise<Draft>;
  findById(id: string): Promise<Draft | null>;
}

class DraftServiceImpl implements DraftService {
  async createDraft(content: string): Promise<Draft> {
    const draft = new Draft(content);
    await this.repository.save(draft);
    return draft;
  }
}
```

## Progress Tracking

Task progress is tracked in `tasks.md`:

```markdown
## Implementation Tasks

### 1. Data Layer
- [x] 1.1 Draft data model
- [x] 1.2 Draft storage

### 2. API Layer
- [x] 2.1 Create draft API
- [ ] 2.2 Update draft API
- [ ] 2.3 Delete draft API

### 3. Validation
- [ ] 3.1 Draft validation
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:plan` | Generate task list |
| `/gido:amen` | Full automation |
| `/gido:verify` | Verify implementation |
| `/gido:review` | Code review |

## Comparison with Other Commands

| Command | Automation | Control | Use Case |
|----------|-----------|---------|----------|
| `gido auto` | Full (6 phases) | None | Production-ready features |
| `/gido:amen` | Full (TDD only) | Low | Rapid prototyping |
| `/gido:implement` | Sequential (task-by-task) | High | Methodical development |
| Manual | None | Full | Exploration, complex logic |

## Tips

- **Use `--list`**: Review all tasks before starting
- **Start Specific**: Use `--task` to begin at specific task
- **Checkpoints**: Each task is a natural checkpoint
- **Continue**: Use `--continue` after interruption
- **Review**: Inspect code before continuing

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No tasks found" | Create tasks.md or run `/gido:plan` first |
| "Task not found" | Use `--list` to see valid task numbers |
| "Tests failing" | Fix implementation before continuing |
| "Coverage low" | Add more tests before marking complete |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Task complete | Continue or review |
| 1 | No tasks found | Run `/gido:plan` first |
| 2 | Task not found | Check task number |
| 3 | Tests failing | Fix implementation |
| 4 | User cancelled | None |

## Task Naming Convention

Tasks use hierarchical numbering:

```
1. Data Layer
  1.1 Model definition
  1.2 Storage implementation

2. API Layer
  2.1 Create endpoint
  2.2 Update endpoint
  2.3 Delete endpoint

3. Validation
  3.1 Input validation
  3.2 Business rules
```

## Task File Format

`tasks.md` format:

```markdown
# Implementation Tasks

## 1. Data Layer

### 1.1 Draft Data Model
**Requirement**: DRAFT-001
**Status**: Pending
**Tests**: 3 assertions

### 1.2 Draft Storage
**Requirement**: DRAFT-002
**Status**: Pending
**Tests**: 4 assertions

## 2. API Layer

### 2.1 Create Draft API
**Requirement**: DRAFT-010
**Status**: Pending
**Tests**: 5 assertions
```

## Interactive Prompts

During implementation, you'll see prompts:

```markdown
Continue to next task? [Y/n/q]
  Y - Yes, continue to next task
  n - No, stop here
  q - Quit and save progress

Review code before continuing? [Y/n]
  Y - Open code editor for review
  n - Continue without review
```

## Integration Workflow

```bash
# 1. Generate tasks
/gido:plan draft-publish

# 2. Review tasks
gido implement --list

# 3. Start implementation
gido implement draft-publish

# 4. After each task, review
# (inspect code, tests, coverage)

# 5. Continue or modify
gido implement --continue

# 6. When all tasks complete
/gido:verify draft-publish
/gido:review draft-publish
```

## Resuming Implementation

After interruption:

```bash
# Check current state
gido implement --list

# Resume from checkpoint
gido implement --continue

# Or jump to specific task
gido implement --task 2.3
```

## 에이전트 연동 (Agent Invocation)

`gido implement`는 내부적으로 다음 에이전트/스킬을 호출할 수 있다:

| 단계 | 호출 대상 | 목적 |
|------|-----------|------|
| 작업 로드 | `gido:project:status` | 현재 프로젝트 상태 확인 |
| RED 단계 | `gido:code:create` (테스트 모드) | 실패하는 테스트 자동 생성 |
| GREEN 단계 | `gido:code:create` (구현 모드) | 최소 구현 코드 생성 |
| REFACTOR 단계 | `gido:code:review` | 리팩토링 대상 식별 |
| Gate 검증 | `gido:check:gate` | 테스트 통과 + 커버리지 검증 |
| 전체 완료 후 | `gido:check:quality` | 최종 코드 품질 검사 |

### Agent 호출 도구 상세

- **에이전트 호출 순서**: 각 TDD 사이클에서 `code:create` 에이전트를 RED/GREEN 단계별로 호출하며, 에이전트 호출 실패 시 사용자에게 수동 작성을 **SHOULD** 안내한다.
- **Agent 도구 선택**: RED 단계에서는 테스트 전용 Agent 도구를 사용하고, GREEN 단계에서는 구현 전용 Agent 도구를 사용한다. 두 도구는 독립적으로 실행된다.
- **에이전트 호출 타임아웃**: 각 에이전트 호출은 300초 타임아웃을 적용하며, 초과 시 `TIMEOUT` 에러를 반환하고 사용자에게 재시도를 **MUST** 안내한다.
- **Agent 도구 출력 검증**: 에이전트가 생성한 코드는 `check:gate` Agent 도구로 자동 검증되며, 검증 실패 시 에이전트 호출을 재시도하거나 사용자에게 수동 수정을 요청한다.

## 최종 출력

모든 작업이 완료되면 다음 형식의 요약을 출력한다:

```markdown
🎉 구현 완료: {feature}

### 구현 요약
  전체 작업: {N}개
  완료됨: {N}개 (100%)
  총 소요 시간: {시간}

### 품질 지표
  생성된 파일: {N}개
  총 테스트: {N}개 assertion
  평균 커버리지: {N}%
  최소 커버리지: {N}% (작업 {X.Y})

### 생성된 파일 목록
  ✅ src/content/draft.ts
  ✅ src/content/draft.test.ts
  ✅ src/content/storage.ts
  ✅ src/content/storage.test.ts
  ...

### 다음 단계
  검증: /gido:verify {feature}
  리뷰: /gido:review {feature}
  커밋: git add -A && git commit -m "feat: implement {feature}"
```
