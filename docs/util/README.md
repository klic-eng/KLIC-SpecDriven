# `/gido:util` namespace

**역할**: 검색·목록·내보내기

**커맨드 수**: 3

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/util/*.md`.
> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.

## 🗺️ 한눈에 보는 흐름

```mermaid
flowchart LR
    search([/gido:util:search/]) --> list([/gido:util:list/])
    list --> export([/gido:util:export/])
```

## 🔎 빠른 인덱스

| 커맨드 | 설명 |
|--------|------|
| [`/gido:util:export`](#gido-util-export) | 스펙을 Markdown/JSON으로 내보내기 |
| [`/gido:util:list`](#gido-util-list) | 스펙·매핑·템플릿 목록 조회 |
| [`/gido:util:search`](#gido-util-search) | 스펙 키워드 전문 검색 |

---

## `/gido:util:export`

> Export specs to various formats for documentation, sharing, or archival purposes.

**CLI**: `gido util export <format> <spec> [options]`

**💡 사용 시점**:

- Creating documentation
- Sharing specs with stakeholders
- Archiving completed specs

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `format` | string | ✅ | Export format (html, json, csv, pdf, markdown) |
| `spec` | string | — | Spec name to export (exports all if omitted) |
| `--output` | string | — | Output file or directory path |
| `--include` | string | — | Sections to include (requirements, design, tasks, acceptance, all) |
| `--template` | string | — | Template name for styling |

**예시**:

```bash
# Export user-auth spec as HTML
gido util export html user-auth
# Export all specs as JSON
gido util export json --all --output specs.json
# Export PDF with corporate template
gido util export pdf user-auth --template corporate
```

**연관 커맨드**: `/gido:spec` · `/gido:util:list` · `/gido:project:status`

**워크플로우** — *Export Workflow*:

`/Complete spec` → `/gido:util:export` → `/Share documentation` → `/Archive`

---

## `/gido:util:list`

> List specs, tools, domains, and other project resources with filtering and sorting options.

**CLI**: `gido util list <target> [options]`

**💡 사용 시점**:

- Browsing all specs
- Finding specs by status
- Checking available tools

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `target` | string | ✅ | List target (specs, tools, domains, tiers, categories) |
| `--status` | string | — | Filter by status (draft, review, approved, implemented) |
| `--tier` | string | — | Filter by tier (mvp, core, product, rfp) |
| `--format` | string | — | Output format (text, json, markdown) |
| `--sort` | string | — | Sort order (name, date, status, tier) |

**예시**:

```bash
# List all specs
gido util list specs
# List implemented specs only
gido util list specs --status implemented
# List available tools
gido util list tools
```

**연관 커맨드**: `/gido:util:search` · `/gido:spec` · `/gido:project:status`

**워크플로우** — *List Workflow*:

`/gido:util:list` → `/Select item` → `/View details or edit`

---

## `/gido:util:search`

> Search across specs, requirements, and code by keyword, requirement ID, or tag. Quickly find where features are specified or implemented.

**CLI**: `gido util search <query> [options]`

**💡 사용 시점**:

- Finding a specific requirement
- Locating where a feature is implemented
- Searching by keyword across all specs

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `query` | string | ✅ | Search query (keyword, requirement ID, or tag) |
| `--in` | string | — | Search target (spec, code, all) |
| `--type` | string | — | Search type (keyword, id, tag, regex) |
| `--tier` | string | — | Filter by tier (mvp, core, product, rfp) |
| `--category` | string | — | Filter by requirement category (SFR, DAR, SER, PER, TER) |
| `--format` | string | — | Output format (text, json, markdown) |

**예시**:

```bash
# Search specs for authentication keyword
gido util search "authentication" --in spec
# Find specific requirement by ID
gido util search "G-SFR-AUTH-001" --type id
# Search MVP security requirements
gido util search "security" --type tag --tier mvp
```

**연관 커맨드**: `/gido:util:list` · `/gido:spec` · `/gido:analyze:mapping`

**워크플로우** — *Search Workflow*:

`/gido:util:search` → `/Review results` → `/Navigate to spec or code` → `/Edit or implement`

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)
