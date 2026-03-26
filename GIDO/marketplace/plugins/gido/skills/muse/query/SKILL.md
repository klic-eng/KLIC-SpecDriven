---
name: muse:query
description: 하이브리드 검색 (BM25 + 벡터 + 리랭킹)
cli_command: gido muse query <query>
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
  - name: --bm25-weight
    description: Weight for BM25 score (0.0-1.0)
    required: false
    type: number
  - name: --vector-weight
    description: Weight for vector score (0.0-1.0)
    required: false
    type: number
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido muse query "error handling in async functions"
    description: Hybrid search for async error patterns
  - command: gido muse query "authentication flow" --domain auth
    description: Hybrid search in auth domain
  - command: gido muse query "caching" --bm25-weight 0.3 --vector-weight 0.7
    description: Favor semantic similarity over keywords
related:
  - gido:muse:search
  - gido:muse:vsearch
  - gido:muse:list
  - gido:muse:analyze
workflows:
  - name: "MUSE Query Workflow"
    steps:
      - gido:muse:query
      - Review ranked results
      - gido:muse:read
      - Apply best patterns
---

# /gido:muse:query - Hybrid Search with Re-ranking

## Overview

Hybrid search combining BM25 keyword matching and vector semantic similarity with re-ranking. Delivers the best quality results by leveraging both exact term matching and contextual understanding.

**Core principle**: Best of both worlds. Combine precision of keywords with understanding of semantics.

## When to Use

**Use when:**
- Need the highest quality search results
- Query contains both specific terms and conceptual intent
- Exploring patterns where keyword and semantic search complement each other
- Default search method for general pattern discovery

**Don't use when:**
- Only need exact keyword lookup (use `/gido:muse:search` for speed)
- Only need semantic similarity (use `/gido:muse:vsearch` for simplicity)
- Browsing all patterns (use `/gido:muse:list` instead)

## CLI Command

```bash
gido muse query <query>
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `query` | string (positional) | Search query string | Required |
| `--domain` | string | Filter by domain | All domains |
| `--limit` | number | Maximum results | 10 |
| `--bm25-weight` | number | BM25 score weight (0.0-1.0) | 0.4 |
| `--vector-weight` | number | Vector score weight (0.0-1.0) | 0.6 |
| `--format` | string | Output: text, json, markdown | text |

## Usage Examples

### Default Hybrid Search

```bash
gido muse query "error handling in async functions"
```

**Output:**
```markdown
## Hybrid Search: "error handling in async functions"

### 7 results (0.42s) | BM25: 0.4 | Vector: 0.6

| # | Final | BM25 | Vector | Pattern | Domain | Confidence |
|---|-------|------|--------|---------|--------|------------|
| 1 | 0.95 | 11.2 | 0.96 | async_error_propagation | rust | 90% |
| 2 | 0.91 | 10.8 | 0.92 | result_propagation | rust | 92% |
| 3 | 0.86 | 5.4 | 0.94 | tokio_error_handling | async | 85% |
| 4 | 0.82 | 9.1 | 0.78 | error_mapping | rust | 88% |
| 5 | 0.75 | 3.2 | 0.89 | graceful_shutdown | async | 78% |

### Re-ranking Applied
  Original BM25 top: result_propagation (keyword match)
  Original Vector top: async_error_propagation (semantic match)
  Re-ranked top: async_error_propagation (best combined)

### Top Result Detail
**async_error_propagation** (final: 0.95)
  Trigger: Async function with Result return
  Action: Use `?` with .await for async error propagation
  Occurrences: 34
```

### Weighted Search

```bash
gido muse query "caching" --bm25-weight 0.3 --vector-weight 0.7
```

**Output:**
```markdown
## Hybrid Search: "caching" (BM25: 0.3 | Vector: 0.7)

### 5 results (0.38s)

| # | Final | Pattern | Domain | Confidence |
|---|-------|---------|--------|------------|
| 1 | 0.92 | cache_invalidation | performance | 80% |
| 2 | 0.88 | memoization | optimization | 85% |
| 3 | 0.84 | cache_aside_pattern | architecture | 78% |
| 4 | 0.79 | ttl_management | infrastructure | 72% |
| 5 | 0.71 | lazy_initialization | rust | 88% |
```

### JSON Output

```bash
gido muse query "database transactions" --format json --limit 3
```

**Output:**
```json
{
  "query": "database transactions",
  "method": "hybrid",
  "weights": {"bm25": 0.4, "vector": 0.6},
  "total_results": 3,
  "elapsed_ms": 420,
  "results": [
    {
      "rank": 1,
      "final_score": 0.94,
      "bm25_score": 13.5,
      "vector_score": 0.95,
      "id": "instinct_055",
      "pattern": "transaction_handling",
      "domain": "database",
      "confidence": 0.85,
      "occurrences": 23
    }
  ]
}
```

## How Hybrid Search Works

1. **BM25 Retrieval**: Keyword-based candidates ranked by term frequency
2. **Vector Retrieval**: Embedding-based candidates ranked by cosine similarity
3. **Score Fusion**: Weighted combination of normalized BM25 and vector scores
4. **Re-ranking**: Final re-ranking pass for optimal relevance ordering

```
FinalScore = (bm25_weight * normalize(BM25)) + (vector_weight * VectorSimilarity)
Re-rank: cross-encoder or reciprocal rank fusion
```

## Search Method Comparison

| Aspect | BM25 (`search`) | Vector (`vsearch`) | Hybrid (`query`) |
|--------|-----------------|-------------------|-------------------|
| Speed | Fast | Medium | Slower |
| Exact match | Excellent | Poor | Good |
| Semantic match | Poor | Excellent | Excellent |
| Result quality | Good | Good | Best |
| Use case | Known terms | Concept search | General search |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:search` | BM25 keyword search only |
| `/gido:muse:vsearch` | Vector semantic search only |
| `/gido:muse:list` | List all MUSE files |
| `/gido:muse:analyze` | Analyze code patterns |

## Tips

- **Default Choice**: Use `query` as your default search when unsure
- **Weight Tuning**: Increase `--bm25-weight` for technical terms, `--vector-weight` for concepts
- **Domain Scope**: Add `--domain` to reduce noise in large pattern libraries
- **Quality vs Speed**: If speed matters more, use `search` or `vsearch` directly
- **Re-ranking Insight**: Check BM25 vs Vector columns to understand why results ranked as they did

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No results found" | Try `search` or `vsearch` individually to diagnose |
| "Unexpected ranking" | Adjust `--bm25-weight` and `--vector-weight` |
| "Slow results" | Add `--domain` filter or reduce `--limit` |
| "Index/embeddings missing" | Run `gido muse analyze` to build both |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Search complete | Review results |
| 1 | No results found | Try different query or individual search methods |
| 2 | Index or embeddings not built | Run `gido muse analyze` first |
| 3 | Invalid weight configuration | Ensure weights are 0.0-1.0 |
