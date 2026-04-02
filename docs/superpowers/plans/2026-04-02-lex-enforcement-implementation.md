# Lex Enforcement Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the first working Lex enforcement slice for GIDO: contract storage/types, explicit `gido lex check`, `spec validate`-driven contract generation, minimal contract-integrity checks, Rust public-surface verification, and git pre-commit enforcement.

**Architecture:** Lex is introduced as a new Rust module under `GIDO/src/lex/` with a narrow service boundary: contract generation/parsing, static verification, reporting, and adapters for spec validation and local git pre-commit enforcement. The first implementation is intentionally grounded in current repo reality: `spec validate` becomes the canonical contract writer, explicit `gido lex check` is the first runnable entry point, and downstream consumers (`quality`, `gap`, Claude skill paths) only consume Lex reports after the core verifier is stable. In this first slice, Lex does **contract integrity checks** plus Rust public-function existence and public-surface overshoot detection — not full requirement-to-artifact proof or multi-language artifact verification. Lex core lives in the library crate (`gido::lex::*`); binary command handlers under `GIDO/src/commands/` must call it via `gido::lex::*`, not `crate::lex::*`.

**Tech Stack:** Rust, `serde`, `toml`, existing `syn`, existing tree-sitter crates, current `gido_paths`, current `compliance/constitution.rs`, current `mapping/*`, existing git-hook install path in `code_quality`.

---

## File Structure

### New files
- `GIDO/src/lex/mod.rs` — module exports for Lex.
- `GIDO/src/lex/types.rs` — `LexContract`, `LexArtifact`, `LexTest`, `LexConstraints`, `LexFinding`, `LexVerificationReport`, and supporting enums.
- `GIDO/src/lex/contract.rs` — contract parsing, serialization, canonical regeneration helpers.
- `GIDO/src/lex/report.rs` — report formatting and summary helpers.
- `GIDO/src/lex/constraints.rs` — import scanning and contract-scope file classification.
- `GIDO/src/lex/artifacts.rs` — Rust-first artifact extraction and public API extraction.
- `GIDO/src/lex/gate.rs` — explicit verification pipeline for `lex check` and reusable service entry points.
- `GIDO/src/lex/adapters/mod.rs` — adapter exports.
- `GIDO/src/lex/adapters/spec.rs` — contract generation from `spec validate`.
- `GIDO/tests/lex_contract.rs` — contract parsing/regeneration tests.
- `GIDO/tests/lex_cli.rs` — top-level `gido lex` CLI registration/help tests.
- `GIDO/tests/lex_gate.rs` — gate behavior tests.
- `GIDO/tests/lex_spec_adapter.rs` — `spec validate` + contract generation tests.
- `GIDO/tests/fixtures/lex/valid_contract.lex.toml` — parser fixture.
- `GIDO/tests/fixtures/lex/invalid_contract.lex.toml` — parser failure fixture.
- `GIDO/tests/fixtures/lex/rust_auth.rs` — Rust artifact-verification fixture.
- `GIDO/tests/fixtures/lex/rust_auth_contract.lex.toml` — paired contract fixture.

### Modified files
- `GIDO/src/lib.rs` — export `lex` module.
- `GIDO/src/gido_paths.rs` — add `contracts_dir()` and `contract_file()`.
- `GIDO/src/commands/spec/validate.rs` — call `SpecAdapter` after successful markdown validation.
- `GIDO/src/cli.rs` — add `lex` command group.
- `GIDO/src/main.rs` — route `lex` command handler.
- `GIDO/src/commands/mod.rs` — export the new `lex` command module.
- `.gido/hooks/git/pre-commit.sh` — append Lex execution to the local repo git pre-commit source script managed by `code_quality::install_git_hooks` for this slice.

### Existing files to consult while implementing
- `GIDO/src/compliance/constitution.rs`
- `GIDO/src/mapping/types.rs`
- `GIDO/src/mapping/scanner.rs`
- `GIDO/src/analyzers/treesitter.rs`
- `GIDO/src/commands/code.rs`
- `GIDO/src/commands/spec/new.rs`
- `GIDO/src/commands/spec/validate.rs`

---

### Task 1: Add the Lex module skeleton and contract paths

**Files:**
- Create: `GIDO/src/lex/mod.rs`
- Create: `GIDO/src/lex/types.rs`
- Create: `GIDO/src/lex/contract.rs`
- Create: `GIDO/src/lex/report.rs`
- Modify: `GIDO/src/lib.rs`
- Modify: `GIDO/src/gido_paths.rs`
- Test: `GIDO/tests/lex_contract.rs`

- [ ] **Step 1: Write the failing test**

```rust
use gido::gido_paths;
use gido::lex::contract::{parse_contract, serialize_contract};

#[test]
fn lex_contract_round_trip_preserves_core_fields() {
    let input = r#"
[meta]
spec_id = "user-auth"
spec_version = "1.0.0"
contract_version = "1.0.0"
tier = "mvp"
languages = ["rust"]

[artifacts]
"G-SFR-AUTH-003" = { type = "function", name = "generate_token", returns = "Result<Token, AuthError>", verified_by = "syn:fn_sig" }

[tests]
"G-SFR-AUTH-003" = { required = true, name = "test_generate_token", source = "spec" }

[constraints]
forbidden_artifacts = true
max_tier = "mvp"
tests_required = true
no_hardcoded_secrets = true
forbidden_imports = ["diesel"]
required_patterns = ["result_type"]
"#;

    let contract = parse_contract(input).expect("contract should parse");
    let output = serialize_contract(&contract).expect("contract should serialize");

    assert!(output.contains("spec_id = \"user-auth\""));
    assert!(output.contains("verified_by = \"syn:fn_sig\""));
    assert!(gido_paths::contracts_dir().ends_with(".gido/contracts"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_contract lex_contract_round_trip_preserves_core_fields -- --nocapture
```

