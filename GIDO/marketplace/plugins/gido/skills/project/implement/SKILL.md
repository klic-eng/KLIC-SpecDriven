---
name: project:implement
description: 스펙 티어별 순차 TDD 구현
cli_command: gido implement [feature] [options]
category: implementation
arguments:
  - name: feature
    description: Feature name (e.g., draft-publish)
    required: false
    type: string
  - name: --task
    description: Start from specific task (e.g., 2.1)
    required: false
    type: string
  - name: --continue
    description: Continue from previous task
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

# /gido:implement - Sequential Implementation

## Overview

Implement planned tasks sequentially using TDD methodology. Executes tasks one by one with RED-GREEN-REFACTOR cycles, updating progress as you go.

**Core principle**: Methodical, sequential implementation. One task at a time with full test coverage.

## Implementation Rules

구현은 순차적 작업 분해와 단계별 검증을 우선한다.
직접 요청된 범위를 넘어서는 확장 구현, 불필요한 리팩터링, 전면 재작성은 포함하지 않는다.

## Sequential Execution

각 작업은 완료 기준을 충족한 뒤 다음 작업으로 이동한다.
검증되지 않은 상태에서 다음 단계로 넘어가거나, 여러 단계를 한 번에 뭉뚱그려 진행하지 않는다.

## Scope Control

현재 단계의 목적을 달성하는 최소 구현을 우선한다.
인접 영역 정리, 구조 개선, 추가 기능 도입은 직접 필요성이 입증되지 않는 한 보류한다.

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

## Output Format

구현 진행은 다음 순서를 따른다:

1. **Evidence** — 어떤 계획, 요구사항, 또는 현재 상태를 기준으로 이 단계를 수행하는지
2. **Risks / Limits** — 현재 단계에서 막힐 수 있는 조건, 선행 검증, 범위 경계
3. **Implementation Step** — 지금 수행할 작업, 완료 기준, 다음 검증 항목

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
