# MUSE Memory Summary

**Generated**: 2026-02-15 (Updated)
**Project**: GIDO
**Files Analyzed**: 276 Rust files + 74 React/TypeScript files

---

## Evolution Thresholds (STRICT)

| Criteria | Value | Description |
|----------|-------|-------------|
| **Min Occurrences** | 500+ | 패턴이 500회 이상 반복되어야 진화 가능 |
| **Min Confidence** | 95%+ | 신뢰도 95% 이상만 진화 가능 |

---

## Learning Statistics

| Type | Count | Avg Confidence | Status |
|------|-------|----------------|--------|
| Instincts | 32 | 93% | Active |
| Skills | 1 | 98% | Only 500+ occurrences |
| Rules | 7 | 94% | - |
| Hooks | 1 | 82% | - |

---

## Active Skills (500+ occurrences, 95%+ confidence)

### 1. GIDO Paths Pattern (98%)
**File**: `.gido/muse/skills/muse:skill:gido-paths.md`
- **Occurrences**: 627
- **Pattern**: `use crate::gido_paths::*`
- **Trigger**: lib module imports
- **Action**: Centralized .gido path access

---

## Domains Analyzed

| Domain | Patterns | Evolution Ready |
|--------|----------|-----------------|
| Module Organization | 627 | ✅ (gido-paths) |
| Error Handling | 215 | ❌ (< 500) |
| API Development | 132 | ❌ (< 500) |
| Compliance | 28 | ❌ (< 500) |
| CLI Structure | 14 | ❌ (< 500) |
| Frontend/React | 74 | ❌ (< 500) |

---

## Instincts Summary (32 total)

### High Occurrences (100+)

| ID | Pattern | Occurrences | Confidence |
|----|---------|-------------|------------|
| instinct_003 | crate_reexport | 627 | 98% ✅ |
| instinct_001 | error_result_type | 197 | 95% |
| instinct_002 | async_api_handler | 132 | 92% |

### Medium Occurrences (10-99)

| ID | Pattern | Occurrences | Confidence |
|----|---------|-------------|------------|
| instinct_016 | react_props_interface | 74 | 98% |
| instinct_017 | tailwind_dark_mode | 74 | 97% |
| instinct_004 | derive_macro | 48 | 97% |
| instinct_008 | derive_macro | 48 | 87% |
| instinct_020 | gido_paths_usage | 45 | 99% |
| instinct_009 | compliance_module | 28 | 95% |
| instinct_014 | module_reexport | 22 | 92% |
| instinct_015 | react_query_hook | 21 | 97% |
| instinct_019 | loading_error_state | 18 | 96% |
| instinct_012 | custom_error_enum | 18 | 94% |
| instinct_010 | enum_as_str_method | 35 | 96% |
| instinct_018 | record_variant_mapping | 15 | 95% |
| instinct_013 | clap_subcommand_enum | 14 | 98% |

### Low Occurrences (< 10)

Remaining instincts have < 10 occurrences and are not listed.
See `.gido/muse/instincts.jsonl` for full details.

---

## Deleted Skills (2026-02-15)

Reason: Below evolution thresholds (500+ occurrences, 95%+ confidence)

| Skill | Confidence | Occurrences | Reason |
|-------|------------|-------------|--------|
| api-handler | 92% | 132 | < 95%, < 500 |
| axum-handler | 92% | - | < 95% |
| code-analyzer | 88% | 11 | < 95%, < 500 |
| dead-code-cleanup | 88% | 6 | < 95%, < 500 |
| hooks-config | 90% | 5 | < 95%, < 500 |
| llm-provider | 90% | - | < 95% |
| trait-analyzer | 88% | 11 | < 95%, < 500 |
| agent-persona | 95% | 9 | < 500 |
| cli-command | 98% | 14 | < 500 |
| compliance-checker | 95% | 28 | < 500 |
| react-query-hook | 97% | 21 | < 500 |
| rust-error-handling | 95% | 197 | < 500 |
| template-processing | 95% | 10 | < 500 |

---

## Next Evolution Candidates

To evolve a new skill, the pattern must:
1. Occur 500+ times in codebase
2. Have 95%+ confidence

**Current Progress**:
- `error_result_type`: 197/500 (39%)
- `async_api_handler`: 132/500 (26%)

**Recommendation**: Continue code analysis as project grows to reach thresholds.

---

## Command History

```bash
# Threshold update (2026-02-15)
# Changed: 3-5 instincts → 500+ occurrences
# Changed: 60% confidence → 95% confidence

# Cleanup (2026-02-15)
# Deleted 13 skills below new thresholds
# Kept 1 skill (gido-paths)
```