Expected: FAIL with unresolved import errors for `gido::lex::*` and missing `contracts_dir()`.

- [ ] **Step 3: Write minimal implementation**

Add the module export in `GIDO/src/lib.rs`:
```rust
pub mod lex;
```

Add the new path helpers in `GIDO/src/gido_paths.rs`:
```rust
pub fn contracts_dir() -> PathBuf {
    gido_dir().join("contracts")
}

pub fn contract_file(spec_id: &str) -> PathBuf {
    contracts_dir().join(format!("{spec_id}.lex.toml"))
}
```

Add minimal module wiring in `GIDO/src/lex/mod.rs`:
```rust
pub mod contract;
pub mod report;
pub mod types;
```

Add the core types in `GIDO/src/lex/types.rs`:
```rust
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LexContract {
    pub meta: LexMeta,
    #[serde(default)]
    pub artifacts: BTreeMap<String, LexArtifact>,
    #[serde(default)]
    pub tests: BTreeMap<String, LexTest>,
    pub constraints: LexConstraints,
    #[serde(default)]
    pub overshoot_whitelist: LexWhitelist,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LexMeta {
    pub spec_id: String,
    pub spec_version: String,
    pub contract_version: String,
    pub tier: String,
    pub languages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LexArtifact {
    #[serde(rename = "type")]
    pub artifact_type: String,
    pub name: Option<String>,
    pub method: Option<String>,
    pub path: Option<String>,
    pub returns: Option<String>,
    pub verified_by: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LexTest {
    pub required: bool,
    pub name: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LexConstraints {
    pub forbidden_artifacts: bool,
    pub max_tier: String,
    pub tests_required: bool,
    pub no_hardcoded_secrets: bool,
    #[serde(default)]
    pub forbidden_imports: Vec<String>,
    #[serde(default)]
    pub required_patterns: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LexWhitelist {
    #[serde(default)]
    pub functions: Vec<String>,
}
```

Add parse/serialize helpers in `GIDO/src/lex/contract.rs`:
```rust
use super::types::LexContract;

pub fn parse_contract(content: &str) -> Result<LexContract, String> {
    toml::from_str(content).map_err(|e| format!("Failed to parse Lex contract: {}", e))
}

pub fn serialize_contract(contract: &LexContract) -> Result<String, String> {
    toml::to_string_pretty(contract)
        .map_err(|e| format!("Failed to serialize Lex contract: {}", e))
}
```

Add the canonical report model in `GIDO/src/lex/types.rs` (not a second summary type):
```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LexFindingKind {
    ArtifactMissing,
    ImportViolation,
    PublicOvershoot,
    ParseFailure,
    ContractMissing,
    TierTraceFailure,
    UnsupportedVerifier,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexFinding {
    pub kind: LexFindingKind,
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LexVerificationReport {
    pub failures: Vec<LexFinding>,
    pub warnings: Vec<LexFinding>,
}
```

- [ ] **Step 4: Run test to verify it passes**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_contract lex_contract_round_trip_preserves_core_fields -- --nocapture
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && git add src/lib.rs src/gido_paths.rs src/lex/mod.rs src/lex/types.rs src/lex/contract.rs src/lex/report.rs tests/lex_contract.rs && git commit -m "feat: add lex contract core"
```

### Task 2: Add explicit `gido lex check` command and CLI wiring

**Files:**
- Create: `GIDO/src/commands/lex.rs`
- Create: `GIDO/src/lex/gate.rs`
- Modify: `GIDO/src/commands/mod.rs`
- Modify: `GIDO/src/cli.rs`
- Modify: `GIDO/src/main.rs`
- Modify: `GIDO/src/lex/mod.rs`
- Test: `GIDO/tests/lex_cli.rs`

- [ ] **Step 1: Write the failing test**

```rust
use assert_cmd::cargo::cargo_bin_cmd;

#[test]
fn lex_check_command_is_registered_in_cli() {
    let mut cmd = cargo_bin_cmd!("gido");
    cmd.args(["lex", "check", "--help"]);
    let output = cmd.output().expect("command should run");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success(), "{:?}", output);
    assert!(stdout.contains("--staged"), "stdout was: {}", stdout);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_cli lex_check_command_is_registered_in_cli -- --nocapture
```

Expected: FAIL because CLI wiring is incomplete at this point (the `lex` subcommand and/or its supporting module wiring do not exist yet).

- [ ] **Step 3: Write minimal implementation**

Add `LexAction` and handler in `GIDO/src/commands/lex.rs`:
```rust
use clap::Subcommand;
use gido::lex::gate::run_lex_check;

#[derive(Subcommand, Clone)]
pub enum LexAction {
    Check {
        #[arg(long)]
        spec: Option<String>,
        #[arg(long)]
        staged: bool,
    },
}

