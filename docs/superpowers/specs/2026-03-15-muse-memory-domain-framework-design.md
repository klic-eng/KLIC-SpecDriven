# MUSE Memory Domain Framework

**Date**: 2026-03-15
**Status**: Draft
**Author**: AI-assisted design
**Review**: v2 — addressed 3 CRITICAL, 4 HIGH, 3 MEDIUM issues from spec review

## Problem Statement

Two structural issues limit MUSE's utility:

1. **MUSE skills are not executable**: Skills are stored as flat files (`muse:skill:gido-paths.md`) instead of the folder-based structure (`skill-name/SKILL.md`) required by Claude Code's skill discovery. This makes them invisible to the skill system.

2. **Memory is skills-only**: MUSE learns exclusively from code patterns and evolves them into coding skills. Other domains — spec writing patterns, test strategies, review feedback — have no structured learning mechanism.

## Solution: Domain-Based Memory Framework

Restructure MUSE memory into a domain-based architecture where each domain (skills, specs, tests, reviews, etc.) has its own isolated learning pipeline with domain-specific thresholds. Skills that meet promotion criteria are converted to folder-based structure and synced to the plugin path for execution.

## Design Decisions

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Skill promotion model | Hybrid (auto threshold + domain-specific) | Code patterns are frequent (500+), specs are rare (20+) — one threshold doesn't fit all |
| Promoted skill storage | `.gido/muse/domains/{domain}/skills/{name}/SKILL.md` | Keeps MUSE artifacts together within the MUSE directory |
| Plugin integration | Copy sync to plugin paths (FDE 7-location pattern) | Proven pattern, no symlink fragility on WSL |
| Domain data isolation | Subdirectories per domain | Clean separation, each domain has its own instincts/memory/rules |
| Shared data | `shared/` directory for cross-domain data | Context and observations are domain-agnostic |
| Config format | TOML (`config.toml`) | `toml = "0.8"` crate already in Cargo.toml |

## Existing Type Landscape (CRITICAL — must reconcile)

The codebase has **two existing domain enums** that must coexist with the new `MemoryDomain` struct:

| Type | Location | Purpose | Variants |
|------|----------|---------|----------|
| `Domain` enum | `muse/domains.rs:21` | Instinct clustering categories | Testing, CodeStyle, Debugging, Git, Build, Documentation, Security, Performance, ... |
| `InstinctDomain` enum | `muse/types.rs:27` | Instinct categorization (subset) | CodeStyle, Testing, Git, Debugging, FileOrg, Tooling, GidoRules |
| **`MemoryDomain` struct** (NEW) | `muse/types.rs` | Top-level memory domain | "skills", "specs", ... (string-based, extensible) |

