# MUSE Memory Domain Framework

**Date**: 2026-03-15
**Status**: Draft
**Author**: AI-assisted design
**Review**: v3 — addressed 3 LOGICAL FLAW, 4 INCONSISTENCY from architect + context7 review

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
| Plugin integration | Copy sync to 2 plugin paths (local mirror + cache) | Proven pattern, no symlink fragility on WSL. Excludes `GIDO/marketplace/` — auto-generated content must not pollute canonical git source |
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

**Unified `InstinctCategory` variants** (merge of both enums + new variants for existing data):

```rust
pub enum InstinctCategory {
    // From Domain enum (domains.rs) — existing
    Testing,
    CodeStyle,
    Debugging,
    Git,
    Build,
    Documentation,
    Security,
    Performance,
    SpecDeficiency,
    // From InstinctDomain enum (types.rs) — additions
    FileOrg,
    Tooling,
    GidoRules,
    // NEW — derived from actual instincts.jsonl domain strings
    Architecture,      // "architecture", "module_organization"
    Frontend,          // "frontend"
    Serialization,     // "serialization"
    Api,               // "api"
    Llm,               // "llm"
    Compliance,        // "compliance"
    DevOps,            // "devops"
    TemplateDesign,    // "template_design", "template_processing"
    AgentDesign,       // "agent_design"
    Learning,          // "learning", "muse"
    StringHandling,    // "string_handling"
    Hooks,             // "hooks"
    Refactoring,       // "refactoring"
    // Catch-all
    Other,
}
```

**Complete domain string → InstinctCategory mapping** (from actual `instincts.jsonl`):

| `"domain"` string in JSONL | `InstinctCategory` variant |
|----------------------------|---------------------------|
| `"error_handling"` | `Debugging` |
| `"api"` | `Api` |
| `"module_organization"` | `Architecture` |
| `"serialization"` | `Serialization` |
| `"code_analysis"` | `Tooling` |
| `"architecture"` | `Architecture` |
| `"llm"` | `Llm` |
| `"compliance"` | `Compliance` |
| `"coding_style"` | `CodeStyle` |
| `"hooks"` | `Hooks` |
| `"refactoring"` | `Refactoring` |
| `"devops"` | `DevOps` |
| `"agent_design"` | `AgentDesign` |
| `"string_handling"` | `StringHandling` |
| `"template_processing"` | `TemplateDesign` |
| `"template_design"` | `TemplateDesign` |
| `"frontend"` | `Frontend` |
| `"muse"` | `Learning` |
| `"learning"` | `Learning` |
| `"cli"` | `Build` |

Also rename `DomainClusterer` → `InstinctClusterer` (with deprecated type alias).

**WARNING — Other `Domain` types in codebase**: `reverse::types::Domain` (Auth, Api, Data, Ui, Business) and `commands::domain::types::Domain` are **unrelated** types in different modules. When renaming `muse::domains::Domain`, do NOT search-and-replace globally. Only modify within `muse/` module scope.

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
        ↓  (copy sync — 2 targets only, NOT canonical git source)