pub fn handle_lex(action: LexAction) -> Result<(), String> {
    match action {
        LexAction::Check { spec, staged } => run_lex_check(spec.as_deref(), staged),
    }
}
```

Add CLI wiring in `GIDO/src/cli.rs` similar to other command groups:
```rust
Lex {
    #[command(subcommand)]
    action: crate::commands::lex::LexAction,
}
```

Export the new command from `GIDO/src/commands/mod.rs`:
```rust
pub mod lex;
```

Add dispatch in `GIDO/src/main.rs`:
```rust
cli::Commands::Lex { action } => {
    commands::lex::handle_lex(action).map_err(map_string_error)
}
```

Expand `GIDO/src/lex/mod.rs`:
```rust
pub mod gate;
```

Add a temporary gate entry point in `GIDO/src/lex/gate.rs`:
```rust
pub fn run_lex_check(spec: Option<&str>, staged: bool) -> Result<(), String> {
    let scope = spec.unwrap_or("all");
    println!("Running lex check for {} (staged={})", scope, staged);
    Ok(())
}
```

- [ ] **Step 4: Run test to verify it passes**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_cli lex_check_command_is_registered_in_cli -- --nocapture
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && git add src/commands/lex.rs src/commands/mod.rs src/cli.rs src/main.rs src/lex/mod.rs src/lex/gate.rs tests/lex_cli.rs && git commit -m "feat: add explicit lex check command"
```

### Task 3: Generate canonical Lex contracts from `spec validate`

> **Validation policy for this task:** because `GIDO/src/commands/spec/validate.rs` currently treats missing `requirements.md` leniently, this task tightens the behavior for every validate target handled in the loop. In the finished behavior for this slice, any spec directory selected for validation that lacks `requirements.md` MUST fail validation, and contract write failures MUST also fail validation.

**Files:**
- Create: `GIDO/src/lex/adapters/mod.rs`
- Create: `GIDO/src/lex/adapters/spec.rs`
- Modify: `GIDO/src/lex/mod.rs`
- Modify: `GIDO/src/commands/spec/validate.rs`
- Modify: `GIDO/src/lex/contract.rs`
- Test: `GIDO/tests/lex_spec_adapter.rs`

- [ ] **Step 1: Write the failing test**

```rust
use gido::lex::adapters::spec::build_contract_from_requirements_md;

#[test]
fn spec_adapter_builds_contract_from_frontmatter_and_requirement_ids() {
    let requirements = r#"---
spec_id: "user-auth"
version: "2.3.1"
tier: "core"
status: "draft"
---

🟢 **[G-SFR-AUTH-003]** MVP
WHEN 사용자가 유효한 자격증명을 제출하면,
시스템은 JWT 토큰을 MUST 발급한다
"#;

    let contract = build_contract_from_requirements_md("user-auth", requirements)
        .expect("contract should build");

    assert_eq!(contract.meta.spec_id, "user-auth");
    assert_eq!(contract.meta.spec_version, "2.3.1");
    assert_eq!(contract.meta.tier, "core");
    assert!(contract.tests.contains_key("G-SFR-AUTH-003"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_spec_adapter spec_adapter_builds_contract_from_frontmatter_and_requirement_ids -- --nocapture
```

Expected: FAIL with unresolved module/function errors.

- [ ] **Step 3: Write minimal implementation**

Add adapter exports in `GIDO/src/lex/adapters/mod.rs`:
```rust
pub mod spec;
```

Expand `GIDO/src/lex/mod.rs`:
```rust
pub mod adapters;
```

Add `build_contract_from_requirements_md` in `GIDO/src/lex/adapters/spec.rs` using a **local, library-safe parser**. Do not depend on `src/commands/*` from the Lex library layer.

**Input contract for this helper:** this function does **not** replace `validate_spec_content`. It assumes the caller already decided the markdown is acceptable for contract generation. Its job in the first slice is to extract frontmatter, requirement IDs, and tier hints from already-validated or otherwise accepted markdown; it is allowed to be more permissive than the CLI validator, but it must be deterministic for the same input.
```rust
use crate::lex::types::{LexArtifact, LexConstraints, LexContract, LexMeta, LexTest, LexWhitelist};
use regex::Regex;
use std::collections::BTreeMap;

pub fn build_contract_from_requirements_md(
    default_spec_id: &str,
    requirements_md: &str,
) -> Result<LexContract, String> {
    let meta = parse_requirements_frontmatter(default_spec_id, requirements_md)?;
    let requirement_ids = extract_requirement_ids(requirements_md);
    let max_tier = meta.tier.clone().or_else(|| infer_max_tier(requirements_md)).unwrap_or_else(|| "mvp".to_string());
    let mut tests = BTreeMap::new();
    let mut artifacts = BTreeMap::new();

    for req_id in requirement_ids {
        tests.insert(
            req_id.clone(),
            LexTest {
                required: true,
                name: format!("test_{}", req_id.to_lowercase().replace('-', "_")),
                source: "spec".to_string(),
            },
        );

        artifacts.insert(
            req_id.clone(),
            LexArtifact {
                artifact_type: "requirement".to_string(),
                name: Some(req_id),
                method: None,
                path: None,
                returns: None,
                verified_by: "trace:requirement_id".to_string(),
            },
        );
    }

    Ok(LexContract {
        meta: LexMeta {
            spec_id: meta.spec_id,
            spec_version: meta.version.clone(),
            contract_version: meta.version.clone(),
            tier: max_tier.clone(),
            languages: vec!["rust".to_string()],
        },
        artifacts,
        tests,
        constraints: LexConstraints {
            forbidden_artifacts: true,
            max_tier,
            tests_required: true,
            no_hardcoded_secrets: true,
            forbidden_imports: Vec::new(),
            required_patterns: Vec::new(),
        },
        overshoot_whitelist: LexWhitelist::default(),
    })
}

struct RequirementsMeta {
    spec_id: String,
    version: String,
    tier: Option<String>,
}

fn parse_requirements_frontmatter(default_spec_id: &str, content: &str) -> Result<RequirementsMeta, String> {
    let mut spec_id = default_spec_id.to_string();
    let mut version = "1.0.0".to_string();
    let mut tier = None;

    if let Some(rest) = content.strip_prefix("---") {
        if let Some(end_idx) = rest.find("---") {
            let frontmatter = &rest[..end_idx];
            for line in frontmatter.lines() {
                let line = line.trim();
                if let Some((key, value)) = line.split_once(':') {
                    let value = value.trim().trim_matches('"').trim_matches('\'');
                    match key.trim() {
                        "spec_id" => spec_id = value.to_string(),
                        "version" => version = value.to_string(),
                        "tier" => tier = Some(value.to_lowercase()),
                        _ => {}
                    }
                }
            }
        }
    }

    Ok(RequirementsMeta { spec_id, version, tier })
}

fn extract_requirement_ids(content: &str) -> Vec<String> {
    let re = Regex::new(r"G-[A-Z]{2,}(?:-[A-Z0-9]+)*-\d+").unwrap();
    re.find_iter(content)
        .map(|m| m.as_str().to_string())
        .collect::<Vec<_>>()
}

fn infer_max_tier(content: &str) -> Option<String> {
    let order = [("RFP", "rfp"), ("Product", "product"), ("Core", "core"), ("MVP", "mvp")];
    for (needle, tier) in order {
        if content.contains(needle) {
            return Some(tier.to_string());
        }
    }
    None
}
```

