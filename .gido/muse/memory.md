# MUSE Memory Summary

**Generated**: 2026-02-10
**Project**: GIDO
**Files Analyzed**: 276 Rust files

---

## Learning Statistics

| Type | Count | Avg Confidence |
|------|-------|----------------|
| Instincts | 8 | 92% |
| Skills | 3 | 90% |
| Rules | 5 | 94% |

---

## Domains Analyzed

| Domain | Patterns | Status |
|--------|----------|--------|
| **Error Handling** | Result<T,E> type (197 occurrences) | ✅ Learned |
| **API Development** | Async handlers (132 occurrences) | ✅ Learned |
| **Module Organization** | use crate:: (627 occurrences) | ✅ Learned |
| **Serialization** | Derive macros (48 occurrences) | ✅ Learned |
| **Code Analysis** | Trait-based analyzers (11 occurrences) | ✅ Learned |
| **LLM Integration** | Provider trait (5 providers) | ✅ Learned |

---

## Top Skills Extracted

### 1. API Handler Pattern (92%)
**File**: `.gido/muse/skills/api-handler.md`
- Axum async handlers
- Consistent error responses
- JSON request/response

### 2. LLM Provider Abstraction (90%)
**File**: `.gido/muse/skills/llm-provider.md`
- Multi-provider support
- Streaming capabilities
- Context builder pattern

### 3. Code Analyzer Trait (88%)
**File**: `.gido/muse/skills/code-analyzer.md`
- Tree-sitter integration
- Language-specific parsers
- Dependency extraction

---

## Coding Rules Established

1. **G-ERROR-001**: Use Result<T, E> for fallible operations
2. **G-API-001**: Use pub async fn for Axum handlers
3. **G-MOD-001**: Use use crate:: for lib re-exports
4. **G-SER-001**: Use #[derive(...)] for serialization
5. **G-TRAIT-001**: Use traits for pluggable components

---

## Next Steps

1. **Learn More Patterns**: Analyze specific domains (compliance, code_quality)
2. **Generate Suggestions**: Run `/gido:muse:suggest` for proactive hints
3. **Create Hooks**: Add pre-commit validation rules

---

## Command History

```bash
# Generate this analysis
/gido:muse:analyze

# View status
/gido:muse:status

# Generate suggestions
/gido:muse:suggest
```
