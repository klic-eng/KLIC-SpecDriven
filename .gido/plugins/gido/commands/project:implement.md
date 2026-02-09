---
name: gido:implement
description: Use when implementing planned tasks sequentially with TDD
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

## When to Use

**Use when:**
- Following a task list from `/gido:plan`
- Prefer sequential, controlled implementation
- Want to review each task before proceeding
- Interactive development with checkpoints

**Don't use when:**
- Full automation desired (use `gido auto` instead)
- Planning implementation (use `/gido:plan` first)
- Quick exploration needed (use `/gido:amen` instead)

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

**Output:**
```markdown
✅ Starting sequential implementation: draft-publish

### Loading tasks
  File: .gido/specs/draft-publish/tasks.md
  Total tasks: 7
  Pending: 7
  Completed: 0

### Current Progress

#### Completed
  (none yet)

#### Pending
  - [ ] 1.1 Draft data model
  - [ ] 1.2 Draft storage
  - [ ] 2.1 Create draft API
  - [ ] 2.2 Update draft API
  - [ ] 2.3 Delete draft API
  - [ ] 3.1 Draft validation

### Starting Task 1.1: Draft data model

**Requirement**: DRAFT-001
WHEN user creates draft content
THE SYSTEM SHALL store content with version and return Draft ID (MUST)

### TDD Cycle

#### 1. RED: Writing failing test
  File: src/content/draft.test.ts
  Test: 'should create draft with ID'
  Status: ✅ Written

#### 2. GREEN: Implementing minimum code
  File: src/content/draft.ts
  Implementation: Draft model with ID generation
  Status: ✅ Implemented

#### 3. REFACTOR: Optimizing code
  Changes: Extract validation, add type safety
  Status: ✅ Refactored

### Task 1.1 Complete: ✅

**Results**:
  Files created: 2
  Tests: 3 assertions
  Coverage: 91%

### Next Task: 1.2 Draft storage

Continue? [Y/n/q]
```

### Continue from Last Task

```bash
gido implement --continue
```

**Output:**
```markdown
✅ Resuming implementation: draft-publish

### Checkpoint State
  Last completed: Task 1.1
  Current: Task 1.2
  Progress: 14% (1/7 tasks)

### Current Task: 1.2 Draft storage

**Requirement**: DRAFT-002
WHEN draft is saved
THE SYSTEM SHALL persist to database with timestamp (MUST)

### TDD Cycle

#### 1. RED: Writing failing test
  File: src/content/storage.test.ts
  Test: 'should persist draft to database'
  Status: ✅ Written

#### 2. GREEN: Implementing minimum code
  File: src/content/storage.ts
  Implementation: Database storage layer
  Status: ✅ Implemented

#### 3. REFACTOR: Optimizing code
  Changes: Add connection pooling, error handling
  Status: ✅ Refactored

### Task 1.2 Complete: ✅

**Results**:
  Files created: 2
  Tests: 4 assertions
  Coverage: 88%

### Next Task: 2.1 Create draft API

Continue? [Y/n/q]
```

### Start from Specific Task

```bash
gido implement draft-publish --task 2.1
```

**Output:**
```markdown
✅ Starting from task: 2.1

### Loading tasks
  File: .gido/specs/draft-publish/tasks.md
  Total tasks: 7

### Task Status
  [✓] 1.1 Draft data model
  [✓] 1.2 Draft storage
  [ ] 2.1 Create draft API ← Current
  [ ] 2.2 Update draft API
  [ ] 2.3 Delete draft API
  [ ] 3.1 Draft validation

### Current Task: 2.1 Create draft API

**Requirement**: DRAFT-010
WHEN client POSTs /api/draft
THE SYSTEM SHALL create draft and return Draft ID (MUST)

### TDD Cycle

#### 1. RED: Writing failing test
  File: src/api/draft.test.ts
  Test: 'POST /api/draft should create draft'
  Status: ✅ Written

#### 2. GREEN: Implementing minimum code
  File: src/api/handlers.ts
  Implementation: POST endpoint handler
  Status: ✅ Implemented

#### 3. REFACTOR: Optimizing code
  Changes: Extract handler, add middleware
  Status: ✅ Refactored

### Task 2.1 Complete: ✅

**Results**:
  Files created: 2
  Tests: 5 assertions
  Coverage: 85%

### Next Task: 2.2 Update draft API

Continue? [Y/n/q]
```

### List All Tasks

```bash
gido implement --list
```

**Output:**
```markdown
## Implementation Status: draft-publish

### Task Overview
  Total: 7 tasks
  Completed: 3 (43%)
  Pending: 4 (57%)

### Task List

#### 1. Data Layer (2 tasks)
  [✓] 1.1 Draft data model
    - Status: Complete
    - Files: 2
    - Tests: 3 assertions
    - Coverage: 91%

  [✓] 1.2 Draft storage
    - Status: Complete
    - Files: 2
    - Tests: 4 assertions
    - Coverage: 88%

#### 2. API Layer (3 tasks)
  [✓] 2.1 Create draft API
    - Status: Complete
    - Files: 2
    - Tests: 5 assertions
    - Coverage: 85%

  [ ] 2.2 Update draft API
    - Status: Pending
    - Requirement: DRAFT-011

  [ ] 2.3 Delete draft API
    - Status: Pending
    - Requirement: DRAFT-012

#### 3. Validation (1 task)
  [ ] 3.1 Draft validation
    - Status: Pending
    - Requirement: DRAFT-020

### Next Steps
  Continue with: gido implement --continue
  Skip to: gido implement --task 2.2
```

### Skip to Task

```bash
gido implement --skip-to 3.1
```

**Output:**
```markdown
⚠️  Skipping to task: 3.1

### Tasks being skipped:
  - 2.2 Update draft API (will remain pending)
  - 2.3 Delete draft API (will remain pending)

### Current Task: 3.1 Draft validation

**Requirement**: DRAFT-020
WHEN draft is saved
THE SYSTEM SHALL validate required fields (MUST)

### TDD Cycle

#### 1. RED: Writing failing test
  File: src/validators/draft.test.ts
  Test: 'should validate required fields'
  Status: ✅ Written

#### 2. GREEN: Implementing minimum code
  File: src/validators/draft.ts
  Implementation: Required field validation
  Status: ✅ Implemented

#### 3. REFACTOR: Optimizing code
  Changes: Extract validator patterns
  Status: ✅ Refactored

### Task 3.1 Complete: ✅

**Results**:
  Files created: 2
  Tests: 4 assertions
  Coverage: 89%

### Note: Tasks 2.2 and 2.3 remain pending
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
