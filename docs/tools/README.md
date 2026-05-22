# `/gido:tools` namespace

**역할**: 사용 가능 도구·스킬 목록

**커맨드 수**: 1

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/tools/*.md`.
> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.

## 🔎 빠른 인덱스

| 커맨드 | 설명 |
|--------|------|
| [`/gido:tools:list`](#gido-tools-list) | GIDO 사용 가능 도구·스킬 전체 목록 |

---

## `/gido:tools:list`

> List all available GIDO tools including analyzers, builders, test runners, and exporters. Shows tool status, capabilities, and version information.

**CLI**: `gido tools list [options]`

**💡 사용 시점**:

- Discovering available tools
- Checking tool installation status
- Understanding tool capabilities

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--category` | string | — | Filter by category (analyzer, builder, test, export) |
| `--verbose` | boolean | — | Show detailed tool information |

**예시**:

```bash
# List all available tools
gido tools list
# List code analysis tools
gido tools list --category analyzer
```

**연관 커맨드**: `/gido:util:list` · `/gido:help`

**워크플로우** — *Tools Discovery Workflow*:

`/gido:tools:list` → `/Review tool capabilities` → `/Use tool in workflow`

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)
