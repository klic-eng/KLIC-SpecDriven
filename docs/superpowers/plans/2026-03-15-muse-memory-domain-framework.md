# MUSE Memory Domain Framework Implementation Plan

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Restructure MUSE from flat/skills-only memory into a domain-based architecture with folder-based skill promotion.

**Architecture:** Add `MemoryDomain` concept on top of existing MUSE. Rename `Domain` → `InstinctCategory` (25 variants). Domain-specific `config.toml` drives thresholds. Promoted skills use `dir/SKILL.md` structure and copy-sync to plugin paths. Dual-path fallback ensures migration safety.

**Tech Stack:** Rust + toml crate (already in Cargo.toml) + serde (alias/default) + existing MUSE infrastructure

**Spec:** `docs/superpowers/specs/2026-03-15-muse-memory-domain-framework-design.md`

---

## Chunk 1: Type System Foundation

### Task 1: Add new types to `muse/types.rs`

**Files:**
- Modify: `GIDO/src/muse/types.rs`
- Test: `GIDO/tests/muse_types_test.rs`

- [ ] **Step 1: Write failing test for DomainConfigFile deserialization**

```rust
// GIDO/tests/muse_types_test.rs — append
#[test]
fn test_domain_config_file_from_toml() {
    let toml_str = r#"
version = 1

[domain]
name = "skills"
description = "Code pattern learning"

[thresholds]
min_occurrences = 500
min_confidence = 0.95

[promotion]
enabled = true
target_key = "muse-skills"
sync_on_promote = true
"#;
    let config: gido::muse::types::DomainConfigFile = toml::from_str(toml_str).unwrap();
    assert_eq!(config.version, 1);
    assert_eq!(config.domain.name, "skills");
    assert_eq!(config.thresholds.min_occurrences, 500);
    assert_eq!(config.promotion.target_key, "muse-skills");
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd GIDO && cargo test test_domain_config_file_from_toml -- --nocapture`
Expected: FAIL — `DomainConfigFile` not found

- [ ] **Step 3: Implement types in `types.rs`**

Add at end of `GIDO/src/muse/types.rs` (before the comment about tests):

```rust
use std::path::PathBuf;

/// TOML config file structure — maps 1:1 to config.toml sections
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainConfigFile {
    pub version: u32,
    pub domain: DomainInfo,
    pub thresholds: Thresholds,
    pub promotion: PromotionConfig,
}

/// [domain] section in config.toml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainInfo {
    pub name: String,
    pub description: String,
}

/// [thresholds] section in config.toml
/// NOTE: min_occurrences is usize to match Instinct.occurrences type (usize)
/// and avoid type mismatch in comparison operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thresholds {
    pub min_occurrences: usize,
    pub min_confidence: f64,
}

/// [promotion] section in config.toml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromotionConfig {
    pub enabled: bool,
    pub target_key: String,
    pub sync_on_promote: bool,
}

/// Runtime memory domain (constructed from DomainConfigFile + path)
/// NOT to be confused with InstinctCategory (Testing, CodeStyle, Security, ...)
#[derive(Debug, Clone)]
pub struct MemoryDomain {
    pub name: String,
    pub description: String,
    pub path: PathBuf,
    pub thresholds: Thresholds,
    pub promotion: PromotionConfig,
}
```

Update `muse/mod.rs` re-exports — add:
```rust
pub use types::{DomainConfigFile, DomainInfo, Thresholds, PromotionConfig, MemoryDomain};
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cd GIDO && cargo test test_domain_config_file_from_toml -- --nocapture`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
cd GIDO && git add src/muse/types.rs src/muse/mod.rs tests/muse_types_test.rs
git commit -m "feat(muse): add MemoryDomain and DomainConfigFile types"
```

---

### Task 2: Add path functions to `gido_paths.rs`

**Files:**
- Modify: `GIDO/src/gido_paths.rs`
- Test: `GIDO/tests/gido_paths_test.rs` (or inline)

- [ ] **Step 1: Write failing test for new path functions**

```rust
// GIDO/tests/gido_paths_test.rs — append
#[test]
fn test_muse_domain_paths() {
    let domains_dir = gido::gido_paths::muse_domains_dir();
    assert!(domains_dir.ends_with("muse/domains"));

    let skills_dir = gido::gido_paths::muse_domain_dir("skills");
    assert!(skills_dir.ends_with("muse/domains/skills"));

    let shared_dir = gido::gido_paths::muse_shared_dir();
    assert!(shared_dir.ends_with("muse/shared"));
}

