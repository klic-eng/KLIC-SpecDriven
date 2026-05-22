# `/gido:muse` namespace

**역할**: 코드 패턴 학습·스킬 자동 생성

**커맨드 수**: 10

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/muse/*.md`.
> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.

## 🗺️ 한눈에 보는 흐름

```mermaid
flowchart LR
    init([/gido:muse:init/]) --> analyze([/gido:muse:analyze/])
    analyze --> append([/gido:muse:append/])
    analyze --> suggest([/gido:muse:suggest/])
    suggest --> suggestions([/gido:muse:suggestions/])
    suggestions --> write([/gido:muse:write/])
    write --> claude([/gido:muse:claude/])
    claude --> inject([/gido:muse:inject-context/])
    analyze --> list([/gido:muse:list/])
    list --> read([/gido:muse:read/])
```

## 🔎 빠른 인덱스

| 커맨드 | 설명 |
|--------|------|
| [`/gido:muse:analyze`](#gido-muse-analyze) | MUSE 코드베이스 패턴 추출·분석 |
| [`/gido:muse:append`](#gido-muse-append) | MUSE 메모리에 학습 엔트리 추가 |
| [`/gido:muse:claude`](#gido-muse-claude) | MUSE 학습 결과를 Claude 스킬로 연동 |
| [`/gido:muse:init`](#gido-muse-init) | MUSE 메모리 디렉토리 초기화 |
| [`/gido:muse:inject-context`](#gido-muse-inject-context) | MUSE 학습 컨텍스트를 세션에 주입 |
| [`/gido:muse:list`](#gido-muse-list) | MUSE 메모리 파일 목록 조회 |
| [`/gido:muse:read`](#gido-muse-read) | MUSE 메모리 파일 내용 읽기 |
| [`/gido:muse:suggest`](#gido-muse-suggest) | MUSE 패턴 기반 스킬·규칙·훅 제안 |
| [`/gido:muse:suggestions`](#gido-muse-suggestions) | MUSE 미처리 제안 목록 조회 |
| [`/gido:muse:write`](#gido-muse-write) | MUSE 메모리 파일 작성·수정 |

---

## `/gido:muse:analyze`

> Analyze development patterns for self-reinforcement learning. Extract reusable knowledge (instincts, skills, rules, hooks) from code and sessions.

**CLI**: `gido muse analyze [action] [options]`

**💡 사용 시점**:

- Extracting reusable patterns from code
- Creating skills from successful implementations
- Learning coding habits and instincts

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `action` | string | — | Action to perform (analyze, extract, learn, suggest) |
| `--domain` | string | — | Domain to analyze (authentication, database, api, etc.) |
| `--pattern` | string | — | Pattern type (instinct, skill, rule, hook) |
| `--confidence` | number | — | Minimum confidence threshold (0.0-1.0) |
| `--output` | string | — | Save analysis results to file |
| `--format` | string | — | Output format (json, jsonl, markdown) |

**예시**:

```bash
# Analyze authentication domain patterns
gido muse analyze --domain authentication
# Extract reusable skill from patterns
gido muse analyze --pattern skill --output SKILL.md
# Learn patterns with 80%+ confidence
gido muse analyze --confidence 0.8
```

**연관 커맨드**: `/gido:muse:suggest` · `/gido:muse:list` · `/gido:spec` · `/gido:quality:report`

**워크플로우** — *MUSE Learning Workflow*:

`/gido:muse:analyze` → `/gido:muse:suggest`

---

## `/gido:muse:append`

> Add new entries to MUSE memory files. Supports adding to soul.md, memory.md, and heartbeat.md with structured formatting.

**CLI**: `gido muse append --type <type> --title <title> --content <content>`

**💡 사용 시점**:

- Adding learned patterns to memory
- Logging MUSE activities
- Updating project soul

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--type` | string | ✅ | File type (soul, memory, heartbeat) |
| `--title` | string | ✅ | Entry title |
| `--content` | string | ✅ | Entry content |
| `--tags` | string | — | Entry tags (comma-separated) |

**예시**:

```bash
# Add pattern to memory
gido muse append --type memory --title "JWT Pattern" --content "JWT tokens with 15min expiration"
# Log activity
gido muse append --type heartbeat --title "Analysis Complete" --content "Learned 12 patterns"
```

**연관 커맨드**: `/gido:muse:read` · `/gido:muse:write` · `/gido:muse:list`

**워크플로우** — *MUSE Update Workflow*:

`/gido:muse:analyze` → `/gido:muse:append` → `/gido:muse:read` → `/Verify entry added`

---

## `/gido:muse:claude`

> Integrate MUSE learned patterns with Claude Code skills. Provides commands for patterns, instincts, memory, search, and evolution.

**CLI**: `gido muse claude <cmd> [args]`

**💡 사용 시점**:

- Showing learned patterns to Claude Code
- Evolving patterns into Claude Code skills
- Searching MUSE memory from Claude Code

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `cmd` | string | ✅ | MUSE command (patterns, instincts, memory, search, evolve) |
| `args` | string | — | Command arguments |

**예시**:

```bash
# Show learned patterns
gido muse claude patterns
# Evolve patterns to skill
gido muse claude evolve error-handling
```

**연관 커맨드**: `/gido:muse:analyze` · `/gido:muse:append` · `/gido:muse:inject-context`

**워크플로우** — *Claude Code MUSE Workflow*:

`/gido muse claude patterns` → `/gido muse claude evolve` → `/gido muse inject-context` → `/Use in Claude Code`

---

## `/gido:muse:init`

> Initialize the MUSE (Meta-cognitive Universal Self-improvement Engine) memory system. Creates the core Markdown files for storing learned patterns, instincts, skills, and knowledge.

**CLI**: `gido muse init [options]`

**💡 사용 시점**:

- Setting up MUSE for the first time
- Reinitializing corrupted MUSE files
- Creating fresh MUSE structure

**예시**:

```bash
# Initialize MUSE memory system
gido muse init
# Force reinitialize
gido muse init --force
```

**연관 커맨드**: `/gido:muse:read` · `/gido:muse:list` · `/gido:muse:write`

**워크플로우** — *MUSE Setup Workflow*:

`/gido:muse:init` → `/Write initial entries` → `/gido:muse:analyze` → `/Build pattern knowledge`

---

## `/gido:muse:inject-context`

> Inject MUSE learned patterns into Claude Code sessions. Provides contextual knowledge for improved AI assistance.

**CLI**: `gido muse inject-context [options]`

**💡 사용 시점**:

- Starting Claude Code with domain knowledge
- Providing context for specific tasks
- Injecting high-confidence patterns

**예시**:

```bash
# Inject authentication context
gido muse inject-context --query "authentication"
# Inject high-confidence patterns only
gido muse inject-context --confidence 90
```

**연관 커맨드**: `/gido:muse:claude` · `/gido:muse:analyze`

**워크플로우** — *Context Injection Workflow*:

`/gido muse analyze` → `/gido claude inject-context --query <topic>` → `/Review injected context` → `/Start Claude Code with context`

---

## `/gido:muse:list`

> List all MUSE memory files and their metadata. Shows file sizes, modification times, and content previews.

**CLI**: `gido muse list [options]`

**💡 사용 시점**:

- Exploring MUSE memory contents
- Finding specific pattern files
- Checking memory size and status

**예시**:

```bash
# List all MUSE files
gido muse list
# List skill files
gido muse list --type skills
# Show file contents
gido muse list --content
```

**연관 커맨드**: `/gido:muse:read` · `/gido:muse:init` · `/gido:muse:analyze`

**워크플로우** — *MUSE Discovery Workflow*:

`/gido:muse:list` → `/Select file to read` → `/gido:muse:read` → `/Update or append`

---

## `/gido:muse:read`

> Read and display MUSE memory files. Access project soul, learned memory, activity heartbeat, or instinct patterns.

**CLI**: `gido muse read --type <type>`

**💡 사용 시점**:

- Reviewing project identity and vision
- Checking learned patterns and knowledge
- Viewing activity history

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--type` | string | ✅ | File type to read (soul, memory, heartbeat, instincts) |
| `--format` | string | — | Output format (text, markdown, json) |

**예시**:

```bash
# Read project soul
gido muse read --type soul
# Read memory as JSON
gido muse read --type memory --format json
```

**연관 커맨드**: `/gido:muse:list` · `/gido:muse:write` · `/gido:muse:append`

**워크플로우** — *MUSE Read Workflow*:

`/gido:muse:list` → `/gido:muse:read` → `/Review content` → `/gido:muse:append or gido:muse:write`

---

## `/gido:muse:suggest`

> Generate suggestions from learned MUSE patterns. Creates SKILL.md files, rules, and hooks based on high-confidence patterns.

**CLI**: `gido muse suggest [options]`

**💡 사용 시점**:

- Converting patterns to reusable skills
- Creating enforceable rules from patterns
- Setting up automation hooks

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--analyze` | boolean | — | Analyze patterns before suggesting |
| `--type` | string | — | Suggestion type (skill, rule, hook, all) |
| `--confidence` | number | — | Minimum confidence threshold (0-100) |

**예시**:

```bash
# Analyze and generate suggestions
gido muse suggest --analyze
# Suggest only high-confidence skills
gido muse suggest --type skill --confidence 90
```

**연관 커맨드**: `/gido:muse:analyze` · `/gido:muse:suggestions`

**워크플로우** — *MUSE Suggestion Workflow*:

`/gido:muse:analyze` → `/gido:muse:suggest` → `/Review suggestions` → `/gido:muse:append`

---

## `/gido:muse:suggestions`

> List pending MUSE suggestions. Shows generated SKILL.md files, rules, and hooks awaiting review.

**CLI**: `gido muse suggestions [options]`

**💡 사용 시점**:

- Reviewing generated suggestions
- Checking pending items
- Filtering suggestions by type

**예시**:

```bash
# List all pending suggestions
gido muse suggestions
# List only skill suggestions
gido muse suggestions --type skill
```

**연관 커맨드**: `/gido:muse:suggest` · `/gido:muse:analyze`

**워크플로우** — *MUSE Review Workflow*:

`/gido:muse:suggest` → `/gido:muse:suggestions` → `/Review and select` → `/Apply or dismiss`

---

## `/gido:muse:write`

> Write entire MUSE memory file contents. Replaces existing file content with new content.

**CLI**: `gido muse write --type <type> --content <content>`

**💡 사용 시점**:

- Restoring MUSE from backup
- Bulk updating memory content
- Replacing entire file contents

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--type` | string | ✅ | File type (soul, memory, heartbeat) |
| `--content` | string | ✅ | File content (Markdown formatted) |
| `--file` | string | — | Content file path (alternative to --content) |

**예시**:

```bash
# Write project soul directly
gido muse write --type soul --content "# Project Soul\n\n## Vision\n..."
# Write memory from file
gido muse write --type memory --file memory-backup.md
```

**연관 커맨드**: `/gido:muse:read` · `/gido:muse:append` · `/gido:muse:list`

**워크플로우** — *MUSE Restore Workflow*:

`/Read backup file` → `/gido:muse:write` → `/Verify content restored`

**워크플로우** — *MUSE Bulk Update Workflow*:

`/Prepare content` → `/gido:muse:write` → `/gido:muse:read` → `/Confirm update`

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)