Add file writing helper in `GIDO/src/lex/contract.rs`:
```rust
use std::fs;
use crate::gido_paths;
use super::types::LexContract;

pub fn write_contract(contract: &LexContract) -> Result<(), String> {
    if std::env::var("GIDO_LEX_WRITE_FAIL").ok().as_deref() == Some("1") {
        return Err("Failed to write contract: injected failure".to_string());
    }

    fs::create_dir_all(gido_paths::contracts_dir())
        .map_err(|e| format!("Failed to create contracts dir: {}", e))?;
    let content = serialize_contract(contract)?;
    fs::write(gido_paths::contract_file(&contract.meta.spec_id), content)
        .map_err(|e| format!("Failed to write contract: {}", e))
}
```

Refactor `GIDO/src/commands/spec/validate.rs` so validated spec metadata stays available after scoring, and treat missing `requirements.md` for an explicitly requested spec as a validation failure. Then hook contract generation after `all_passed` succeeds:
```rust
let mut validated_specs: Vec<(String, String)> = Vec::new();

for spec_dir in specs {
    let spec_name = spec_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();
    let req_path = spec_dir.join("requirements.md");

    if !req_path.exists() {
        println!("\n  {} {} - requirements.md 없음", "⚠".yellow(), spec_name);
        all_passed = false;
        continue;
    }

    let content = fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;
    let result = validate_spec_content(&content, strict);
    total_score += result.score;
    total_specs += 1;

    println!("\n  {} {}", "📜".cyan(), spec_name.bold());
    println!("    점수: {}/100", colorize_score(result.score));

    if !result.errors.is_empty() {
        all_passed = false;
        println!("    {}", "오류:".red());
        for err in &result.errors {
            println!("      {} {}", "✗".red(), err);
        }
    }

    if !result.warnings.is_empty() {
        if strict {
            all_passed = false;
        }
        println!("    {}", "경고:".yellow());
        for warn in &result.warnings {
            println!("      {} {}", "⚠".yellow(), warn);
        }
    }

    if result.errors.is_empty() && result.warnings.is_empty() {
        println!("    {} 검증 통과", "✓".green());
    }

    if result.errors.is_empty() && (!strict || result.warnings.is_empty()) {
        validated_specs.push((spec_name.clone(), content.clone()));
    }
}

if all_passed {
    for (spec_name, content) in &validated_specs {
        let contract = gido::lex::adapters::spec::build_contract_from_requirements_md(
            spec_name,
            content,
        )?;
        gido::lex::contract::write_contract(&contract)?;
    }
}
```

- [ ] **Step 4: Run test to verify it passes**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_spec_adapter spec_adapter_builds_contract_from_frontmatter_and_requirement_ids -- --nocapture
```

Expected: PASS.

- [ ] **Step 4a: Add integration coverage for real validate flow**

```rust
use assert_cmd::cargo::cargo_bin_cmd;
use std::fs;
use tempfile::tempdir;

#[test]
fn validate_command_writes_contract_for_valid_spec() {
    let temp = tempdir().unwrap();
    let spec_dir = temp.path().join(".gido").join("specs").join("user-auth");
    fs::create_dir_all(&spec_dir).unwrap();
    fs::write(
        spec_dir.join("requirements.md"),
        r#"---
spec_id: "user-auth"
version: "2.3.1"
tier: "core"
status: "draft"
---

## Context
- Current State: 인증 API가 아직 구현되지 않았다.
- Related Files: `src/auth.rs`

### Security
- G-SER-AUTH-001: 토큰은 로그에 노출되어서는 안 된다.

GIVEN 사용자가 유효한 자격증명을 제공했고
WHEN 사용자가 로그인을 요청하면,
THEN 시스템은 토큰을 반환해야 한다.

🟢 **[G-SFR-AUTH-003]** MVP
WHEN 사용자가 유효한 자격증명을 제출하면,
시스템은 JWT 토큰을 MUST 발급한다
"#,
    )
    .unwrap();

    let mut cmd = cargo_bin_cmd!("gido");
    cmd.current_dir(temp.path()).args(["spec", "validate", "user-auth"]);
    cmd.assert().success();

    let contract_path = temp.path().join(".gido/contracts/user-auth.lex.toml");
    assert!(contract_path.exists());
}
```

- [ ] **Step 4b: Run validate integration test to verify it passes**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_spec_adapter validate_command_writes_contract_for_valid_spec -- --nocapture
```

