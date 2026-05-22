# `/gido:hooks` namespace

**역할**: 이벤트 훅 등록·실행

**커맨드 수**: 4

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/hooks/*.md`.
> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.

## 🗺️ 한눈에 보는 흐름

```mermaid
flowchart LR
    list([/gido:hooks:list/]) --> register([/gido:hooks:register/])
    register --> run([/gido:hooks:run/])
    register -.-> remove([/gido:hooks:remove/])
```

## 🔎 빠른 인덱스

| 커맨드 | 설명 |
|--------|------|
| [`/gido:hooks:list`](#gido-hooks-list) | GIDO 이벤트 훅 등록 목록 조회 |
| [`/gido:hooks:register`](#gido-hooks-register) | GIDO 이벤트 훅 신규 등록 |
| [`/gido:hooks:remove`](#gido-hooks-remove) | GIDO 이벤트 훅 삭제 |
| [`/gido:hooks:run`](#gido-hooks-run) | GIDO 이벤트 훅 수동 실행 |

---

## `/gido:hooks:list`

> List registered Claude Code-compatible event hooks. Shows hook configuration, status, and trigger conditions.

**CLI**: `gido hooks list [options]`

**💡 사용 시점**:

- Checking active hooks
- Reviewing hook configuration
- Troubleshooting hook behavior

**예시**:

```bash
# List all registered hooks
gido hooks list
# List post-tool hooks
gido hooks list --event PostToolUse
```

**연관 커맨드**: `/gido:hooks:register` · `/gido:hooks:run` · `/gido:hooks:remove`

**워크플로우** — *Hooks Management Workflow*:

`/gido hooks list` → `/Select hook to manage` → `/gido hooks run (test) or gido hooks remove`

---

## `/gido:hooks:register`

> Register Claude Code-compatible event hooks. Hooks automate actions based on tool usage events.

**CLI**: `gido hooks register [options]`

**💡 사용 시점**:

- Setting up code formatting automation
- Adding validation checks
- Configuring session workflows

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--file` | string | — | JSON file path with hook configuration |
| `--id` | string | — | Hook identifier |
| `--name` | string | — | Hook name |
| `--event` | string | — | Event type (PreToolUse, PostToolUse, Stop) |
| `--script` | string | — | Script path to execute |

**예시**:

```bash
# Register hook from JSON file
gido hooks register --file my-hook.json
# Register hook interactively
gido hooks register --id fmt-01 --name "Format Rust" --event PostToolUse
```

**연관 커맨드**: `/gido:hooks:list` · `/gido:hooks:run` · `/gido:hooks:remove`

**워크플로우** — *Hook Registration Workflow*:

`/Create hook configuration` → `/gido hooks register` → `/gido hooks run (test)` → `/Verify hook triggers correctly`

---

## `/gido:hooks:remove`

> Remove registered event hooks from the system. Deletes hook configuration and stops execution.

**CLI**: `gido hooks remove <id>`

**💡 사용 시점**:

- Removing unused hooks
- Replacing broken hooks
- Cleaning up test hooks

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `id` | string | ✅ | Hook identifier |

**예시**:

```bash
# Remove hook with confirmation
gido hooks remove fmt-rust-01
# Remove hook without confirmation
gido hooks remove fmt-rust-01 --force
```

**연관 커맨드**: `/gido:hooks:list` · `/gido:hooks:register` · `/gido:hooks:run`

**워크플로우** — *Hook Removal Workflow*:

`/gido hooks list` → `/Identify hook to remove` → `/gido hooks run (final test)` → `/gido hooks remove`

---

## `/gido:hooks:run`

> Execute registered hooks for testing. Simulates hook triggers and runs actions with test data.

**CLI**: `gido hooks run <id> [options]`

**💡 사용 시점**:

- Testing newly registered hooks
- Verifying hook configuration
- Debugging hook behavior

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `id` | string | ✅ | Hook identifier |

**예시**:

```bash
# Test hook execution
gido hooks run fmt-rust-01
# Preview hook without running
gido hooks run validate-spec --dry-run
```

**연관 커맨드**: `/gido:hooks:list` · `/gido:hooks:register` · `/gido:hooks:remove`

**워크플로우** — *Hook Testing Workflow*:

`/gido hooks register` → `/gido hooks run --dry-run` → `/gido hooks run` → `/Verify hook works correctly`

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)
