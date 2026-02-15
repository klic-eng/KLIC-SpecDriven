# MUSE Memory Summary

**Generated**: 2026-02-14 (Updated from 2026-02-10)
**Project**: GIDO
**Files Analyzed**: 276 Rust files + 74 React/TypeScript files

---

## Learning Statistics

| Type | Count | Avg Confidence | Delta |
|------|-------|----------------|-------|
| Instincts | 28 | 92% | +4 new (HADA personas, dead code cleanup) |
| Skills | 13 | 92% | +2 new (agent-persona, dead-code-cleanup) |
| Rules | 7 | 94% | - |
| Hooks | 1 | 82% | - |

---

## Domains Analyzed

| Domain | Patterns | Status |
|--------|----------|--------|
| **Error Handling** | Result<T,E> + Custom Error Enums (215 occ.) | ✅ Learned |
| **API Development** | Async Axum handlers (132 occ.) | ✅ Learned |
| **Module Organization** | use crate:: + pub use reexports (649 occ.) | ✅ Learned |
| **Serialization** | Derive macros (48 occ.) | ✅ Learned |
| **Code Analysis** | Trait-based analyzers (11 occ.) | ✅ Learned |
| **LLM Integration** | Provider trait (5 providers) | ✅ Learned |
| **Compliance** | K-LAW module pattern (28 occ.) | ✅ NEW |
| **CLI Structure** | Clap Subcommand enums (14 occ.) | ✅ NEW |
| **Frontend/React** | React Query + TypeScript patterns (74 components) | ✅ NEW |
| **Styling** | Tailwind + clsx + dark mode (74 files) | ✅ NEW |

---

## Top Skills Extracted

### 1. API Handler Pattern (92%)
**File**: `.gido/muse/skills/muse:skill:api-handler.md`
- Axum async handlers
- Consistent error responses
- JSON request/response

### 2. LLM Provider Abstraction (90%)
**File**: `.gido/muse/skills/muse:skill:llm-provider.md`
- Multi-provider support
- Streaming capabilities
- Context builder pattern

### 3. Code Analyzer Trait (88%)
**File**: `.gido/muse/skills/muse:skill:code-analyzer.md`
- Tree-sitter integration
- Language-specific parsers
- Dependency extraction

### 4. Compliance Checker Pattern (95%) **NEW**
**File**: `.gido/muse/skills/muse:skill:compliance-checker.md`
- K-LAW module structure
- Enum + check function + Display
- Finding/Category/Severity hierarchy

### 5. React Query Hook Pattern (97%) **NEW**
**File**: `.gido/muse/skills/muse:skill:react-query-hook.md`
- fetchApi<T> generic wrapper
- useQuery/useMutation hooks
- Cache invalidation strategy

### 6. CLI Command Pattern (98%) **NEW**
**File**: `.gido/muse/skills/muse:skill:cli-command.md`
- Clap Subcommand derive macro
- Action enum with arg attributes
- Korean doc comments convention

---

## Coding Rules Established

1. **G-ERROR-001**: Use Result<T, E> for fallible operations
2. **G-API-001**: Use pub async fn for Axum handlers
3. **G-MOD-001**: Use use crate:: for lib re-exports
4. **G-SER-001**: Use #[derive(...)] for serialization
5. **G-TRAIT-001**: Use traits for pluggable components

---

## New Instincts (2026-02-14)

| ID | Pattern | Confidence | Domain |
|----|---------|------------|--------|
| instinct_009 | Compliance module structure | 95% | compliance |
| instinct_010 | as_str() method on enums | 96% | coding_style |
| instinct_011 | Builder pattern for config | 90% | architecture |
| instinct_012 | Custom error enum pattern | 94% | error_handling |
| instinct_013 | Clap Subcommand enum | 98% | cli |
| instinct_014 | Module re-export pattern | 92% | module_organization |
| instinct_015 | React Query hook wrapper | 97% | frontend |
| instinct_016 | Props interface + destructuring | 98% | frontend |
| instinct_017 | Tailwind dark mode with clsx | 97% | frontend |
| instinct_018 | Record<Variant, string> mapping | 95% | frontend |
| instinct_019 | Loading/Error state pattern | 96% | frontend |
| instinct_020 | gido_paths module usage | 99% | architecture |