Expected: PASS.

- [ ] **Step 4c: Add failure-policy coverage for missing requirements and contract write failure**

```rust
use assert_cmd::cargo::cargo_bin_cmd;
use std::fs;
use tempfile::tempdir;

#[test]
fn validate_command_fails_when_selected_spec_has_no_requirements_md() {
    let temp = tempdir().unwrap();
    let spec_dir = temp.path().join(".gido").join("specs").join("user-auth");
    fs::create_dir_all(&spec_dir).unwrap();

    let mut cmd = cargo_bin_cmd!("gido");
    cmd.current_dir(temp.path()).args(["spec", "validate", "user-auth"]);
    cmd.assert().failure();
}

#[test]
fn validate_command_fails_when_contract_write_fails() {
    let temp = tempdir().unwrap();
    let specs_dir = temp.path().join(".gido").join("specs").join("user-auth");
    fs::create_dir_all(&specs_dir).unwrap();
    fs::write(
        specs_dir.join("requirements.md"),
        r#"---
spec_id: "user-auth"
version: "1.0.0"
tier: "mvp"
status: "draft"
---

## Context
- Current State: none
- Related Files: `src/auth.rs`

### Security
- G-SER-AUTH-001: 로그 노출 금지

GIVEN 사용자가 자격증명을 제공했고
WHEN 로그인을 요청하면,
THEN 시스템은 토큰을 반환해야 한다.

🟢 **[G-SFR-AUTH-003]** MVP
WHEN 사용자가 유효한 자격증명을 제출하면,
시스템은 JWT 토큰을 MUST 발급한다
"#,
    )
    .unwrap();

    std::env::set_var("GIDO_LEX_WRITE_FAIL", "1");
    let mut cmd = cargo_bin_cmd!("gido");
    cmd.current_dir(temp.path()).args(["spec", "validate", "user-auth"]);
    cmd.assert().failure();
    std::env::remove_var("GIDO_LEX_WRITE_FAIL");
}
```

- [ ] **Step 4d: Run failure-policy tests to verify they pass**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_spec_adapter validate_command_fails_when_selected_spec_has_no_requirements_md validate_command_fails_when_contract_write_fails -- --nocapture
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && git add src/lex/mod.rs src/lex/adapters/mod.rs src/lex/adapters/spec.rs src/lex/contract.rs src/commands/spec/validate.rs tests/lex_spec_adapter.rs && git commit -m "feat: generate lex contracts from spec validation"
```

### Task 4: Implement minimal contract-integrity verification and public-surface overshoot detection

> **Scope note for this task:** this is deliberately narrower than the long-term Lex design. In the first slice, `trace:requirement_id` verifies contract integrity (the contract has a traceable test entry for the requirement) rather than proving source-code artifact existence. Source-code verification in this phase is limited to Rust public-function existence for `syn:fn_sig` artifacts plus public-surface overshoot detection.

**Files:**
- Create: `GIDO/src/lex/artifacts.rs`
- Modify: `GIDO/src/lex/gate.rs`
- Modify: `GIDO/src/lex/types.rs`
- Test: `GIDO/tests/lex_gate.rs`
- Fixture: `GIDO/tests/fixtures/lex/rust_auth.rs`
- Fixture: `GIDO/tests/fixtures/lex/rust_auth_contract.lex.toml`

- [ ] **Step 1: Write the failing test**

```rust
use gido::lex::contract::parse_contract;
use gido::lex::gate::verify_contract_against_file;