#[test]
fn test_muse_promotion_target_local() {
    let target = gido::gido_paths::muse_promotion_target_local("muse-skills");
    assert!(target.to_string_lossy().contains("plugins/gido/skills/muse-skills"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd GIDO && cargo test test_muse_domain_paths -- --nocapture`
Expected: FAIL — functions not found

- [ ] **Step 3: Add functions to `gido_paths.rs`**

Add after existing `muse_corrections_jsonl()` function (around line 357):

```rust
// === Memory Domain paths ===

pub fn muse_domains_dir() -> PathBuf {
    muse_dir().join("domains")
}

pub fn muse_domain_dir(name: &str) -> PathBuf {
    muse_domains_dir().join(name)
}

pub fn muse_shared_dir() -> PathBuf {
    muse_dir().join("shared")
}

/// Resolve promotion target — local plugin mirror
pub fn muse_promotion_target_local(key: &str) -> PathBuf {
    plugins_dir().join("gido").join("skills").join(key)
}

/// Resolve promotion target — Claude Code plugin cache
pub fn muse_promotion_target_cache(key: &str) -> Option<PathBuf> {
    dirs::home_dir().map(|h| {
        h.join(".claude/plugins/cache/gido-marketplace/gido/0.3.0/skills").join(key)
    })
}

/// Dual-path instinct file resolution (migration safety)
pub fn muse_instincts_file(memory_domain: &str) -> PathBuf {
    let new_path = muse_domain_dir(memory_domain).join("instincts.jsonl");
    if new_path.exists() {
        return new_path;
    }
    let legacy = muse_dir().join("instincts.jsonl");
    if legacy.exists() {
        return legacy;
    }
    new_path
}
```

Also export these from `lib.rs` if `gido_paths` is already exported (it is).

- [ ] **Step 4: Run test to verify it passes**

Run: `cd GIDO && cargo test test_muse_domain_paths -- --nocapture`
Expected: PASS

- [ ] **Step 5: Verify `muse_identity_dir` etc. are unused, then remove**

Run: `cd GIDO && grep -rn "muse_identity_dir\|muse_memory_dir\|muse_learning_dir" src/ tests/ --include="*.rs" | grep -v "gido_paths.rs"`

If no results: remove `muse_identity_dir()`, `muse_memory_dir()`, `muse_learning_dir()` from `gido_paths.rs`.
If results found: keep them, add `#[deprecated]` annotation.

- [ ] **Step 6: Run full test suite**

Run: `cd GIDO && cargo test`
Expected: All existing tests pass

- [ ] **Step 7: Commit**

```bash
cd GIDO && git add src/gido_paths.rs tests/gido_paths_test.rs
git commit -m "feat(paths): add memory domain path resolution functions"
```

---

## Chunk 2: Type Rename (Domain → InstinctCategory)

### Task 3: Rename `Domain` → `InstinctCategory` in `domains.rs`

**Files:**
- Modify: `GIDO/src/muse/domains.rs`
- Modify: `GIDO/tests/muse_domains_test.rs`

- [ ] **Step 1: Write failing test for InstinctCategory with new variants**

```rust
// GIDO/tests/muse_domains_test.rs — append
#[test]
fn test_instinct_category_display() {
    use gido::muse::domains::InstinctCategory;
    assert_eq!(InstinctCategory::Architecture.to_string(), "architecture");
    assert_eq!(InstinctCategory::Frontend.to_string(), "frontend");
    assert_eq!(InstinctCategory::Api.to_string(), "api");
    assert_eq!(InstinctCategory::Llm.to_string(), "llm");
}

#[test]
fn test_instinct_category_parse_all_jsonl_domains() {
    use gido::muse::domains::InstinctClusterer;
    let clusterer = InstinctClusterer::new();
    // All 19 domain strings from instincts.jsonl must parse to non-Other
    let test_cases = vec![
        ("error_handling", "Debugging"),
        ("api", "Api"),
        ("module_organization", "Architecture"),
        ("serialization", "Serialization"),
        ("coding_style", "CodeStyle"),
        ("frontend", "Frontend"),
        ("llm", "Llm"),
        ("compliance", "Compliance"),
        ("hooks", "Hooks"),
        ("refactoring", "Refactoring"),
        ("devops", "DevOps"),
        ("agent_design", "AgentDesign"),
        ("string_handling", "StringHandling"),
        ("template_design", "TemplateDesign"),
        ("template_processing", "TemplateDesign"),
        ("muse", "Learning"),
        ("learning", "Learning"),
        ("architecture", "Architecture"),
        ("code_analysis", "Tooling"),
    ];
    for (input, expected) in test_cases {
        let result = clusterer.parse_domain(input);
        assert_ne!(
            result.to_string(), "other",
            "Domain string '{}' should map to '{}', not 'other'",
            input, expected
        );
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd GIDO && cargo test test_instinct_category_display -- --nocapture`
Expected: FAIL — `InstinctCategory` not found

- [ ] **Step 3: Rename Domain → InstinctCategory in `domains.rs`**

In `GIDO/src/muse/domains.rs`:

1. Rename `pub enum Domain` → `pub enum InstinctCategory` (add 16 new variants)
2. Add `#[deprecated] pub type Domain = InstinctCategory;`
3. Rename `DomainClusterer` → `InstinctClusterer` + `#[deprecated] pub type DomainClusterer = InstinctClusterer;`
4. Update all `Domain::` → `InstinctCategory::` within file
5. Expand `parse_domain()` from 9 to 25 string matches
6. Make `parse_domain()` public (was private, now needed for testing and `status.rs` usage)
7. Add `Display` impl for new variants
8. Update `from_keyword()` for new variants

**Key expansion for `parse_domain()`:**
```rust
fn parse_domain(&self, domain_str: &str) -> InstinctCategory {
    match domain_str {
        "testing" => InstinctCategory::Testing,
        "code-style" | "coding_style" => InstinctCategory::CodeStyle,
        "debugging" | "error_handling" => InstinctCategory::Debugging,
        "git" => InstinctCategory::Git,
        "build" | "cli" => InstinctCategory::Build,
        "documentation" => InstinctCategory::Documentation,
        "security" => InstinctCategory::Security,
        "performance" => InstinctCategory::Performance,
        "spec-deficiency" => InstinctCategory::SpecDeficiency,
        "file-org" | "file_org" => InstinctCategory::FileOrg,
        "tooling" | "code_analysis" => InstinctCategory::Tooling,
        "gido-rules" | "gido_rules" => InstinctCategory::GidoRules,
        "architecture" | "module_organization" => InstinctCategory::Architecture,
        "frontend" => InstinctCategory::Frontend,
        "serialization" => InstinctCategory::Serialization,
        "api" => InstinctCategory::Api,
        "llm" => InstinctCategory::Llm,
        "compliance" => InstinctCategory::Compliance,
        "devops" => InstinctCategory::DevOps,
        "template-design" | "template_design" | "template_processing" => InstinctCategory::TemplateDesign,
        "agent-design" | "agent_design" => InstinctCategory::AgentDesign,
        "learning" | "muse" => InstinctCategory::Learning,
        "string-handling" | "string_handling" => InstinctCategory::StringHandling,
        "hooks" => InstinctCategory::Hooks,
        "refactoring" => InstinctCategory::Refactoring,
        _ => InstinctCategory::Other,
    }
}
```

- [ ] **Step 4: Update existing tests in file**

Update `test_domain_display` → `test_instinct_category_display` using `InstinctCategory::`.
Update `test_evolution_thresholds` → use `InstinctCategory::`.

- [ ] **Step 5: Run tests**

Run: `cd GIDO && cargo test muse_domains -- --nocapture`
Expected: PASS (including new tests)

- [ ] **Step 6: Commit**

```bash
cd GIDO && git add src/muse/domains.rs tests/muse_domains_test.rs
git commit -m "refactor(muse): rename Domain → InstinctCategory with 25 variants"
```

---

### Task 4: Deprecate InstinctDomain + Update mod.rs re-exports

**Files:**
- Modify: `GIDO/src/muse/types.rs`
- Modify: `GIDO/src/muse/mod.rs`

- [ ] **Step 1: Replace `InstinctDomain` enum with deprecated alias**

In `GIDO/src/muse/types.rs`, replace the `InstinctDomain` enum (lines 25-35) with:
```rust
/// Deprecated — use InstinctCategory instead
#[deprecated(note = "Use crate::muse::domains::InstinctCategory instead")]
pub type InstinctDomain = crate::muse::domains::InstinctCategory;
```

- [ ] **Step 2: Update `mod.rs` re-exports**

In `GIDO/src/muse/mod.rs`, update re-exports:
```rust
// OLD: pub use types::{InstinctDomain, Observation, Pattern};
// NEW:
pub use types::{Observation, Pattern};
pub use domains::InstinctCategory;
#[allow(deprecated)]
pub use types::InstinctDomain;  // backward compat
```

Also update `domains` re-export:
```rust
// OLD: pub use domains::{Domain, DomainClusterer};
// NEW:
pub use domains::InstinctCategory;
pub use domains::InstinctClusterer;
#[allow(deprecated)]
pub use domains::{Domain, DomainClusterer};
```

- [ ] **Step 3: Fix all compile errors**

Run: `cd GIDO && cargo check 2>&1 | head -50`

Fix each error — these will be in files that use `Domain` or `InstinctDomain`:
- `evolve.rs`: `Domain` → `InstinctCategory` (all references)
- `commands/muse/status.rs`: `Domain` → `InstinctCategory`
- Any other files found by `cargo check`

**IMPORTANT**: Only change `muse::domains::Domain` references. Do NOT touch `reverse::types::Domain` or `commands::domain::types::Domain`.

- [ ] **Step 4: Run full test suite**

Run: `cd GIDO && cargo test`
Expected: All tests pass (deprecated warnings OK)

- [ ] **Step 5: Commit**

```bash
cd GIDO && git add src/muse/ src/commands/muse/ src/gido_paths.rs tests/
git commit -m "refactor(muse): deprecate InstinctDomain, update mod.rs re-exports"
```

---

### Task 5: Update `evolve.rs` — match arms + EvolutionProposal

**Files:**
- Modify: `GIDO/src/muse/evolve.rs`
- Modify: `GIDO/src/commands/muse/status.rs`
- Test: `GIDO/tests/muse_evolve_test.rs`

- [ ] **Step 1: Write failing test for new InstinctCategory variants in EvolutionProposal**

```rust
// GIDO/tests/muse_evolve_test.rs — append
#[test]
fn test_evolution_proposal_new_variants() {
    use gido::muse::domains::InstinctCategory;
    use gido::muse::evolve::EvolutionProposal;
    use gido::muse::instincts::Instinct;

    let instinct = Instinct::new(
        "i1".into(), "api".into(), "test action".into(), 0.96
    ).with_occurrences(600);
    let instincts = vec![&instinct];

    let proposal = EvolutionProposal::new(InstinctCategory::Api, &instincts, 0.96);
    assert!(!proposal.suggested_skill_name.is_empty());
    assert_ne!(proposal.suggested_skill_name, "Custom Workflow Skill");

    let proposal2 = EvolutionProposal::new(InstinctCategory::Frontend, &instincts, 0.96);
    assert!(!proposal2.suggested_skill_name.is_empty());
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd GIDO && cargo test test_evolution_proposal_new_variants -- --nocapture`
Expected: FAIL — non-exhaustive match

- [ ] **Step 3: Update `EvolutionProposal` struct field + expand match arms**

In `GIDO/src/muse/evolve.rs`:

First, update the struct field type (line 12):
```rust
// OLD: pub domain: Domain,
pub domain: InstinctCategory,
```

Then expand the match in `new()` (lines 23-34):

```rust
let suggested_skill_name = match domain {
    InstinctCategory::Testing => "TDD Testing Skill",
    InstinctCategory::CodeStyle => "Code Style Guide Skill",
    InstinctCategory::Debugging => "Debugging Workflow Skill",
    InstinctCategory::Git => "Git Workflow Skill",
    InstinctCategory::Build => "Build System Skill",
    InstinctCategory::Documentation => "Documentation Skill",
    InstinctCategory::Security => "Security Practice Skill",
    InstinctCategory::Performance => "Performance Optimization Skill",
    InstinctCategory::SpecDeficiency => "Spec Deficiency Analysis Skill",
    InstinctCategory::FileOrg => "File Organization Skill",
    InstinctCategory::Tooling => "Code Analysis Tooling Skill",
    InstinctCategory::GidoRules => "GIDO Rules Skill",
    InstinctCategory::Architecture => "Architecture Pattern Skill",
    InstinctCategory::Frontend => "Frontend Pattern Skill",
    InstinctCategory::Serialization => "Serialization Pattern Skill",
    InstinctCategory::Api => "API Design Skill",
    InstinctCategory::Llm => "LLM Integration Skill",
    InstinctCategory::Compliance => "Compliance Check Skill",
    InstinctCategory::DevOps => "DevOps Workflow Skill",
    InstinctCategory::TemplateDesign => "Template Design Skill",
    InstinctCategory::AgentDesign => "Agent Design Skill",
    InstinctCategory::Learning => "Learning System Skill",
    InstinctCategory::StringHandling => "String Handling Skill",
    InstinctCategory::Hooks => "Hooks System Skill",
    InstinctCategory::Refactoring => "Refactoring Pattern Skill",
    InstinctCategory::Other => "Custom Workflow Skill",
}.to_string();
```

- [ ] **Step 4: Wire domain-specific thresholds into evolution readiness**

In `GIDO/src/muse/domains.rs`, update `InstinctCategory::evolution_min_occurrences()` and `evolution_min_confidence()` to accept optional `MemoryDomain` config:

```rust
impl InstinctCategory {
    /// Evolution thresholds — uses domain config if available, falls back to defaults
    pub fn evolution_min_occurrences_for(&self, domain_config: Option<&Thresholds>) -> usize {
        domain_config.map_or(500, |t| t.min_occurrences)
    }

    pub fn evolution_min_confidence_for(&self, domain_config: Option<&Thresholds>) -> f64 {
        domain_config.map_or(0.95, |t| t.min_confidence)
    }
}
```

Update `InstinctClusterer::is_evolution_ready()` to accept optional `Thresholds`:

```rust
pub fn is_evolution_ready(
    &self,
    domain: &InstinctCategory,
    clusters: &HashMap<InstinctCategory, Vec<&Instinct>>,
    thresholds: Option<&Thresholds>,
) -> bool {
    // ... use domain.evolution_min_occurrences_for(thresholds)
}
```

**IMPORTANT**: Also update `evolution_ready_domains()` which calls `is_evolution_ready()`:

```rust
pub fn evolution_ready_domains(
    &self,
    instincts: &[Instinct],
    thresholds: Option<&Thresholds>,
) -> Vec<InstinctCategory> {
    let clusters = self.cluster(instincts);
    clusters
        .keys()
        .filter(|domain| self.is_evolution_ready(domain, &clusters, thresholds))
        .copied()
        .collect()
}
```

Update `EvolutionGenerator::generate()` in `evolve.rs` (line ~80) to pass thresholds:
```rust
// OLD: let ready = self.clusterer.evolution_ready_domains(instincts);
// NEW: let ready = self.clusterer.evolution_ready_domains(instincts, None);
// Note: passing None uses hardcoded defaults; domain-specific config loading is wired in Task 8
```

Add `use crate::muse::types::Thresholds;` to `domains.rs` imports.

- [ ] **Step 5: Fix `status.rs:evolve()` domain filter**

In `GIDO/src/commands/muse/status.rs`, replace the 3-arm domain filter (lines 178-197) with `InstinctClusterer::parse_domain()`:

```rust
// Replace manual 3-arm match with:
let clusterer = InstinctClusterer::new();
let target_category = clusterer.parse_domain(&d);
let filtered: Vec<Instinct> = all_instincts
    .into_iter()
    .filter(|i| clusterer.parse_domain(&i.domain) == target_category)
    .collect();
```

**NOTE**: This uses `i.domain` (the current field name). In Task 6 when the field is renamed to `category`, update this line to `i.category`. A search for `i.domain` or `instinct.domain` in `status.rs` will catch it.

- [ ] **Step 5: Run tests**

Run: `cd GIDO && cargo test muse_evolve -- --nocapture`
Expected: PASS

- [ ] **Step 6: Commit**

```bash
cd GIDO && git add src/muse/evolve.rs src/commands/muse/status.rs tests/muse_evolve_test.rs
git commit -m "feat(muse): expand evolve match arms for 25 InstinctCategory variants"
```

---

### Task 5A: Update `storage.rs` for domain-aware paths

**Files:**
- Modify: `GIDO/src/muse/storage.rs`

- [ ] **Step 1: Review current `JsonlStorage` usage for hardcoded muse paths**

Run: `cd GIDO && grep -rn "muse_dir()\|muse_.*_jsonl()" src/muse/ --include="*.rs" | grep -v "gido_paths.rs"`

Identify all call sites that construct `JsonlStorage` with root-level muse paths.

- [ ] **Step 2: No structural change to `JsonlStorage` needed**

`JsonlStorage` is path-agnostic — it takes a `PathBuf` in its constructor. The domain-awareness happens at the **call sites** (e.g., `evolve.rs:save_proposals()` which uses `muse_dir().join("proposals.jsonl")`).

The fix is: when call sites know which domain they're operating on, they should use `muse_domain_dir(domain).join("proposals.jsonl")` instead of `muse_dir().join("proposals.jsonl")`.

Update these call sites in `evolve.rs`:
```rust
// OLD: let storage = JsonlStorage::new(gido_paths::muse_dir().join("proposals.jsonl"));
// NEW: let storage = JsonlStorage::new(gido_paths::muse_domain_dir("skills").join("proposals.jsonl"));
```

Note: This change is safe because `JsonlStorage::new()` creates parent dirs automatically.
Use dual-path fallback pattern: check domain dir first, fall back to root.

- [ ] **Step 3: Commit**

```bash
cd GIDO && git add src/muse/evolve.rs src/muse/storage.rs
git commit -m "refactor(muse): update storage paths for domain-aware resolution"
```

---

### Task 6: Update `instincts.rs` — serde alias + memory_domain field

**Files:**
- Modify: `GIDO/src/muse/instincts.rs`
- Test: inline in `GIDO/src/muse/instincts.rs` or `GIDO/tests/`

- [ ] **Step 1: Write failing test for serde backward compat**

```rust
#[test]
fn test_instinct_deserialize_old_format() {
    let old_json = r#"{"id":"i1","domain":"error_handling","trigger":"t","action":"a","confidence":0.95,"occurrences":100,"evidence":"","source":"AutoDiscovered","created_at":"2026-01-01T00:00:00Z"}"#;
    let instinct: Instinct = serde_json::from_str(old_json).unwrap();
    assert_eq!(instinct.category, "error_handling");
    assert_eq!(instinct.memory_domain, "skills"); // default
}

#[test]
fn test_instinct_deserialize_new_format() {
    let new_json = r#"{"id":"i2","category":"api","memory_domain":"specs","trigger":"t","action":"a","confidence":0.9,"evidence":"","source":"Manual","created_at":"2026-01-01T00:00:00Z"}"#;
    let instinct: Instinct = serde_json::from_str(new_json).unwrap();
    assert_eq!(instinct.category, "api");
    assert_eq!(instinct.memory_domain, "specs");
}
```

- [ ] **Step 2: Run test to verify it fails**

Expected: FAIL — `category` field not found

- [ ] **Step 3: Update `Instinct` struct**

In `GIDO/src/muse/instincts.rs`, rename `domain` → `category` with alias:

```rust
pub struct Instinct {
    pub id: String,
    #[serde(alias = "domain")]
    pub category: String,              // was: domain
    #[serde(default = "default_memory_domain")]
    pub memory_domain: String,
    pub trigger: String,
    pub action: String,
    pub confidence: f64,
    #[serde(default)]
    pub occurrences: usize,
    pub evidence: String,
    pub source: InstinctSource,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_used: Option<chrono::DateTime<chrono::Utc>>,
}

fn default_memory_domain() -> String {
    "skills".to_string()
}
```

Update `Instinct::new()` signature: rename `domain` param → `category`, add `memory_domain`:
```rust
pub fn new(id: String, category: String, action: String, confidence: f64) -> Self {
    Self {
        id,
        category,
        memory_domain: "skills".to_string(),
        // ...rest unchanged
    }
}
```

Update all `Instinct::new()` call sites AND `.domain` field accesses. Run BOTH greps:
```bash
cd GIDO && grep -rn "Instinct::new(" src/ tests/ --include="*.rs"
cd GIDO && grep -rn "\.domain" src/muse/ src/diotima/ tests/ --include="*.rs" | grep -v "memory_domain"
```

**Known call sites requiring update:**
- `GIDO/src/muse/instincts.rs` (inline tests + `Instinct::new()`)
- `GIDO/src/muse/claude.rs:110,233` — `instinct.domain` field access
- `GIDO/src/muse/domains.rs:120` — `instinct.domain` in `cluster()`
- `GIDO/src/diotima/skill_maturity.rs:23,99` — `i.domain` field access
- `GIDO/src/diotima/learner.rs:88` — `Instinct::new()` call
- `GIDO/tests/muse_evolve_test.rs` — `Instinct::new()` calls
- `GIDO/tests/muse_domains_test.rs` — `Instinct::new()` calls
- `GIDO/tests/muse_instincts_test.rs:15` — `instinct.domain` assertion
- `GIDO/src/commands/muse/status.rs` — `i.domain` in evolve filter
- Any other files found by grep

Update `JsonlInstinct` → `From<JsonlInstinct>` to map `domain` → `category`, set `memory_domain: "skills"`.

Update `list_by_domain()` to filter on `category` field.

Update `DomainClusterer/InstinctClusterer::cluster()` at `domains.rs:120`:
change `instinct.domain` → `instinct.category`.

- [ ] **Step 4: Add `list_all_for_domain()` method to `InstinctStore`**

```rust
/// Load instincts for a specific memory domain
pub fn list_all_for_domain(&self, memory_domain: &str) -> Result<Vec<Instinct>, String> {
    let instincts_file = crate::gido_paths::muse_instincts_file(memory_domain);
    let mut results = Vec::new();

    // Load from domain-specific JSONL
    if instincts_file.exists() {
        let content = std::fs::read_to_string(&instincts_file)
            .map_err(|e| format!("Failed to read {}: {}", instincts_file.display(), e))?;
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() { continue; }
            if let Ok(instinct) = serde_json::from_str::<Instinct>(line) {
                results.push(instinct);
            } else if let Ok(jsonl) = serde_json::from_str::<JsonlInstinct>(line) {
                results.push(Instinct::from(jsonl));
            }
        }
    }

    // Also load personal JSON files filtered by memory_domain
    let personal_dir = self.base_dir.join("personal");
    if personal_dir.exists() {
        for entry in std::fs::read_dir(&personal_dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            if entry.path().extension().map_or(false, |e| e == "json") {
                if let Ok(content) = std::fs::read_to_string(entry.path()) {
                    if let Ok(instinct) = serde_json::from_str::<Instinct>(&content) {
                        if instinct.memory_domain == memory_domain {
                            results.push(instinct);
                        }
                    }
                }
            }
        }
    }

    Ok(results)
}
```

- [ ] **Step 5: Run tests**

Run: `cd GIDO && cargo test instinct -- --nocapture`
Expected: PASS (both old and new format)

- [ ] **Step 6: Run full test suite**

Run: `cd GIDO && cargo test`
Expected: All tests pass. Fix any `domain` → `category` breakage.

- [ ] **Step 7: Commit**

```bash
cd GIDO && git add src/muse/ src/commands/muse/ src/gido_paths.rs tests/
git commit -m "feat(muse): add serde alias for instinct field rename + list_all_for_domain()"
```

---

## Chunk 3: Memory Domain Module + CLI

### Task 7: Create `muse/memory_domain.rs`

**Files:**
- Create: `GIDO/src/muse/memory_domain.rs`
- Modify: `GIDO/src/muse/mod.rs`
- Test: `GIDO/tests/muse_memory_domain_test.rs`

- [ ] **Step 1: Write failing test for domain CRUD**

```rust
// GIDO/tests/muse_memory_domain_test.rs
use gido::muse::memory_domain::MemoryDomainManager;
use tempfile::TempDir;

#[test]
fn test_create_domain() {
    let tmp = TempDir::new().unwrap();
    let mgr = MemoryDomainManager::new(tmp.path().to_path_buf());
    mgr.create("specs", "Spec patterns", 20, 0.85).unwrap();

    let config_path = tmp.path().join("domains/specs/config.toml");
    assert!(config_path.exists());

    let instincts_path = tmp.path().join("domains/specs/instincts.jsonl");
    assert!(instincts_path.exists());
}

#[test]
fn test_list_domains() {
    let tmp = TempDir::new().unwrap();
    let mgr = MemoryDomainManager::new(tmp.path().to_path_buf());
    mgr.create("skills", "Code patterns", 500, 0.95).unwrap();
    mgr.create("specs", "Spec patterns", 20, 0.85).unwrap();

    let domains = mgr.list().unwrap();
    assert_eq!(domains.len(), 2);
}

#[test]
fn test_load_domain_config() {
    let tmp = TempDir::new().unwrap();
    let mgr = MemoryDomainManager::new(tmp.path().to_path_buf());
    mgr.create("skills", "Code patterns", 500, 0.95).unwrap();

    let domain = mgr.load("skills").unwrap();
    assert_eq!(domain.name, "skills");
    assert_eq!(domain.thresholds.min_occurrences, 500);
}
```

- [ ] **Step 2: Run test to verify it fails**

Expected: FAIL — module not found

- [ ] **Step 3: Implement `memory_domain.rs`**

```rust
//! Memory Domain management
//!
//! CRUD operations for MUSE memory domains (skills, specs, tests, ...)

use crate::muse::types::{DomainConfigFile, DomainInfo, MemoryDomain, PromotionConfig, Thresholds};
use std::path::{Path, PathBuf};

pub struct MemoryDomainManager {
    base_dir: PathBuf, // .gido/muse/
}

impl MemoryDomainManager {
    pub fn new(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }

    pub fn from_project() -> Self {
        Self {
            base_dir: crate::gido_paths::muse_dir(),
        }
    }

    pub fn create(
        &self,
        name: &str,
        description: &str,
        min_occurrences: usize,
        min_confidence: f64,
    ) -> Result<MemoryDomain, String> {
        let domain_dir = self.base_dir.join("domains").join(name);
        std::fs::create_dir_all(&domain_dir).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(domain_dir.join("skills")).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(domain_dir.join("rules")).map_err(|e| e.to_string())?;

        let config = DomainConfigFile {
            version: 1,
            domain: DomainInfo {
                name: name.to_string(),
                description: description.to_string(),
            },
            thresholds: Thresholds {
                min_occurrences,
                min_confidence,
            },
            promotion: PromotionConfig {
                enabled: true,
                target_key: format!("muse-{}", name),
                sync_on_promote: true,
            },
        };

        let toml_str = toml::to_string_pretty(&config).map_err(|e| e.to_string())?;
        std::fs::write(domain_dir.join("config.toml"), toml_str).map_err(|e| e.to_string())?;

        // Create empty data files
        for file in &["instincts.jsonl", "patterns.jsonl", "suggestions.jsonl", "proposals.jsonl"] {
            let path = domain_dir.join(file);
            if !path.exists() {
                std::fs::write(&path, "").map_err(|e| e.to_string())?;
            }
        }

        // Create memory.md
        let memory_content = format!("# MUSE {} Domain Memory\n\n**Created**: {}\n", name, chrono::Utc::now().format("%Y-%m-%d"));
        std::fs::write(domain_dir.join("memory.md"), memory_content).map_err(|e| e.to_string())?;

        Ok(MemoryDomain {
            name: name.to_string(),
            description: description.to_string(),
            path: domain_dir,
            thresholds: config.thresholds,
            promotion: config.promotion,
        })
    }

    pub fn load(&self, name: &str) -> Result<MemoryDomain, String> {
        let domain_dir = self.base_dir.join("domains").join(name);
        let config_path = domain_dir.join("config.toml");
        let content = std::fs::read_to_string(&config_path)
            .map_err(|e| format!("Cannot read {}: {}", config_path.display(), e))?;
        let config: DomainConfigFile = toml::from_str(&content)
            .map_err(|e| format!("Invalid config.toml: {}", e))?;

        Ok(MemoryDomain {
            name: config.domain.name,
            description: config.domain.description,
            path: domain_dir,
            thresholds: config.thresholds,
            promotion: config.promotion,
        })
    }

    pub fn list(&self) -> Result<Vec<MemoryDomain>, String> {
        let domains_dir = self.base_dir.join("domains");
        if !domains_dir.exists() {
            return Ok(Vec::new());
        }
        let mut domains = Vec::new();
        for entry in std::fs::read_dir(&domains_dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            if entry.file_type().map_or(false, |t| t.is_dir()) {
                let name = entry.file_name().to_string_lossy().to_string();
                if let Ok(domain) = self.load(&name) {
                    domains.push(domain);
                }
            }
        }
        Ok(domains)
    }
}
```

Add to `muse/mod.rs`:
```rust
pub mod memory_domain;
pub use memory_domain::MemoryDomainManager;
```

- [ ] **Step 4: Run tests**

Run: `cd GIDO && cargo test muse_memory_domain -- --nocapture`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
cd GIDO && git add src/muse/memory_domain.rs src/muse/mod.rs tests/muse_memory_domain_test.rs
git commit -m "feat(muse): add MemoryDomainManager for domain CRUD"
```

---

### Task 8: Add CLI subcommands (`domain`, `promote`, `migrate`)

**Files:**
- Modify: `GIDO/src/commands/muse/mod.rs`
- Create: `GIDO/src/commands/muse/domain.rs`
- Create: `GIDO/src/commands/muse/promote.rs`
- Create: `GIDO/src/commands/muse/migrate.rs`

- [ ] **Step 1: Add Clap subcommand definitions**

In `GIDO/src/commands/muse/mod.rs`, add to `MuseCommand` enum:

```rust
/// Memory domain management
#[command(subcommand)]
Domain(DomainCommand),
/// Promote a skill to plugin path
Promote { spec: String },  // format: "domain:skill-name"
/// Demote a skill from plugin path
Demote { spec: String },
/// Migrate from flat to domain structure
Migrate,
```

Add `DomainCommand` enum:
```rust
#[derive(Subcommand, Clone, Debug)]
pub enum DomainCommand {
    /// List all memory domains
    List,
    /// Create a new memory domain
    Create {
        name: String,
        #[arg(long, default_value = "")]
        description: String,
        #[arg(long, default_value_t = 100)]
        min_occurrences: usize,
        #[arg(long, default_value_t = 0.85)]
        min_confidence: f64,
    },
    /// Show domain status
    Status { name: String },
}
```

- [ ] **Step 2: Implement `domain.rs` handler**

```rust
use crate::muse::memory_domain::MemoryDomainManager;

pub async fn handle_domain(cmd: super::DomainCommand) -> Result<(), String> {
    let mgr = MemoryDomainManager::from_project();
    match cmd {
        super::DomainCommand::List => {
            let domains = mgr.list()?;
            if domains.is_empty() {
                println!("No memory domains found. Create one with: gido muse domain create <name>");
                return Ok(());
            }
            println!("## Memory Domains ({})\n", domains.len());
            for d in &domains {
                println!("- **{}**: {} (threshold: {}+ occurrences, {}%+ confidence)",
                    d.name, d.description, d.thresholds.min_occurrences,
                    (d.thresholds.min_confidence * 100.0) as u32);
            }
            Ok(())
        }
        super::DomainCommand::Create { name, description, min_occurrences, min_confidence } => {
            let desc = if description.is_empty() {
                format!("{} pattern learning", name)
            } else {
                description
            };
            let domain = mgr.create(&name, &desc, min_occurrences, min_confidence)?;
            println!("Created memory domain '{}' at {}", domain.name, domain.path.display());
            Ok(())
        }
        super::DomainCommand::Status { name } => {
            let domain = mgr.load(&name)?;
            println!("## Domain: {}\n", domain.name);
            println!("- Description: {}", domain.description);
            println!("- Path: {}", domain.path.display());
            println!("- Thresholds: {}+ occurrences, {}%+ confidence",
                domain.thresholds.min_occurrences,
                (domain.thresholds.min_confidence * 100.0) as u32);
            println!("- Promotion: {} (target: {})",
                if domain.promotion.enabled { "enabled" } else { "disabled" },
                domain.promotion.target_key);
            Ok(())
        }
    }
}
```

- [ ] **Step 3: Wire routing in `mod.rs`**

Add to `MuseCommand::run()` match:
```rust
MuseCommand::Domain(cmd) => domain::handle_domain(cmd).await,
MuseCommand::Promote { spec } => promote::handle_promote(&spec).await,
MuseCommand::Demote { spec } => promote::handle_demote(&spec).await,
MuseCommand::Migrate => migrate::handle_migrate().await,
```

- [ ] **Step 4: Create stub `promote.rs` and `migrate.rs`**

```rust
// promote.rs
pub async fn handle_promote(spec: &str) -> Result<(), String> {
    println!("TODO: promote {}", spec);
    Ok(())
}

pub async fn handle_demote(spec: &str) -> Result<(), String> {
    println!("TODO: demote {}", spec);
    Ok(())
}
```

```rust
// migrate.rs
pub async fn handle_migrate() -> Result<(), String> {
    println!("TODO: migrate");
    Ok(())
}
```

- [ ] **Step 5: Build and verify**

Run: `cd GIDO && cargo build`
Expected: PASS

Run: `cd GIDO && cargo run -- muse domain list`
Expected: "No memory domains found..."

- [ ] **Step 6: Commit**

```bash
cd GIDO && git add src/commands/muse/
git commit -m "feat(muse): add domain/promote/migrate CLI subcommands"
```

---

## Chunk 4: Migration + Promotion

### Task 9: Implement `gido muse migrate`

**Files:**
- Modify: `GIDO/src/commands/muse/migrate.rs`
- Test: `GIDO/tests/muse_migrate_test.rs`

- [ ] **Step 1: Write failing test for migration**

```rust
use tempfile::TempDir;
use std::fs;

#[test]
fn test_migrate_flat_to_domain() {
    let tmp = TempDir::new().unwrap();
    let muse_dir = tmp.path().join(".gido/muse");

    // Create flat structure
    fs::create_dir_all(muse_dir.join("skills")).unwrap();
    fs::create_dir_all(muse_dir.join("rules")).unwrap();
    fs::write(muse_dir.join("instincts.jsonl"),
        r#"{"id":"i1","domain":"api","trigger":"t","action":"a","confidence":0.9,"occurrences":10,"evidence":"","source":"AutoDiscovered","created_at":"2026-01-01T00:00:00Z"}"#
    ).unwrap();
    fs::write(muse_dir.join("memory.md"), "# Memory").unwrap();
    fs::write(muse_dir.join("skills/muse:skill:test.md"), "---\nname: test\n---\n# Test").unwrap();
    fs::write(muse_dir.join("context.jsonl"), "{}").unwrap();
    fs::write(muse_dir.join("SOUL.md"), "# Soul").unwrap();

    // Run migration
    gido::muse::memory_domain::migrate_to_domains(&muse_dir).unwrap();

    // Verify new structure
    assert!(muse_dir.join("domains/skills/instincts.jsonl").exists());
    assert!(muse_dir.join("domains/skills/skills/test/SKILL.md").exists());
    assert!(muse_dir.join("shared/context.jsonl").exists());
    assert!(muse_dir.join("SOUL.md").exists()); // unchanged

    // Verify backup
    assert!(tmp.path().join(".gido/muse.bak").exists());

    // Verify instinct field transformation (domain → category + memory_domain added)
    let migrated = fs::read_to_string(muse_dir.join("domains/skills/instincts.jsonl")).unwrap();
    assert!(migrated.contains("\"category\""), "domain field should be renamed to category");
    assert!(migrated.contains("\"memory_domain\""), "memory_domain field should be added");
    assert!(!migrated.contains("\"domain\":"), "old domain field should not remain");

    // Verify SKILL.md has folder structure with updated name
    let skill_content = fs::read_to_string(muse_dir.join("domains/skills/skills/test/SKILL.md")).unwrap();
    assert!(skill_content.contains("name: muse-skills:test"), "skill name should be prefixed");
}
```

- [ ] **Step 2: Run test to verify it fails**

- [ ] **Step 3: Implement `migrate_to_domains()` in `memory_domain.rs`**

Add a public function that:
1. Creates `.gido/muse.bak/` backup
2. Creates `domains/skills/` with `config.toml` (500/0.95 defaults)
3. Moves data files per mapping table in spec
4. Converts flat skill files to folder structure
5. Creates `shared/` and moves cross-domain files
6. Verifies all destinations exist

- [ ] **Step 4: Wire into `migrate.rs` CLI handler**

```rust
pub async fn handle_migrate() -> Result<(), String> {
    let muse_dir = crate::gido_paths::muse_dir();
    if muse_dir.join("domains").exists() {
        println!("Already migrated (domains/ exists). Skipping.");
        return Ok(());
    }
    println!("Migrating MUSE to domain-based structure...");
    crate::muse::memory_domain::migrate_to_domains(&muse_dir)?;
    println!("Migration complete. Backup at .gido/muse.bak/");
    Ok(())
}
```

- [ ] **Step 5: Run tests**

Run: `cd GIDO && cargo test muse_migrate -- --nocapture`
Expected: PASS

- [ ] **Step 6: Commit**

```bash
cd GIDO && git add src/muse/ src/commands/muse/ src/gido_paths.rs tests/
git commit -m "feat(muse): implement flat-to-domain migration with backup"
```

---

### Task 10: Implement `gido muse promote` / `demote`

**Files:**
- Modify: `GIDO/src/commands/muse/promote.rs`
- Test: `GIDO/tests/muse_promote_test.rs`

- [ ] **Step 1: Write failing test**

```rust
#[test]
fn test_promote_skill() {
    let tmp = TempDir::new().unwrap();
    let muse_dir = tmp.path();

    // Create domain with a skill
    let skill_dir = muse_dir.join("domains/skills/skills/test-skill");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(skill_dir.join("SKILL.md"), "---\nname: muse-skills:test-skill\n---\n# Test").unwrap();

    let plugin_dir = tmp.path().join("plugins/gido/skills");

    gido::muse::memory_domain::promote_skill(muse_dir, &plugin_dir, "skills", "test-skill").unwrap();

    assert!(plugin_dir.join("muse-skills/test-skill/SKILL.md").exists());
}
```

- [ ] **Step 2: Implement `promote_skill()` and `demote_skill()`**

In `memory_domain.rs`, add functions that:
1. Verify source SKILL.md exists in `domains/{domain}/skills/{name}/`
2. Copy to local mirror: `plugins_dir/gido/skills/muse-{domain}/{name}/SKILL.md`
3. Copy to cache: `~/.claude/plugins/cache/.../skills/muse-{domain}/{name}/SKILL.md`
4. For demote: remove from both locations

- [ ] **Step 3: Wire into `promote.rs` CLI handler**

Parse `spec` as `domain:skill-name`, call `promote_skill()`.

- [ ] **Step 4: Run tests**

Run: `cd GIDO && cargo test muse_promote -- --nocapture`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
cd GIDO && git add src/muse/ src/commands/muse/ src/gido_paths.rs tests/
git commit -m "feat(muse): implement skill promotion with 2-target copy sync"
```

---

## Chunk 5: Skill Generator Update + --memory-domain Flag

### Task 11: Update `generators/skill.rs` for folder-based output

**Files:**
- Modify: `GIDO/src/muse/generators/skill.rs`

- [ ] **Step 1: Add method for generating frontmatter SKILL.md from instincts**

Add a new method `generate_promoted_skill()` that takes instinct data and produces YAML frontmatter + markdown body matching the spec format.

- [ ] **Step 2: Write test**

```rust
#[test]
fn test_generate_promoted_skill_has_frontmatter() {
    let generator = SkillGenerator::new();
    let output = generator.generate_promoted_skill(
        "rust-error-handling", "skills", &["instinct_001"], 0.95, 896
    );
    assert!(output.starts_with("---\n"));
    assert!(output.contains("name: muse-skills:rust-error-handling"));
    assert!(output.contains("type: muse-generated"));
    assert!(output.contains("memory_domain: skills"));
}
```

- [ ] **Step 3: Run test, implement, verify pass**

- [ ] **Step 4: Commit**

```bash
cd GIDO && git add src/muse/generators/skill.rs
git commit -m "feat(muse): add frontmatter-based SKILL.md generation for promotion"
```

---

### Task 12: Add `--memory-domain` flag to existing commands

**Files:**
- Modify: `GIDO/src/commands/muse/mod.rs`

- [ ] **Step 1: Add `--memory-domain` to Suggest, Analyze, Status, and new List command**

```rust
Suggest {
    #[arg(long)]
    self_correct: bool,
    #[arg(long)]
    memory_domain: Option<String>,
},
Analyze {
    // existing args...
    #[arg(long)]
    memory_domain: Option<String>,
},
Status {
    #[arg(long)]
    memory_domain: Option<String>,
},
/// List memory domain files
List {
    #[arg(long)]
    memory_domain: Option<String>,
},
```

- [ ] **Step 2: Update match arms in `MuseCommand::run()` for changed variants**

Since `Status`, `Suggest`, `Analyze` changed from unit/simple variants to struct variants with `memory_domain`, update match arms:

```rust
// OLD: MuseCommand::Status => status::show_status().await,
// NEW:
MuseCommand::Status { memory_domain } => status::show_status(memory_domain).await,
MuseCommand::Suggest { self_correct, memory_domain } => suggest::run_suggest(self_correct, memory_domain).await,
MuseCommand::Analyze { confidence, jaccard, support, json, memory_domain } => {
    suggest::run_analyze(confidence, jaccard, support, json, memory_domain).await
},
MuseCommand::List { memory_domain } => status::show_list(memory_domain).await,
```

Update handler function signatures to accept `memory_domain: Option<String>`:
- `status::show_status(memory_domain: Option<String>)` — when Some, filter to domain-specific paths
- `suggest::run_suggest(self_correct: bool, memory_domain: Option<String>)`
- `suggest::run_analyze(..., memory_domain: Option<String>)`
- Add new `status::show_list(memory_domain: Option<String>)`

When `--memory-domain` is provided, use `InstinctStore::list_all_for_domain()` instead of `list_all()`.
For `List`, show files in the specified domain directory.

- [ ] **Step 3: Update `show_status()` for domain-aware paths**

When `memory_domain` is Some, check domain-specific paths:
```rust
pub async fn show_status(memory_domain: Option<String>) -> Result<(), String> {
    if let Some(ref domain) = memory_domain {
        let domain_dir = gido_paths::muse_domain_dir(domain);
        // Show domain-specific file status
        println!("## MUSE Status (domain: {})\n", domain);
        check_file_status(&domain_dir.join("instincts.jsonl"), "Instincts");
        check_file_status(&domain_dir.join("patterns.jsonl"), "Patterns");
        // ...etc
        return Ok(());
    }
    // Without --memory-domain: iterate all domains + shared
    let mgr = MemoryDomainManager::from_project();
    let domains = mgr.list().unwrap_or_default();
    if !domains.is_empty() {
        for d in &domains {
            println!("### Domain: {} ({} threshold)", d.name, d.thresholds.min_occurrences);
        }
    }
    // Fall back to legacy root-level paths for backward compat
    // ...existing show_status() logic using root paths
}
```

- [ ] **Step 4: Add auto-migration check**

In `MuseCommand::run()`, add at the top (before match):
```rust
// Auto-migration trigger: if domains/ doesn't exist but instincts.jsonl does at root
let muse_dir = crate::gido_paths::muse_dir();
if !muse_dir.join("domains").exists() && muse_dir.join("instincts.jsonl").exists() {
    eprintln!("MUSE data detected in legacy format. Run `gido muse migrate` to upgrade.");
}
```

- [ ] **Step 5: Build and verify**

Run: `cd GIDO && cargo build && cargo run -- muse status --memory-domain skills`

- [ ] **Step 6: Commit**

```bash
cd GIDO && git add src/commands/muse/
git commit -m "feat(muse): add --memory-domain flag + List command + auto-migration hint"
```

---

## Chunk 6: Integration Test + Final Verification

### Task 13: End-to-end integration test

**Files:**
- Create: `GIDO/tests/muse_domain_e2e_test.rs`

- [ ] **Step 1: Write E2E test**

Test the full cycle:
1. Create domain → verify scaffold
2. Add instincts → verify storage
3. Check threshold → verify detection
4. Promote → verify plugin path
5. Demote → verify cleanup

- [ ] **Step 2: Run E2E test**

Run: `cd GIDO && cargo test muse_domain_e2e -- --nocapture`

- [ ] **Step 3: Run full test suite**

Run: `cd GIDO && cargo test`
Expected: ALL tests pass, no regressions

- [ ] **Step 4: Run clippy**

Run: `cd GIDO && cargo clippy -- -D warnings`
Expected: No errors (deprecated warnings are OK with `#[allow(deprecated)]`)

- [ ] **Step 5: Final commit**

```bash
cd GIDO && git add src/muse/ src/commands/muse/ src/gido_paths.rs tests/
git commit -m "test(muse): add E2E test for memory domain framework"
```

---

## Task Dependency Graph

```
Task 1 (types) ──────┐
Task 2 (paths) ──────┤
                      ├── Task 3 (rename Domain) ── Task 4 (deprecate) ── Task 5 (evolve) ── Task 5A (storage) ── Task 6 (instincts)
                      │
                      ├── Task 7 (memory_domain.rs) ── Task 8 (CLI) ── Task 9 (migrate*) ── Task 10 (promote)
                      │
                      └── Task 11 (skill generator) ── Task 12 (--memory-domain flag)
                                                                         │
                                                                         └── Task 13 (E2E)
```

- Tasks 1-2 can run in parallel.
- Tasks 3→4→5→5A→6 are sequential (each depends on previous).
- Tasks 7-8 depend on Task 1-2 but NOT on 3-6 (can run in parallel with rename chain).
- **Task 9 (migrate) depends on BOTH Task 6 AND Task 8** — migration transforms instinct records using the renamed field (`category`), so Task 6 must complete first.
- Task 11 depends on Task 7.
- Task 12 depends on Tasks 6+8.
- Task 13 depends on all.

**Ordering note (Task 3 ↔ Task 6)**: Task 3 renames the `Domain` enum but does NOT rename the `Instinct.domain` struct field. The `InstinctClusterer::cluster()` method accesses `instinct.domain` (a String field), which remains valid until Task 6 renames it to `category`. This is intentional — compile correctness is maintained throughout.