---

## Learning Opportunities

### High Priority
- **Frontend Testing**: No test patterns detected in web/ - add Vitest/Playwright patterns
- **Integration Testing**: Limited test coverage for compliance modules
- **E2E Flow**: No end-to-end testing skill yet

### Medium Priority
- **Performance Pattern**: No caching/memoization instincts yet for React
- **Form Validation Skill**: Client-side validation patterns could be extracted
- **CI/CD Hook**: Pre-commit quality gate patterns

---

## Next Steps

1. **Add Tests**: Run `/gido:muse:suggest --domain testing` for test pattern suggestions
2. **Frontend Skills**: Extract form handling and modal patterns as skills
3. **Create Hooks**: Add pre-commit compliance validation hooks
4. **Weekly Learn**: Run `gido analyze muse learn --confidence 0.8` weekly

---

## Hooks Unification Instincts (2026-02-14)

| ID | Pattern | Confidence | Domain |
|----|---------|------------|--------|
| instinct_021 | Round-trip safe config parsing | 90% | serialization |
| instinct_022 | Symlink over fs::write for hooks | 90% | hooks |
| instinct_023 | Dead code absorption with rename | 85% | refactoring |
| instinct_024 | WSL script compatibility | 95% | devops |

## MUSE Suggest Results (2026-02-14)

### Generated Skills
| Skill | Confidence | Source |
|-------|-----------|--------|
| muse:skill:rust-error-handling | 95% | instinct_001,004 |
| muse:skill:axum-handler | 92% | instinct_002,008 |
| muse:skill:gido-paths | 98% | instinct_003,020 |
| muse:skill:hooks-config | 90% | hooks unification |
| muse:skill:trait-analyzer | 88% | instinct_005,006,007 |

### Generated Rules
| Rule | Confidence | Source |
|------|-----------|--------|
| K-PATH-001 | 98% | instinct_003 |
| K-HOOK-001 | 90% | hooks unification |

### Generated Hook
| Hook | Confidence | Status |
|------|-----------|--------|
| post-edit:rustfmt | 82% | disabled (review needed) |

### Cleanup
- suggestions.jsonl: 30 duplicates removed, replaced with 8 clean entries

---

## HADA Persona Instincts (2026-02-15)

| ID | Pattern | Confidence | Domain |
|----|---------|------------|--------|
| instinct_025 | Agent persona frontmatter pattern | 95% | agent_design |
| instinct_026 | Thinker tier pipeline metadata | 92% | agent_design |
| instinct_027 | Lib/bin dead_code suppression | 88% | refactoring |
| instinct_028 | Debug format as Display fallback | 85% | coding_style |

## MUSE Suggest Results (2026-02-15)

### Generated Skills
| Skill | Confidence | Source |
|-------|-----------|--------|
| muse:skill:agent-persona | 95% | instinct_025,026 (9 agent docs) |
| muse:skill:dead-code-cleanup | 88% | instinct_027,028 (pii_filter cleanup) |

---

## Command History

```bash
# Initial analysis (2026-02-10)
/gido:muse:analyze

# Updated analysis (2026-02-14)
/gido:muse:analyze  # +12 instincts, +3 skills, frontend domain added

# Suggest (2026-02-14)
/gido:muse:suggest  # +5 skills, +2 rules, +1 hook, cleaned 30 duplicate suggestions

# Suggest (2026-02-15)
/gido:muse:suggest  # +4 instincts, +2 skills (agent-persona, dead-code-cleanup)
```