#[test]
fn gate_reports_missing_public_function_and_public_overshoot() {
    let contract = parse_contract(include_str!("fixtures/lex/rust_auth_contract.lex.toml"))
        .expect("fixture contract should parse");
    let source = include_str!("fixtures/lex/rust_auth.rs");

    let report = verify_contract_against_file(&contract, "src/auth.rs", source)
        .expect("verification should run");

    assert!(report.failures.iter().any(|f| f.detail.contains("G-SFR-AUTH-003")));
    assert!(report.warnings.iter().any(|f| f.detail.contains("health_check")));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_gate gate_reports_missing_public_function_and_public_overshoot -- --nocapture
```

Expected: FAIL with missing verifier functions.

- [ ] **Step 3: Write minimal implementation**

Extend the canonical report types in `GIDO/src/lex/types.rs` if not already present from Task 1, and use structured findings everywhere:
```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LexFindingKind {
    ArtifactMissing,
    ImportViolation,
    PublicOvershoot,
    ParseFailure,
    ContractMissing,
    TierTraceFailure,
    UnsupportedVerifier,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexFinding {
    pub kind: LexFindingKind,
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LexVerificationReport {
    pub failures: Vec<LexFinding>,
    pub warnings: Vec<LexFinding>,
}
```

Add Rust verifier in `GIDO/src/lex/artifacts.rs`:
```rust
use syn::{parse_file, Item, Visibility};
use crate::lex::types::{LexContract, LexFinding, LexFindingKind, LexVerificationReport};

pub fn verify_rust_contract(path: &str, source: &str, contract: &LexContract) -> Result<LexVerificationReport, String> {
    let file = parse_file(source).map_err(|e| format!("Failed to parse Rust file {}: {}", path, e))?;
    let mut public_functions = Vec::new();

    for item in &file.items {
        if let Item::Fn(func) = item {
            let name = func.sig.ident.to_string();
            if matches!(func.vis, Visibility::Public(_)) {
                public_functions.push(name);
            }
        }
    }

    let mut report = LexVerificationReport::default();

    for (req_id, artifact) in &contract.artifacts {
        match artifact.verified_by.as_str() {
            "trace:requirement_id" => {
                if !contract.tests.contains_key(req_id) {
                    report.failures.push(LexFinding {
                        kind: LexFindingKind::ArtifactMissing,
                        detail: format!("missing traceable test for requirement: {}", req_id),
                    });
                }
            }
            "syn:fn_sig" => {
                if let Some(name) = &artifact.name {
                    if !public_functions.iter().any(|f| f == name) {
                        report.failures.push(LexFinding {
                            kind: LexFindingKind::ArtifactMissing,
                            detail: format!("artifact missing for {}: {}", req_id, name),
                        });
                    }
                }
            }
            other => {
                report.warnings.push(LexFinding {
                    kind: LexFindingKind::UnsupportedVerifier,
                    detail: format!("unsupported verifier backend: {}", other),
                });
            }
        }
    }

    for function in public_functions {
        if !contract.overshoot_whitelist.functions.contains(&function)
            && !contract.artifacts.values().any(|a| a.name.as_deref() == Some(function.as_str()))
        {
            report.warnings.push(LexFinding {
                kind: LexFindingKind::PublicOvershoot,
                detail: format!("public overshoot: {}", function),
            });
        }
    }

    Ok(report)
}
```

Add gate function in `GIDO/src/lex/gate.rs`:
```rust
use crate::lex::artifacts::verify_rust_contract;
use crate::lex::types::{LexContract, LexVerificationReport};

pub fn verify_contract_against_file(
    contract: &LexContract,
    path: &str,
    source: &str,
) -> Result<LexVerificationReport, String> {
    verify_rust_contract(path, source, contract)
}
```

- [ ] **Step 4: Run test to verify it passes**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_gate gate_reports_missing_public_function_and_public_overshoot -- --nocapture
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && git add src/lex/types.rs src/lex/artifacts.rs src/lex/gate.rs tests/lex_gate.rs tests/fixtures/lex/rust_auth.rs tests/fixtures/lex/rust_auth_contract.lex.toml && git commit -m "feat: add rust lex artifact verification"
```

### Task 5: Add contract-scope parse handling

**Files:**
- Modify: `GIDO/src/lex/gate.rs`
- Test: `GIDO/tests/lex_gate.rs`

- [ ] **Step 1: Write the failing test**

```rust
use gido::lex::gate::classify_parse_failure;
use gido::lex::types::{LexArtifact, LexConstraints, LexContract, LexMeta, LexWhitelist};
use std::collections::BTreeMap;

#[test]
fn parse_failure_is_blocking_for_contract_target_files() {
    let mut artifacts = BTreeMap::new();
    artifacts.insert(
        "G-SFR-AUTH-003".to_string(),
        LexArtifact {
            artifact_type: "function".to_string(),
            name: Some("generate_token".to_string()),
            method: None,
            path: Some("src/auth.rs".to_string()),
            returns: None,
            verified_by: "syn:fn_sig".to_string(),
        },
    );
    let contract = LexContract {
        meta: LexMeta {
            spec_id: "user-auth".to_string(),
            spec_version: "1.0.0".to_string(),
            contract_version: "1.0.0".to_string(),
            tier: "mvp".to_string(),
            languages: vec!["rust".to_string()],
        },
        artifacts,
        tests: BTreeMap::new(),
        constraints: LexConstraints {
            forbidden_artifacts: true,
            max_tier: "mvp".to_string(),
            tests_required: true,
            no_hardcoded_secrets: true,
            forbidden_imports: vec![],
            required_patterns: vec![],
        },
        overshoot_whitelist: LexWhitelist::default(),
    };

    let result = classify_parse_failure(&contract, "src/auth.rs");
    assert_eq!(result, "block");
}
```

- [ ] **Step 2: Run test to verify it fails**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_gate parse_failure_is_blocking_for_contract_target_files -- --nocapture
```

Expected: FAIL because the classifier does not exist.

- [ ] **Step 3: Write minimal implementation**

Add classifier and report-aware parse handling in `GIDO/src/lex/gate.rs`:
```rust
pub fn classify_parse_failure(contract: &crate::lex::types::LexContract, path: &str) -> &'static str {
    let is_contract_target = contract.artifacts.values().any(|artifact| artifact.path.as_deref() == Some(path));
    if is_contract_target {
        "block"
    } else {
        "warn"
    }
}
```

- [ ] **Step 4: Run test to verify it passes**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_gate parse_failure_is_blocking_for_contract_target_files -- --nocapture
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && git add src/lex/gate.rs tests/lex_gate.rs && git commit -m "feat: add lex parse-failure policy"
```

### Task 6: Add explicit report formatting and heuristic import detection

> **Scope note for this task:** the first slice uses a heuristic import detector, not a full parser-backed import analyzer. The implementation should be explicit about that limitation in naming and comments so nobody mistakes it for complete language-aware import verification.

**Files:**
- Create: `GIDO/src/lex/constraints.rs`
- Modify: `GIDO/src/lex/report.rs`
- Test: `GIDO/tests/lex_gate.rs`

- [ ] **Step 1: Write the failing tests**

```rust
use gido::lex::constraints::maybe_has_forbidden_import;
use gido::lex::report::format_report;
use gido::lex::types::{LexFinding, LexFindingKind, LexVerificationReport};

#[test]
fn format_report_labels_findings_by_kind() {
    let report = LexVerificationReport {
        failures: vec![LexFinding {
            kind: LexFindingKind::ArtifactMissing,
            detail: "artifact missing for G-SFR-AUTH-003: generate_token".to_string(),
        }],
        warnings: vec![LexFinding {
            kind: LexFindingKind::PublicOvershoot,
            detail: "health_check".to_string(),
        }],
    };

    let output = format_report(&report);
    assert!(output.contains("artifact issue:"), "{}", output);
    assert!(output.contains("public overshoot:"), "{}", output);
}

#[test]
fn heuristic_import_detector_matches_basic_rust_and_python_patterns() {
    let rust_source = "use diesel::prelude::*;";
    let py_source = "from sqlx import connect";

    assert!(maybe_has_forbidden_import(rust_source, "diesel"));
    assert!(maybe_has_forbidden_import(py_source, "sqlx"));
    assert!(!maybe_has_forbidden_import("pub fn ok() {}", "diesel"));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_gate format_report_labels_findings_by_kind heuristic_import_detector_matches_basic_rust_and_python_patterns -- --nocapture
```

Expected: FAIL because `format_report` and `maybe_has_forbidden_import` do not yet exist.

- [ ] **Step 3: Write minimal implementation**

Add `format_report` in `GIDO/src/lex/report.rs` and format from controlled finding kinds, not arbitrary strings:
```rust
use crate::lex::types::{LexFindingKind, LexVerificationReport};

pub fn format_report(report: &LexVerificationReport) -> String {
    let entries = report
        .failures
        .iter()
        .chain(report.warnings.iter())
        .map(|finding| match finding.kind {
            LexFindingKind::ArtifactMissing => format!("artifact issue: {}", finding.detail),
            LexFindingKind::ImportViolation => format!("import issue: {}", finding.detail),
            LexFindingKind::PublicOvershoot => format!("public overshoot: {}", finding.detail),
            LexFindingKind::ParseFailure => format!("parse failure: {}", finding.detail),
            LexFindingKind::ContractMissing => format!("contract missing: {}", finding.detail),
            LexFindingKind::TierTraceFailure => format!("tier trace failure: {}", finding.detail),
            LexFindingKind::UnsupportedVerifier => format!("unsupported verifier: {}", finding.detail),
        })
        .collect::<Vec<_>>();

    format!(
        "Lex Report: failures={}, warnings={}, entries={:?}",
        report.failures.len(),
        report.warnings.len(),
        entries
    )
}
```

Add a **heuristic** import constraint scanner in `GIDO/src/lex/constraints.rs` and name it accordingly so the limitation is visible at call sites:
```rust
pub fn maybe_has_forbidden_import(source: &str, import_name: &str) -> bool {
    let rust_use = format!("use {}", import_name);
    let rust_path = format!("use {}::", import_name);
    let ts_from_double = format!("from \"{}\"", import_name);
    let ts_from_single = format!("from '{}'", import_name);
    let py_import = format!("import {}", import_name);
    let py_from = format!("from {} import", import_name);

    source.contains(&rust_use)
        || source.contains(&rust_path)
        || source.contains(&ts_from_double)
        || source.contains(&ts_from_single)
        || source.contains(&py_import)
        || source.contains(&py_from)
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_gate format_report_labels_findings_by_kind heuristic_import_detector_matches_basic_rust_and_python_patterns -- --nocapture
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && git add src/lex/report.rs src/lex/constraints.rs tests/lex_gate.rs && git commit -m "feat: add lex reporting and heuristic import detection"
```

### Task 7: Add real git pre-commit integration and final-staged Lex execution

**Files:**
- Modify: `.gido/hooks/git/pre-commit.sh`
- Read for integration context: `GIDO/src/code_quality/scheduler.rs`
- Read for integration context: `GIDO/src/commands/quality_gates.rs`
- Read for integration context: `GIDO/src/commands/init.rs`
- Test: `GIDO/tests/lex_gate.rs`

> **Boundary for this task:** in the first slice, edit the real shell hook directly because that is the installed source of truth. Only add `GIDO/src/lex/adapters/hook.rs` later if hook content generation is actually centralized in Rust; do not create dead helper code in this task.

- [ ] **Step 1: Write the failing test**

```rust
use std::fs;

#[test]
fn pre_commit_hook_runs_lex_after_sync_block() {
    let hook = fs::read_to_string("../.gido/hooks/git/pre-commit.sh").expect("hook should exist");
    let marker_pos = hook.find("# 2. Skills sync").expect("skills sync marker should exist");
    let lex_pos = hook.find("gido lex check --staged").expect("lex command should exist");
    assert!(lex_pos > marker_pos, "lex must run after the sync section");
}
```

- [ ] **Step 2: Run test to verify it fails**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_gate pre_commit_hook_runs_lex_after_sync_block -- --nocapture
```

Expected: FAIL because the current pre-commit hook does not yet contain a Lex invocation after the sync block.

- [ ] **Step 3: Write minimal implementation**

Integrate Lex into the local repo git-hook path by editing `.gido/hooks/git/pre-commit.sh`, which is the source used by `code_quality::install_git_hooks` for `.git/hooks/pre-commit` in this slice. Do **not** expand this task to plugin marketplace hook assets or other installer layers yet.

Insert the Lex block **after** the skills sync and `git add skills/` step so Lex evaluates the final staged set:
```sh
# 3. Lex check (final staged state)
gido lex check --staged || exit 1
```

- [ ] **Step 4: Run test to verify it passes**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_gate pre_commit_hook_runs_lex_after_sync_block -- --nocapture
```

Expected: PASS.

- [ ] **Step 4a: Add installer-path regression test**

```rust
use gido::code_quality::GitHook;

#[test]
fn pre_commit_installer_still_targets_repo_hook_source() {
    let pre_commit = GitHook::PreCommit.source_path();
    assert!(pre_commit.ends_with(".gido/hooks/git/pre-commit.sh"));
}
```

- [ ] **Step 4b: Run installer-path regression test**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_gate pre_commit_installer_still_targets_repo_hook_source -- --nocapture
```

Expected: PASS, confirming scheduler/init still point at `.gido/hooks/git/pre-commit.sh`.

- [ ] **Step 5: Commit**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven && git add .gido/hooks/git/pre-commit.sh GIDO/tests/lex_gate.rs && git commit -m "feat: add lex git hook integration"
```

### Task 8: Stabilize formatter claim boundaries without changing the report model

**Files:**
- Modify: `GIDO/tests/lex_spec_adapter.rs`
- Modify: `GIDO/tests/lex_gate.rs`
- Modify: `GIDO/src/lex/gate.rs`
- Modify: `GIDO/src/lex/types.rs`

- [ ] **Step 1: Write the failing test**

```rust
use gido::lex::report::format_report;
use gido::lex::types::{LexFinding, LexFindingKind, LexVerificationReport};

#[test]
fn tdd_first_is_not_claimed_as_proven_by_static_report() {
    let report = LexVerificationReport {
        failures: vec![LexFinding {
            kind: LexFindingKind::ArtifactMissing,
            detail: "artifact missing for G-SFR-AUTH-003: generate_token".to_string(),
        }],
        warnings: vec![LexFinding {
            kind: LexFindingKind::PublicOvershoot,
            detail: "health_check".to_string(),
        }],
    };
    let output = format_report(&report);
    assert!(!output.contains("tests first proven"));
    assert!(!output.contains("logical correctness proven"));
    assert!(!output.contains("private overshoot proven"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_gate tdd_first_is_not_claimed_as_proven_by_static_report -- --nocapture
```

Expected: FAIL until report/message vocabulary is stabilized.

- [ ] **Step 3: Write minimal implementation**

Keep the structured `LexVerificationReport` model unchanged and restrict only the formatter vocabulary.

Ensure no formatter or gate message claims any of the following strings:
```text
"tests first proven"
"logical correctness proven"
"private overshoot proven"
```

If any message constructors exist, keep them scoped to:
- artifact existence
- import violation
- public-surface overshoot
- parse failure policy
- contract presence
- tier trace failure

- [ ] **Step 4: Run test to verify it passes**

Run:
```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test lex_gate tdd_first_is_not_claimed_as_proven_by_static_report -- --nocapture
```

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && git add src/lex/gate.rs src/lex/types.rs tests/lex_gate.rs tests/lex_spec_adapter.rs && git commit -m "test: lock lex claim boundaries"
```

---

## Self-Review

### Spec coverage
- Contract storage/types/pathing: covered by Task 1.
- Explicit runnable entry point (`gido lex check`): covered by Task 2.
- Canonical contract writer via `spec validate`, including stricter failure semantics for all selected validate targets in this slice: covered by Task 3.
- Minimal contract-integrity verification, Rust public-function existence checks, and public-surface overshoot detection: covered by Task 4.
- Parse-failure policy: covered by Task 5.
- Explicit report formatting and heuristic import detection: covered by Task 6.
- Git pre-commit enforcement on the real installed shell hook path: covered by Task 7.
- Claim-boundary stabilization to match the design’s actual proof strength: covered by Task 8.

### Placeholder scan
- No `TBD`, `TODO`, or “similar to Task N” references remain.
- Every task includes exact file paths, a test, command, expected result, implementation code, and commit command.

### Type consistency
- Core types are introduced in Task 1 and reused consistently in later tasks.
- `LexVerificationReport` is introduced in Task 1 and reused in Tasks 4, 6, and 8.
- `gido lex check` is introduced in Task 2 and reused in Task 7 hook installation.

### Scope note
- This plan intentionally targets the first implementable slice grounded in repo reality.
- The first verifier is **minimal contract-integrity + Rust public-surface verification**: contract requirement IDs must align with contract test entries, Rust `pub fn` existence is checked for `syn:fn_sig`, and public-surface overshoot is checked before framework-specific endpoint verification. This slice does **not** prove requirement-to-symbol trace completeness.
- Parse-failure blocking is only authoritative for contract-target files whose path is present in the contract; artifacts without `path` metadata fall back to warning behavior in this first slice.
- Constitution-result bridging is deferred until an end-to-end failing integration test demands it.
- Non-Rust analyzers, route extraction beyond Rust/Axum, and broad report consumers are staged behind the core verifier instead of being built first.