6. Sync to plugin locations:
   a. .gido/plugins/gido/skills/muse-{domain}/{name}/SKILL.md
      → resolved by: gido_paths::plugins_dir().join("gido/skills/muse-{domain}/{name}")
   b. ~/.claude/plugins/cache/gido-marketplace/gido/0.3.0/skills/muse-{domain}/{name}/SKILL.md
      → resolved by: home_dir().join(".claude/plugins/cache/gido-marketplace/gido/0.3.0/skills/muse-{domain}/{name}")

   NOTE: GIDO/marketplace/ is EXCLUDED — auto-generated MUSE skills must NOT
   pollute the canonical git source for hand-written plugin code.
   The .claude-plugin/skills/ cache is automatically populated from (a) on plugin reload.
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
| `muse/domains.rs` | Rename `Domain` → `InstinctCategory`, `DomainClusterer` → `InstinctClusterer`; add deprecated type aliases; replace hardcoded `evolution_thresholds` with per-domain config loading; update all `Domain::*` references in match arms; **expand `parse_domain()` from 9 → 25 string matches** to cover all JSONL domain strings (see mapping table above) | Large |
| `muse/storage.rs` | Domain-aware path resolution (`domains/{name}/`) | Medium |
| `muse/generators/skill.rs` | Output folder-based `SKILL.md` with YAML frontmatter (name, type, memory_domain, confidence, occurrences, source_instincts, created_at, promoted_at); requires new inputs (instinct data, domain info); `generate_skill_template()` output format change from plain markdown to frontmatter+markdown | Medium |
| `muse/evolve.rs` | Load domain-specific thresholds from `config.toml` instead of `evolution_thresholds` constants; rename all `Domain::*` references to `InstinctCategory::*`; update `EvolutionProposal.domain` field type; **expand `EvolutionProposal::new()` match from 10 → 25 arms** (all `InstinctCategory` variants); fix `status.rs:evolve()` domain filter from 3 → 25 arms (pre-existing bug: only `testing`, `code-style`, `debugging` handled) | Large |
| `muse/instincts.rs` | Domain-filtered instinct loading/saving; add `memory_domain` field with `#[serde(default)]`; add `#[serde(alias = "domain")]` on `category` field; use `gido_paths::muse_instincts_file()` dual-path fallback; **add `list_all_for_domain(domain: &str)` method** that loads from `domains/{domain}/instincts.jsonl`; refactor existing `list_all()` to iterate all domain directories + legacy root fallback | Large |
| `commands/muse/mod.rs` | Add `domain` subcommand group, `--memory-domain` flag | Medium |
| `gido_paths.rs` | Add `muse_domain_dir(name)`, `muse_shared_dir()`, `muse_promotion_target_local(key)`, `muse_promotion_target_cache(key)`, `muse_instincts_file(domain)` (dual-path fallback); **verify usage of `muse_identity_dir()`, `muse_memory_dir()`, `muse_learning_dir()` via grep before removing** — only delete if truly unused | Medium |

### New Module

| Module | Purpose |
|--------|---------|
| `muse/memory_domain.rs` | MemoryDomain CRUD, config.toml parsing, migration logic, promotion/sync |

Note: Named `memory_domain.rs` (not `domain_manager.rs`) to avoid confusion with the existing `domains.rs` which handles instinct clustering.

### Key Type Additions

```rust
// muse/types.rs

/// TOML config file structure — maps 1:1 to config.toml sections
/// Used for deserialization with toml::from_str()
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainConfigFile {
    pub version: u32,                    // top-level key
    pub domain: DomainInfo,              // [domain] section
    pub thresholds: Thresholds,          // [thresholds] section
    pub promotion: PromotionConfig,      // [promotion] section
}

/// [domain] section in config.toml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainInfo {
    pub name: String,
    pub description: String,
}

/// [thresholds] section in config.toml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thresholds {
    pub min_occurrences: usize,
    pub min_confidence: f64,
}

/// [promotion] section in config.toml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromotionConfig {
    pub enabled: bool,
    pub target_key: String,       // Logical key, resolved by gido_paths
    pub sync_on_promote: bool,
}

/// Runtime memory domain (constructed from DomainConfigFile + path)
/// NOT to be confused with InstinctCategory (Testing, CodeStyle, Security, ...)
pub struct MemoryDomain {
    pub name: String,
    pub description: String,
    pub path: PathBuf,                    // .gido/muse/domains/{name}/
    pub thresholds: Thresholds,
    pub promotion: PromotionConfig,
}
```

### Renamed Types (backward compatibility)