**Reconciliation strategy:**
- Rename existing `Domain` enum → `InstinctCategory` (describes *what kind* of code pattern)
- Rename existing `InstinctDomain` enum → merge into `InstinctCategory` (deduplicate)
- New `MemoryDomain` struct → describes *which memory domain* (skills, specs, tests, ...)
- An instinct has both: `memory_domain: "skills"` (where it lives) + `category: InstinctCategory::Security` (what it's about)

**Unified `InstinctCategory` variants** (merge of both enums):

```rust
pub enum InstinctCategory {
    // From Domain enum (domains.rs)
    Testing,
    CodeStyle,
    Debugging,
    Git,
    Build,
    Documentation,
    Security,
    Performance,
    SpecDeficiency,
    // From InstinctDomain enum (types.rs) — additions only
    FileOrg,
    Tooling,
    GidoRules,
    // Catch-all
    Other,
}
```

Also rename `DomainClusterer` → `InstinctClusterer` (with deprecated type alias).

## Directory Structure

### Current (flat, skills-only)

```
.gido/muse/
├── instincts.jsonl          # All domains mixed
├── skills/                  # Flat files, not executable
│   └── muse:skill:*.md
├── rules/
├── memory.md
├── patterns.jsonl
├── proposals.jsonl
├── suggestions.jsonl
├── context.jsonl
├── observations.jsonl
├── errordb.jsonl
├── documents/               # original/ + tokenized/
├── generated/rules/
├── hooks/                   # Empty
├── runtime/suggestions.jsonl
├── templates/skill.md
├── SOUL.md
├── HEARTBEAT.md
└── *.md (analysis reports)
```

### Target (domain-based)

```
.gido/muse/
├── SOUL.md                           # Project identity (unchanged)
├── HEARTBEAT.md                      # Activity log (unchanged)
│
├── domains/
│   ├── skills/                       # Code pattern domain (migrated from root)
│   │   ├── config.toml               # Domain thresholds & promotion config
│   │   ├── instincts.jsonl           # Code pattern instincts
│   │   ├── memory.md                 # Domain learning summary
│   │   ├── patterns.jsonl            # Extracted pattern clusters
│   │   ├── suggestions.jsonl         # Domain-specific suggestions
│   │   ├── proposals.jsonl           # Evolution proposals
│   │   ├── skills/                   # Promoted skills (folder structure)
│   │   │   ├── rust-error-handling/
│   │   │   │   └── SKILL.md
│   │   │   ├── derive-driven-types/
│   │   │   │   └── SKILL.md
│   │   │   ├── dark-mode-styling/
│   │   │   │   └── SKILL.md
│   │   │   └── gido-paths/
│   │   │       └── SKILL.md
│   │   └── rules/
│   │       └── gido-coding.toml
│   │
│   ├── specs/                        # Spec pattern domain (new)
│   │   ├── config.toml
│   │   ├── instincts.jsonl
│   │   ├── memory.md
│   │   ├── patterns.jsonl
│   │   ├── suggestions.jsonl
│   │   ├── proposals.jsonl
│   │   ├── skills/
│   │   └── rules/
│   │
│   └── {domain-name}/               # Future domains (tests, reviews, ...)
│       └── (identical structure)
│
├── shared/                           # Cross-domain data
│   ├── context.jsonl
│   ├── observations.jsonl
│   ├── errordb.jsonl
│   └── documents/
│       ├── original/
│       └── tokenized/
│
├── runtime/                          # Session runtime data (unchanged)
│   └── suggestions.jsonl
│
├── templates/
│   ├── domain/                       # Scaffolding for new domains
│   │   ├── config.toml
│   │   ├── instincts.jsonl
│   │   ├── memory.md
│   │   ├── patterns.jsonl
│   │   ├── suggestions.jsonl
│   │   └── proposals.jsonl
│   └── skill.md                      # Skill generation template
│
└── archive/                          # Analysis reports (moved from root)
    └── *.md
```

## Domain Configuration (config.toml)

Each domain has its own thresholds and promotion rules.

**IMPORTANT**: The `promotion` section uses a logical key (`target_key`), NOT a hardcoded path. The actual path is resolved by `gido_paths.rs` at runtime.

```toml
# domains/skills/config.toml
version = 1

[domain]
name = "skills"
description = "Code pattern learning and skill evolution"

[thresholds]
min_occurrences = 500
min_confidence = 0.95

[promotion]
enabled = true
target_key = "muse-skills"   # Resolved by gido_paths::muse_promotion_target("muse-skills")
sync_on_promote = true
```

```toml
# domains/specs/config.toml
version = 1

[domain]
name = "specs"
description = "Spec writing patterns, quality, and relationship learning"

[thresholds]
min_occurrences = 20
min_confidence = 0.85

[promotion]
enabled = true
target_key = "muse-specs"
sync_on_promote = true
```

Threshold rationale:
- **skills** (code): High frequency domain. A pattern appearing 500+ times across 319 Rust files is genuinely consistent.
- **specs** (specifications): Low frequency domain. Only 10 spec directories exist. A pattern appearing 20+ times is already significant.
- Future domains define their own thresholds based on expected data volume.

## Promotion Pipeline

```
1. Instinct collection (domain-specific)
        ↓
2. Pattern analysis (per-domain instincts.jsonl)
        ↓
3. Threshold check (per-domain config.toml)
        ↓  (thresholds met)
4. Generate SKILL.md in folder structure
   → .gido/muse/domains/{domain}/skills/{name}/SKILL.md
        ↓
5. gido muse promote {domain}:{name}
        ↓  (copy sync — FDE 7-location pattern)
6. Sync to plugin locations (subset of FDE 7-location pattern — skills only, no commands):
   a. .gido/plugins/gido/skills/muse-{domain}/{name}/SKILL.md          (local mirror)
   b. GIDO/marketplace/plugins/gido/skills/muse-{domain}/{name}/SKILL.md  (canonical git)
   c. ~/.claude/plugins/cache/gido-marketplace/gido/0.3.0/skills/muse-{domain}/{name}/SKILL.md  (plugin cache skills)
   d. ~/.claude/plugins/cache/gido-marketplace/gido/0.3.0/.claude-plugin/skills/muse-{domain}/{name}/SKILL.md  (plugin cache .claude-plugin)
        ↓  (Claude Code restart)
7. Discoverable as gido:muse-{domain}:{name}
```

### SKILL.md Format (promoted)

```markdown
---
name: muse-skills:rust-error-handling
description: Result<T,E> error handling + custom error enum patterns
type: muse-generated
memory_domain: skills
confidence: 95
occurrences: 896
source_instincts:
  - instinct_001
  - instinct_012
created_at: 2026-03-15
promoted_at: 2026-03-15
---

# Rust Error Handling

## When to Use
...

## Patterns
...

## Rules
...
```

**Naming convention**: `name: muse-{domain}:{skill-name}` → invoked as `gido:muse-{domain}:{skill-name}`.
This follows the nested skill naming rule from MEMORY.md: nested `name: fde:brainstorm` → `gido:fde:brainstorm`.

The `type: muse-generated` field distinguishes auto-generated skills from hand-written ones.

## Specs-Memory: Learning Targets

The specs domain learns three categories of patterns:

### Writing Patterns
- EARS WHEN/THEN structure preferences
- Requirement density per tier (MVP vs Core vs Product)
- Naming conventions for requirement IDs
- Template variable usage patterns

**Instinct example:**
```json
{
  "id": "spec_instinct_001",
  "pattern": "ears_when_then",
  "trigger": "requirement_definition",
  "action": "WHEN <condition>, system MUST <action>",
  "confidence": 0.92,
  "occurrences": 45,
  "memory_domain": "specs",
  "category": "CodeStyle"
}
```

### Relationship Knowledge
- Spec-to-spec dependencies (A depends on B)
- Spec-to-code mappings (requirement ID to implementation function)
- Cross-spec pattern reuse (auth patterns appearing across multiple specs)

**Instinct example:**
```json
{
  "id": "spec_instinct_002",
  "pattern": "security_category_required",
  "trigger": "spec_creation",
  "action": "Always include G-SER security category in new specs",
  "confidence": 0.88,
  "occurrences": 8,
  "memory_domain": "specs",
  "category": "Security"
}
```

### Quality Patterns
- Common validation failures (missing security category, MVP scope creep)
- Review feedback patterns (recurring reviewer comments)
- Pre-emptive warnings based on learned failure modes

**Instinct example:**
```json
{
  "id": "spec_instinct_003",
  "pattern": "mvp_scope_creep",
  "trigger": "spec_with_tier_mvp",
  "action": "Warn if MVP spec references Product/RFP tier requirements",
  "confidence": 0.85,
  "occurrences": 12,
  "memory_domain": "specs",
  "category": "GidoRules"
}
```

## CLI Changes

### New Commands

```bash
# Domain management
gido muse domain list                         # List registered domains
gido muse domain create <name>                # Create new domain (scaffold from template)
gido muse domain status <name>                # Domain-specific status & stats

# Promotion
gido muse promote <domain>:<skill-name>       # Promote skill → plugin path (copy sync)
gido muse demote <domain>:<skill-name>        # Remove from plugin path

# Migration
gido muse migrate                             # One-time migration to domain structure
```

### Modified Commands (--memory-domain flag)

The flag is named `--memory-domain` (not `--domain`) to avoid collision with the existing `--domain` flag on `Evolve` which filters by `InstinctCategory` values.

```bash
gido muse analyze --memory-domain specs       # Analyze specs memory domain only
gido muse suggest --memory-domain specs       # Suggest for specs memory domain
gido muse status --memory-domain specs        # Status for specs memory domain
gido muse list --memory-domain skills         # List skills memory domain files
```

Without `--memory-domain`, commands operate on all domains (backward compatible).

The existing `--domain` flag on `gido muse evolve` continues to filter by `InstinctCategory` (Testing, CodeStyle, etc.) — no breaking change.

## Rust Module Changes

### Modified Modules

| Module | Change | Scope |
|--------|--------|-------|
| `muse/types.rs` | Add `MemoryDomain` struct, `DomainConfig` type; merge `InstinctDomain` into `Domain` as `InstinctCategory` | Medium |
| `muse/domains.rs` | Rename `Domain` → `InstinctCategory`, `DomainClusterer` → `InstinctClusterer`; add deprecated type aliases; replace hardcoded `evolution_thresholds` with per-domain config loading; update all `Domain::*` references in match arms | Medium |
| `muse/storage.rs` | Domain-aware path resolution (`domains/{name}/`) | Medium |
| `muse/generators/skill.rs` | Output folder-based `SKILL.md` instead of flat file | Small |
| `muse/evolve.rs` | Load domain-specific thresholds from `config.toml` instead of `evolution_thresholds` constants; rename all `Domain::*` references to `InstinctCategory::*`; update `EvolutionProposal.domain` field type | Medium |
| `muse/instincts.rs` | Domain-filtered instinct loading/saving; add `memory_domain` field | Medium |
| `commands/muse/mod.rs` | Add `domain` subcommand group, `--memory-domain` flag | Medium |
| `gido_paths.rs` | Add `muse_domain_dir(name)`, `muse_shared_dir()`, `muse_promotion_target(key)` functions | Small |

### New Module

| Module | Purpose |
|--------|---------|
| `muse/memory_domain.rs` | MemoryDomain CRUD, config.toml parsing, migration logic, promotion/sync |

Note: Named `memory_domain.rs` (not `domain_manager.rs`) to avoid confusion with the existing `domains.rs` which handles instinct clustering.

### Key Type Additions

```rust
// muse/types.rs

/// Top-level memory domain (skills, specs, tests, ...)
/// NOT to be confused with InstinctCategory (Testing, CodeStyle, Security, ...)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryDomain {
    pub name: String,
    pub description: String,
    pub config: DomainConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainConfig {
    pub version: u32,
    pub thresholds: Thresholds,
    pub promotion: PromotionConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thresholds {
    pub min_occurrences: u32,
    pub min_confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromotionConfig {
    pub enabled: bool,
    pub target_key: String,       // Logical key, resolved by gido_paths
    pub sync_on_promote: bool,
}
```

### Renamed Types (backward compatibility)

```rust
// muse/domains.rs — rename Domain → InstinctCategory
// Keep a type alias for backward compatibility during migration

/// Instinct classification category (was: Domain)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InstinctCategory {
    Testing,
    CodeStyle,
    Debugging,
    Git,
    Build,
    Documentation,
    Security,
    Performance,
    // ... existing variants
}

/// Backward-compatible alias (deprecated)
#[deprecated(note = "Use InstinctCategory instead")]
pub type Domain = InstinctCategory;
```

```rust
// muse/types.rs — remove InstinctDomain, use InstinctCategory
// InstinctDomain variants are a subset of Domain/InstinctCategory
// After rename, delete InstinctDomain entirely
```

### Path Resolution

```rust
// gido_paths.rs

pub fn muse_domains_dir() -> PathBuf {
    muse_dir().join("domains")
}

pub fn muse_domain_dir(name: &str) -> PathBuf {
    muse_domains_dir().join(name)
}

pub fn muse_shared_dir() -> PathBuf {
    muse_dir().join("shared")
}

/// Resolve promotion target path from logical key
/// e.g., "muse-skills" → plugins_dir().join("gido/skills/muse-skills")
pub fn muse_promotion_target(key: &str) -> PathBuf {
    plugins_dir().join("gido").join("skills").join(key)
}
```

## Migration Plan

### Strategy: Copy-then-delete

1. **Backup**: Copy entire `.gido/muse/` to `.gido/muse.bak/` before migration
2. **Create**: Build new directory structure under `.gido/muse/domains/` and `.gido/muse/shared/`
3. **Copy**: Copy files to new locations
4. **Verify**: Check all files exist at destinations with matching checksums
5. **Clean**: Remove old files from root (keep backup until next `gido muse` confirms success)

### File Mapping

| Source | Destination | Notes |
|--------|------------|-------|
| `instincts.jsonl` | `domains/skills/instincts.jsonl` | |
| `skills/muse:skill:*.md` | `domains/skills/skills/*/SKILL.md` | Folder conversion + name field update |
| `rules/` | `domains/skills/rules/` | |
| `memory.md` | `domains/skills/memory.md` | |
| `patterns.jsonl` | `domains/skills/patterns.jsonl` | |
| `suggestions.jsonl` | `domains/skills/suggestions.jsonl` | |
| `proposals.jsonl` | `domains/skills/proposals.jsonl` | |
| `context.jsonl` | `shared/context.jsonl` | |
| `observations.jsonl` | `shared/observations.jsonl` | |
| `errordb.jsonl` | `shared/errordb.jsonl` | |
| `documents/` | `shared/documents/` | |
| `generated/rules/` | `domains/skills/rules/` | Merge into domain rules dir |
| `runtime/` | `runtime/` (unchanged) | |
| `templates/skill.md` | `templates/skill.md` (unchanged) | |
| `hooks/` | (removed — empty) | |
| `SOUL.md` | Root (unchanged) | |
| `HEARTBEAT.md` | Root (unchanged) | |
| `*.md` (analysis reports) | `archive/` | |

Skill file conversion example:
- `muse:skill:rust-error-handling.md` → `domains/skills/skills/rust-error-handling/SKILL.md`
- `name` field updated: `rust-error-handling` → `muse-skills:rust-error-handling`
- Add `memory_domain: skills` field

### Instinct Record Migration

Existing `instincts.jsonl` records have a `"domain"` field (e.g., `"domain": "error_handling"`). This must be transformed:

```json
// BEFORE
{"id": "instinct_001", "domain": "error_handling", ...}

// AFTER
{"id": "instinct_001", "memory_domain": "skills", "category": "debugging", ...}
```

- `"domain"` → renamed to `"category"` (maps to `InstinctCategory` string)
- `"memory_domain": "skills"` → added (all existing instincts belong to skills domain)
- Category mapping: `"error_handling"` → `"debugging"`, `"api"` → `"code-style"`, `"frontend"` → `"code-style"`, etc.

Migration is triggered by `gido muse migrate` or automatically on first `gido muse` command after update (with user confirmation prompt).

## Testing Strategy

| Test Type | Coverage |
|-----------|----------|
| Unit: `memory_domain.rs` | MemoryDomain CRUD, config.toml parsing, threshold checks |
| Unit: `storage.rs` | Domain-aware path resolution |
| Unit: `generators/skill.rs` | Folder-based SKILL.md generation |
| Unit: `domains.rs` | InstinctCategory rename backward compatibility |
| Integration: migration | Flat → domain structure conversion, backup/verify/clean |
| Integration: promotion | Skill promotion + 7-location plugin sync + discovery |
| E2E: full cycle | `domain create` → instinct add → threshold met → promote → callable |

## Success Criteria

1. Existing 4 MUSE skills are migrated to folder structure and callable via `gido:muse-skills:*`
2. `gido muse domain create specs` scaffolds a working specs domain
3. Specs-domain instincts can be manually collected and stored in `domains/specs/instincts.jsonl`
4. Promoted specs skills appear in Claude Code skill list after restart
5. `gido muse domain list` shows all registered domains with stats
6. Migration is backward-compatible — no data loss from existing MUSE files (backup preserved)
7. Existing `Domain` enum renamed to `InstinctCategory` with deprecated type alias

## Out of Scope

- Automatic spec pattern collection from `gido check spec` / `gido spec validate` (requires spec command integration — future work)
- Cross-domain pattern correlation (e.g., "specs with X pattern tend to produce code with Y pattern")
- Real-time promotion (requires Claude Code hot-reload, not currently supported)
- Web dashboard integration for domain management
- Automatic demotion when confidence drops below threshold (manual `demote` only)
