# `/gido:project` namespace

**역할**: 초기화·상태·진행률·워크트리

**커맨드 수**: 6

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/project/*.md`.
> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.

## 🗺️ 한눈에 보는 흐름

```mermaid
flowchart LR
    init([/gido:project:init/]) --> workflow([/gido:project:workflow/])
    workflow --> worktree([/gido:project:worktree/])
    worktree --> implement([/gido:project:implement/])
    implement --> status([/gido:project:status/])
    status --> progress([/gido:project:progress/])
```

## 🔎 빠른 인덱스

| 커맨드 | 설명 |
|--------|------|
| [`/gido:project:implement`](#gido-project-implement) | 스펙 티어별 순차 TDD 구현 |
| [`/gido:project:init`](#gido-project-init) | GIDO 프로젝트 초기화 (.gido/ 생성) |
| [`/gido:project:progress`](#gido-project-progress) | 진행률 (기도북) |
| [`/gido:project:status`](#gido-project-status) | 프로젝트 스펙·구현·품질 현황 요약 |
| [`/gido:project:workflow`](#gido-project-workflow) | 프로젝트 워크플로우 설정·관리 |
| [`/gido:project:worktree`](#gido-project-worktree) | Git worktree 격리 작업 공간 관리 |

---

## `/gido:project:implement`

> 스펙 티어별 순차 TDD 구현

**CLI**: `gido project implement [feature] [options]`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `feature` | string | — | Feature name (e.g., draft-publish) |

**예시**:

```bash
# Implement all tasks sequentially
gido project implement draft-publish
# Start from specific task
gido project implement --task 2.1
```

**연관 커맨드**: `/gido:harness:plan` · `/gido:harness:build` · `/gido:harness:verify` · `/gido:harness:review`

**워크플로우** — *Sequential Implementation Workflow*:

`/gido project plan <feature>` → `/gido project implement <feature>` → `/gido harness verify` → `/gido harness review`

---

## `/gido:project:init`

> Creates the initial GIDO spec directory structure for a new project or feature. This is the starting point for all spec-driven development work.

**CLI**: `gido project init <name>`

**💡 사용 시점**:

- 새로운 기능 개발 시작
- 새 프로젝트 생성
- 사용자 스토리 작업 시작

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `name` | string | ✅ | Feature or project name (e.g., user-auth) |
| `--from-legacy` | boolean | — | Extract spec from existing codebase |

**예시**:

```bash
# Create new spec structure for user authentication
gido project init user-auth
# Extract spec from existing payment code
gido project init payment-system --from-legacy
```

**연관 커맨드**: `/gido:spec`

**워크플로우** — *New Feature Development*:

`/gido:project:init` → `/gido:spec` → `/gido:harness:plan` → `/gido:code:create`

---

## `/gido:project:progress`

> View project and feature progress. Track spec implementation status, task completion, and test coverage.

**CLI**: `gido project status [feature] [options]`

**💡 사용 시점**:

- 프로젝트 상태 확인
- 기능 진행률 검토
- 다음 단계 계획

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `feature` | string | — | Specific feature for detailed progress |
| `--detailed` | boolean | — | Show detailed progress with task breakdown |
| `--format` | string | — | Output format (text, json, markdown) |

**예시**:

```bash
# Show overall project progress
gido project status
# Show detailed progress for media-gallery
gido project status media-gallery --detailed
# Export progress as JSON
gido project status --format json
```

**연관 커맨드**: `/gido:project:status` · `/gido:util:list` · `/gido:spec`

**워크플로우** — *Progress Workflow*:

`/gido:project:progress` → `/Identify incomplete items` → `/Plan next steps` → `/Continue implementation`

---

## `/gido:project:status`

> Display comprehensive project status including specs, implementation progress, quality metrics, and recent activity.

**CLI**: `gido project status [options]`

**💡 사용 시점**:

- 작업 세션 시작
- 커밋 전 리뷰
- 상태 미팅

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--verbose` | boolean | — | Detailed status information |
| `--format` | string | — | Output format (text, json, markdown) |

**예시**:

```bash
# Show project status
gido project status
# Show detailed status
gido project status --verbose
```

**연관 커맨드**: `/gido:project:progress` · `/gido:util:list`

**워크플로우** — *Status Check Workflow*:

`/gido:project:status` → `/Review metrics` → `/Plan next steps`

---

## `/gido:project:workflow`

> 프로젝트 워크플로우 설정·관리

**CLI**: `gido project workflow <action> [args]`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `action` | string | ✅ | Workflow action (start, plan, feature, bugfix, list) |
| `--args` | string | — | Additional workflow arguments |
| `--parallel` | number | — | Number of parallel agents |

**예시**:

```bash
# Implement feature with parallel agents
gido project workflow feature "payment system"
# Fix bug with systematic debugging
gido project workflow bugfix "login error"
# List active workflows
gido project workflow list
```

**연관 커맨드**: `/gido:harness:plan` · `/gido:code:debug`

**워크플로우** — *Workflow Orchestration*:

`/gido:project:workflow plan` → `/gido:project:workflow feature` → `/Review results` → `/Verify`

---

## `/gido:project:worktree`

> Git worktree로 격리된 작업 공간을 생성하고 관리합니다. 여러 기능을 동시에 병렬 개발할 수 있으며, 각 작업은 독립적인 디렉토리에서 진행됩니다.

**CLI**: `gido project worktree <action> [options]`

**💡 사용 시점**:

- 새 스펙 구현 시작
- 여러 기능 병렬 개발
- 실험적 기능 개발

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `action` | string | ✅ | Action (create, list, switch, finish, prune) |
| `--spec` | string | — | Spec ID to create worktree for |
| `--branch` | string | — | Branch name (auto-generated from spec if omitted) |
| `--base` | string | — | Base branch (default: main/master) |

**예시**:

```bash
# Create worktree for AUTH-001 spec
gido project worktree create --spec AUTH-001
# List all worktrees
gido project worktree list
# Finish work on AUTH-001 and cleanup
gido project worktree finish --spec AUTH-001
```

**연관 커맨드**: `/gido:harness:plan` · `/gido:project:implement` · `/gido:code:tdd` · `/gido:harness:verify` · `/gido:check:gate`

**워크플로우** — *Worktree Development*:

`/gido:project:worktree create` → `/gido:code:tdd` → `/gido:harness:verify` → `/gido:project:worktree finish`

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)