```rust
// muse/domains.rs — rename Domain → InstinctCategory
// Keep a type alias for backward compatibility during migration

/// Instinct classification category (was: Domain)
/// See "Unified InstinctCategory variants" section for complete list
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InstinctCategory {
    Testing, CodeStyle, Debugging, Git, Build, Documentation,
    Security, Performance, SpecDeficiency,
    FileOrg, Tooling, GidoRules,              // from InstinctDomain
    Architecture, Frontend, Serialization,     // NEW from instincts.jsonl
    Api, Llm, Compliance, DevOps,
    TemplateDesign, AgentDesign, Learning,
    StringHandling, Hooks, Refactoring,
    Other,
}

/// Backward-compatible alias (deprecated)
#[deprecated(note = "Use InstinctCategory instead")]
pub type Domain = InstinctCategory;
```

```rust
// muse/types.rs — deprecate InstinctDomain, alias to InstinctCategory
// InstinctDomain variants are a subset of InstinctCategory
// Keep deprecated alias since it is re-exported in muse/mod.rs (pub use types::InstinctDomain)

#[deprecated(note = "Use InstinctCategory instead")]
pub type InstinctDomain = InstinctCategory;

// Update muse/mod.rs re-export:
// pub use types::{InstinctDomain, Observation, Pattern};
// → pub use types::{Observation, Pattern};
// → pub use domains::InstinctCategory;
// → #[allow(deprecated)] pub use types::InstinctDomain;  // keep for backward compat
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

/// Resolve promotion target — local mirror
/// e.g., "muse-skills" → plugins_dir().join("gido/skills/muse-skills")
pub fn muse_promotion_target_local(key: &str) -> PathBuf {
    plugins_dir().join("gido").join("skills").join(key)
}

/// Resolve promotion target — Claude Code plugin cache
/// e.g., "muse-skills" → ~/.claude/plugins/cache/gido-marketplace/gido/0.3.0/skills/muse-skills
pub fn muse_promotion_target_cache(key: &str) -> Option<PathBuf> {
    dirs::home_dir().map(|h| {
        h.join(".claude/plugins/cache/gido-marketplace/gido/0.3.0/skills").join(key)
    })
}

/// Dual-path instinct file resolution (migration safety)
/// Checks new path first, falls back to legacy path
pub fn muse_instincts_file(memory_domain: &str) -> PathBuf {
    let new_path = muse_domain_dir(memory_domain).join("instincts.jsonl");
    if new_path.exists() {
        return new_path;
    }
    // Fallback: legacy root-level file (pre-migration)
    let legacy = muse_dir().join("instincts.jsonl");
    if legacy.exists() {
        return legacy;
    }
    new_path // default to new path (will be created)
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
- See "Complete domain string → InstinctCategory mapping" table above for full mapping

**IMPORTANT — Serde backward compatibility**: The `Instinct` struct's `domain` field is a plain `String`.
When renaming to `category`, use `#[serde(alias = "domain")]` so both old and new field names deserialize correctly.
This ensures the binary works **before and after** migration:

```rust
pub struct Instinct {
    pub id: String,
    #[serde(alias = "domain")]           // accepts both "domain" and "category"
    pub category: String,
    #[serde(default = "default_memory_domain")]
    pub memory_domain: String,           // defaults to "skills" if missing
    // ...
}

fn default_memory_domain() -> String {
    "skills".to_string()
}
```

Migration is triggered by `gido muse migrate` or automatically on first `gido muse` command after update (with user confirmation prompt).

## Testing Strategy

| Test Type | Coverage |
|-----------|----------|
| Unit: `memory_domain.rs` | MemoryDomain CRUD, config.toml parsing, threshold checks |
| Unit: `storage.rs` | Domain-aware path resolution |
| Unit: `generators/skill.rs` | Folder-based SKILL.md generation |
| Unit: `domains.rs` | InstinctCategory rename backward compatibility |
| Integration: migration | Flat → domain structure conversion, backup/verify/clean |
| Unit: `instincts.rs` | `serde(alias = "domain")` backward compat, `default` memory_domain |
| Unit: `gido_paths.rs` | Dual-path fallback (new path → legacy path → default) |
| Integration: promotion | Skill promotion + 2-location plugin sync + discovery |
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
