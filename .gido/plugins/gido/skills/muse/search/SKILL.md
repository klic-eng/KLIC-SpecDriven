---
name: muse:search
description: BM25 키워드 검색
cli_command: gido muse search <query>
category: muse
arguments:
  - name: query
    description: Search query string
    required: true
    type: string
  - name: --domain
    description: Filter by domain
    required: false
    type: string
  - name: --limit
    description: Maximum number of results
    required: false
    type: number
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido muse search "error handling"
    description: Search for error handling patterns
  - command: gido muse search "auth" --domain authentication
    description: Search auth patterns in authentication domain
  - command: gido muse search "database" --limit 5
    description: Search database patterns, top 5 results
related:
  - gido:muse:vsearch
  - gido:muse:query
  - gido:muse:list
  - gido:muse:analyze
workflows:
  - name: "MUSE Search Workflow"
    steps:
      - gido:muse:search
      - Review results
      - gido:muse:read
      - Apply patterns
---

# /gido:muse:search - BM25 Keyword Search

## Overview

BM25 keyword search across instincts and patterns. Returns ranked results with relevance scores based on term frequency and inverse document frequency.

**Core principle**: Fast, precise keyword matching. Find patterns by exact terms and phrases.

## When to Use

**Use when:**
- Searching for specific keywords in instincts
- Looking up known pattern names or identifiers
- Finding patterns by exact terminology
- Quick lookup of specific concepts

**Don't use when:**
- Searching by meaning/context (use `/gido:muse:vsearch` instead)
- Need best-quality hybrid results (use `/gido:muse:query` instead)
- Browsing all patterns (use `/gido:muse:list` instead)

## CLI Command

```bash
gido muse search <query>
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `query` | string (positional) | Search query string | Required |
| `--domain` | string | Filter by domain | All domains |
| `--limit` | number | Maximum results | 10 |
| `--format` | string | Output: text, json, markdown | text |

## Usage Examples

### Basic Keyword Search

```bash
gido muse search "error handling"
```

**Output:**
```markdown
## BM25 Search: "error handling"

### 8 results (0.12s)

| # | Score | Pattern | Domain | Confidence |
|---|-------|---------|--------|------------|
| 1 | 12.4 | result_propagation | rust | 92% |
| 2 | 10.8 | error_mapping | rust | 88% |
| 3 | 9.2 | custom_error_types | rust | 85% |
| 4 | 7.5 | error_logging | observability | 78% |
| 5 | 6.1 | graceful_degradation | resilience | 72% |

### Top Result Detail
**result_propagation** (score: 12.4)
  Trigger: Function returns Result
  Action: Use `?` operator for propagation
  Occurrences: 67
```

### Domain-Filtered Search

```bash
gido muse search "token" --domain authentication
```

**Output:**
```markdown
## BM25 Search: "token" (domain: authentication)

### 3 results (0.08s)

| # | Score | Pattern | Confidence |
|---|-------|---------|------------|
| 1 | 15.2 | jwt_creation | 95% |
| 2 | 11.7 | token_validation | 82% |
| 3 | 8.3 | token_refresh | 78% |
```

### JSON Output

```bash
gido muse search "database" --format json --limit 3
```

**Output:**
```json
{
  "query": "database",
  "method": "bm25",
  "total_results": 3,
  "elapsed_ms": 45,
  "results": [
    {
      "rank": 1,
      "score": 14.2,
      "id": "instinct_042",
      "pattern": "transaction_handling",
      "domain": "database",
      "confidence": 0.85,
      "occurrences": 23
    }
  ]
}
```

## How BM25 Works

BM25 (Best Matching 25) ranks documents by:
1. **Term Frequency (TF)**: How often query terms appear in the pattern
2. **Inverse Document Frequency (IDF)**: Rarity of terms across all patterns
3. **Document Length Normalization**: Shorter, focused patterns score higher

```
Score = sum(IDF(qi) * (TF(qi) * (k1 + 1)) / (TF(qi) + k1 * (1 - b + b * |D|/avgDL)))
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:vsearch` | Semantic/vector search |
| `/gido:muse:query` | Hybrid search (BM25 + vector) |
| `/gido:muse:list` | List all MUSE files |
| `/gido:muse:analyze` | Analyze code patterns |

## Tips

- **Exact Terms**: BM25 excels at exact keyword matches
- **Short Queries**: Use 2-4 specific keywords for best results
- **Domain Filter**: Narrow results with `--domain` for precision
- **Combine with vsearch**: If BM25 misses context, try `/gido:muse:vsearch`

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No results found" | Try broader keywords or remove domain filter |
| "Too many results" | Add more specific keywords or use `--domain` |
| "Low relevance scores" | Try `/gido:muse:vsearch` for semantic matching |
| "Index not found" | Run `gido muse analyze` to build index |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Search complete | Review results |
| 1 | No results found | Try different query |
| 2 | Index not built | Run `gido muse analyze` first |
| 3 | Invalid query | Check query syntax |
