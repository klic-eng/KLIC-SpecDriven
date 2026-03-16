---
name: muse:vsearch
description: 시맨틱 벡터 검색
cli_command: gido muse vsearch <query>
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
  - name: --threshold
    description: Minimum similarity threshold (0.0-1.0)
    required: false
    type: number
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido muse vsearch "how to handle failures gracefully"
    description: Semantic search for failure handling patterns
  - command: gido muse vsearch "secure user data" --domain security
    description: Vector search in security domain
  - command: gido muse vsearch "performance optimization" --threshold 0.8
    description: High-similarity results only
related:
  - gido:muse:search
  - gido:muse:query
  - gido:muse:list
  - gido:muse:analyze
workflows:
  - name: "MUSE Semantic Search Workflow"
    steps:
      - gido:muse:vsearch
      - Review semantic matches
      - gido:muse:read
      - Apply patterns
---

# /gido:muse:vsearch - Semantic Vector Search

## Overview

Semantic/vector search across instincts using embedding-based similarity. Finds patterns by meaning rather than exact keywords, enabling more context-aware discovery.

**Core principle**: Search by intent, not just words. Find conceptually related patterns even when terminology differs.

## When to Use

**Use when:**
- Searching by concept or meaning rather than exact terms
- Finding patterns with different wording but same intent
- Exploring related patterns across domains
- Natural language queries about coding patterns

**Don't use when:**
- Looking for exact keyword matches (use `/gido:muse:search` instead)
- Need best combined results (use `/gido:muse:query` instead)
- Browsing all patterns (use `/gido:muse:list` instead)

## CLI Command

```bash
gido muse vsearch <query>
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `query` | string (positional) | Search query string | Required |
| `--domain` | string | Filter by domain | All domains |
| `--limit` | number | Maximum results | 10 |
| `--threshold` | number | Minimum similarity (0.0-1.0) | 0.5 |
| `--format` | string | Output: text, json, markdown | text |

## Usage Examples

### Semantic Search

```bash
gido muse vsearch "how to handle failures gracefully"
```

**Output:**
```markdown
## Vector Search: "how to handle failures gracefully"

### 6 results (0.34s)

| # | Similarity | Pattern | Domain | Confidence |
|---|-----------|---------|--------|------------|
| 1 | 0.94 | graceful_degradation | resilience | 82% |
| 2 | 0.91 | error_recovery | rust | 88% |
| 3 | 0.87 | result_propagation | rust | 92% |
| 4 | 0.83 | retry_with_backoff | networking | 75% |
| 5 | 0.79 | circuit_breaker | resilience | 70% |
| 6 | 0.72 | fallback_defaults | config | 68% |

### Top Result Detail
**graceful_degradation** (similarity: 0.94)
  Trigger: Service dependency failure
  Action: Degrade to cached/default response
  Occurrences: 18
  Note: Matches intent "handle failures gracefully"
```

### High-Threshold Search

```bash
gido muse vsearch "secure user data" --threshold 0.8 --domain security
```

**Output:**
```markdown
## Vector Search: "secure user data" (domain: security, threshold: 0.8)

### 3 results (0.28s)

| # | Similarity | Pattern | Confidence |
|---|-----------|---------|------------|
| 1 | 0.96 | input_sanitization | 90% |
| 2 | 0.92 | encryption_at_rest | 85% |
| 3 | 0.88 | pii_redaction | 88% |
```

### JSON Output

```bash
gido muse vsearch "caching strategy" --format json --limit 3
```

**Output:**
```json
{
  "query": "caching strategy",
  "method": "vector",
  "total_results": 3,
  "elapsed_ms": 280,
  "results": [
    {
      "rank": 1,
      "similarity": 0.93,
      "id": "instinct_078",
      "pattern": "cache_invalidation",
      "domain": "performance",
      "confidence": 0.80,
      "occurrences": 12
    }
  ]
}
```

## How Vector Search Works

1. **Embedding**: Query text is converted to a dense vector via embedding model
2. **Similarity**: Cosine similarity computed against all stored pattern embeddings
3. **Ranking**: Results ranked by similarity score (1.0 = identical, 0.0 = unrelated)
4. **Filtering**: Domain and threshold filters applied post-ranking

```
Similarity = cos(embed(query), embed(pattern))
           = (A . B) / (||A|| * ||B||)
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:search` | BM25 keyword search |
| `/gido:muse:query` | Hybrid search (BM25 + vector) |
| `/gido:muse:list` | List all MUSE files |
| `/gido:muse:analyze` | Analyze code patterns |

## Tips

- **Natural Language**: Write queries as natural sentences for best semantic matching
- **Concept-Level**: Focus on what you want to achieve, not specific code terms
- **Threshold Tuning**: Start with 0.5, increase to 0.8+ for precision
- **Cross-Domain**: Vector search finds related patterns across different domains
- **Complement BM25**: Use vsearch when keyword search misses conceptually similar results

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No results found" | Lower `--threshold` or remove domain filter |
| "Irrelevant results" | Increase `--threshold` or add domain filter |
| "Embeddings not built" | Run `gido muse analyze` to generate embeddings |
| "Slow search" | Reduce `--limit` or add `--domain` filter |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Search complete | Review results |
| 1 | No results above threshold | Lower threshold or try different query |
| 2 | Embeddings not built | Run `gido muse analyze` first |
| 3 | Embedding model unavailable | Check model configuration |
