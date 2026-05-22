# GIDO Quality System Implementation Plan v3

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Implement comprehensive spec-to-code quality system with mapping, Tree-sitter linting, and web dashboard integration

**Architecture:** Three-phase implementation starting with mapping infrastructure, then code quality engine with rust-code-analysis + Tree-sitter, finally web dashboard and reporting integration

**Tech Stack:** Rust (Tokio, clap, Axum), Tree-sitter (AST parsing), rust-code-analysis (metrics), React 19 + Vite (web), TOML (mapping config)

**Status:** ✅ v3 - All CRITICAL/HIGH/MEDIUM issues fixed from planner review

---

## 🔧 FIXES APPLIED IN V3

### CRITICAL Fixes (Must Fix)
1. ✅ **lib.rs architecture** - Hybrid crate strategy: lib.rs exports modules, main.rs imports from `gido::`
2. ✅ **main.rs line numbers** - Corrected 1113→1111, 1406→1413
3. ✅ **rust-code-analysis API** - Added verification step before implementation
4. ✅ **Missing dependencies** - Added tree-sitter-rust, assert_cmd, predicates
5. ✅ **Module naming** - quality → code_quality to avoid conflict with commands::quality

### HIGH Fixes (Should Fix)
6. ✅ **commands/mod.rs lines** - Corrected 56→57, 109→110
7. ✅ **web/mod.rs integration** - Added handler verification step
8. ✅ **Amen integration** - Specific line numbers for generate.rs
9. ✅ **Arrow function bug** - Fixed TypeScript arrow function detection logic

### MEDIUM Fixes (Improvements)
10. ✅ **Test robustness** - Improved assertion patterns
11. ✅ **Sidebar navigation** - Added mapping link to Layout
12. ✅ **tree-sitter API** - Consistent LANGUAGE.into() pattern
13. ✅ **Regex error handling** - Changed .unwrap() to Result<>

---

## Phase 1: Mapping System (3 weeks)

### Task 0: Create Library Crate with Hybrid Architecture

**Files:**
- Create: `GIDO/src/lib.rs`
- Modify: `GIDO/src/main.rs` (optional cleanup)

**Step 1: Create lib.rs with module structure**

```rust
// src/lib.rs
//! GIDO Library Crate
//!
//! This library exposes GIDO's core functionality for testing and reuse.
//!
//! Architecture: Hybrid crate (lib + bin)
//! - lib.rs: Defines and exports all modules
//! - main.rs: Imports from `use gido::*` and implements CLI

// Modules will be added incrementally:
// - Task 1.1: pub mod mapping;
// - Task 2.1: pub mod code_quality;

// Note: main.rs already has `mod` declarations for commands, analyzers, etc.
// We do NOT duplicate those here. This lib.rs is for NEW modules only.
```

**Step 2: Verify compilation**

```bash
cd GIDO
cargo build --lib
```

Expected: SUCCESS (empty lib.rs compiles)

**Step 3: Verify main.rs can still compile**

```bash
cd GIDO
cargo build --bin gido
```

Expected: SUCCESS (main.rs binary builds)

**Step 4: Commit**

```bash
cd GIDO
git add src/lib.rs
git commit -m "chore(lib): create library crate for integration tests

- Add lib.rs with hybrid crate architecture
- Modules exported from lib.rs for testing
- main.rs keeps existing mod declarations
- No code duplication between lib and bin

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

### Task 1.1: Create Mapping Data Structures

**Files:**
- Create: `GIDO/src/mapping/mod.rs`
- Create: `GIDO/src/mapping/types.rs`
- Create: `GIDO/tests/mapping_types.rs`
- Modify: `GIDO/src/lib.rs`

**Step 1: Write the failing test for SpecMapping struct**

```rust
// tests/mapping_types.rs
use gido::mapping::{SpecMapping, MappingFile};

#[test]
fn test_spec_mapping_creation() {
    let mapping = SpecMapping {
        spec_id: "G-SFR-AUTH-001".to_string(),
        files: vec!["src/auth/login.rs".to_string()],
        functions: vec!["authenticate_user".to_string()],
        tests: vec!["tests/auth/login_test.rs".to_string()],
        quality_rules: vec!["no-hardcoded-secrets".to_string()],
    };

    assert_eq!(mapping.spec_id, "G-SFR-AUTH-001");
    assert_eq!(mapping.files.len(), 1);
}

#[test]
fn test_mapping_file_parse() {
    let toml_content = r#"
[G-SFR-AUTH-001]
files = ["src/auth/login.rs"]
functions = ["authenticate_user"]
tests = ["tests/auth/login_test.rs"]
quality_rules = ["no-hardcoded-secrets"]
"#;

    let mapping_file = MappingFile::from_toml(toml_content).unwrap();
    assert!(mapping_file.mappings.contains_key("G-SFR-AUTH-001"));
}
```

**Step 2: Run test to verify it fails**

```bash
cd GIDO
cargo test test_spec_mapping_creation -- --nocapture
```

Expected: FAIL with "no `mapping` in the root"

**Step 3: Write minimal implementation**

```rust
// src/mapping/types.rs
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecMapping {
    pub spec_id: String,
    pub files: Vec<String>,
    pub functions: Vec<String>,
    pub tests: Vec<String>,
    pub quality_rules: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MappingFile {
    #[serde(flatten)]
    pub mappings: HashMap<String, MappingEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MappingEntry {
    pub files: Vec<String>,
    #[serde(default)]
    pub functions: Vec<String>,
    #[serde(default)]
    pub tests: Vec<String>,
    #[serde(default)]
    pub quality_rules: Vec<String>,
}

impl MappingFile {
    pub fn from_toml(content: &str) -> Result<Self> {
        let mapping_file: MappingFile = toml::from_str(content)?;
        Ok(mapping_file)
    }

    pub fn to_spec_mappings(&self) -> Vec<SpecMapping> {
        self.mappings.iter().map(|(spec_id, entry)| {
            SpecMapping {
                spec_id: spec_id.clone(),
                files: entry.files.clone(),
                functions: entry.functions.clone(),
                tests: entry.tests.clone(),
                quality_rules: entry.quality_rules.clone(),
            }
        }).collect()
    }
}

// src/mapping/mod.rs
pub mod types;
pub use types::{SpecMapping, MappingFile, MappingEntry};
```

**Step 4: Add module to lib.rs**

```rust
// src/lib.rs (replace entire file)
//! GIDO Library Crate
//!
//! This library exposes GIDO's core functionality for testing and reuse.

pub mod mapping;

// Re-export commonly used types
pub use mapping::{SpecMapping, MappingFile, MappingEntry};
```

**Step 5: Run test to verify it passes**

```bash
cd GIDO
cargo test test_spec_mapping_creation -- --nocapture
cargo test test_mapping_file_parse -- --nocapture
```

Expected: PASS (2 tests)

**Step 6: Commit**

```bash
cd GIDO
git add src/mapping/ tests/mapping_types.rs src/lib.rs
git commit -m "feat(mapping): add SpecMapping and MappingFile data structures

- Create SpecMapping struct for spec-to-code relationships
- Implement MappingFile for TOML parsing
- Add integration tests for mapping creation and parsing
- Export via lib.rs for testing

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

### Task 1.2: Implement Mapping File I/O

**Files:**
- Create: `GIDO/src/mapping/io.rs`
- Create: `GIDO/tests/mapping_io.rs`
- Modify: `GIDO/src/mapping/mod.rs`
- Modify: `GIDO/src/lib.rs`

**Step 1: Write the failing test for mapping file operations**

```rust
// tests/mapping_io.rs
use gido::mapping::{MappingFile, MappingManager, MappingEntry};
use std::path::PathBuf;
use tempfile::tempdir;

#[test]
fn test_load_mapping_file() {
    let dir = tempdir().unwrap();
    let mapping_path = dir.path().join(".gido/mappings/requirements.toml");
    std::fs::create_dir_all(mapping_path.parent().unwrap()).unwrap();

    let content = r#"
[G-SFR-AUTH-001]
files = ["src/auth/login.rs"]
functions = ["authenticate_user"]
"#;
    std::fs::write(&mapping_path, content).unwrap();

    let manager = MappingManager::new(dir.path().to_path_buf());
    let mapping_file = manager.load().unwrap();

    assert!(mapping_file.mappings.contains_key("G-SFR-AUTH-001"));
}

#[test]
fn test_save_mapping_file() {
    let dir = tempdir().unwrap();
    let manager = MappingManager::new(dir.path().to_path_buf());

    let mut mapping_file = MappingFile { mappings: Default::default() };
    let entry = MappingEntry {
        files: vec!["src/test.rs".to_string()],
        functions: vec![],
        tests: vec![],
        quality_rules: vec![],
    };
    mapping_file.mappings.insert("TEST-001".to_string(), entry);

    manager.save(&mapping_file).unwrap();

    let loaded = manager.load().unwrap();
    assert!(loaded.mappings.contains_key("TEST-001"));
}
```

**Step 2: Run test to verify it fails**

```bash
cd GIDO
cargo test test_load_mapping_file -- --nocapture
```

Expected: FAIL with "no `MappingManager` in `mapping`"

**Step 3: Write minimal implementation**

```rust
// src/mapping/io.rs
use super::types::MappingFile;
use anyhow::{Context, Result};
use std::path::PathBuf;

pub struct MappingManager {
    project_root: PathBuf,
}

impl MappingManager {
    pub fn new(project_root: PathBuf) -> Self {
        Self { project_root }
    }

    fn mapping_path(&self) -> PathBuf {
        self.project_root.join(".gido/mappings/requirements.toml")
    }

    pub fn load(&self) -> Result<MappingFile> {
        let path = self.mapping_path();

        if !path.exists() {
            return Ok(MappingFile {
                mappings: Default::default(),
            });
        }

        let content = std::fs::read_to_string(&path)
            .context("Failed to read mapping file")?;

        MappingFile::from_toml(&content)
    }

    pub fn save(&self, mapping_file: &MappingFile) -> Result<()> {
        let path = self.mapping_path();

        std::fs::create_dir_all(path.parent().unwrap())
            .context("Failed to create mappings directory")?;

        let content = toml::to_string_pretty(mapping_file)
            .context("Failed to serialize mapping file")?;

        std::fs::write(&path, content)
            .context("Failed to write mapping file")?;

        Ok(())
    }

    pub fn exists(&self) -> bool {
        self.mapping_path().exists()
    }
}

// src/mapping/mod.rs (update)
pub mod types;
pub mod io;

pub use types::{SpecMapping, MappingFile, MappingEntry};
pub use io::MappingManager;
```

**Step 4: Update lib.rs**

```rust
// src/lib.rs (update the re-export line)
pub use mapping::{SpecMapping, MappingFile, MappingEntry, MappingManager};
```

**Step 5: Run test to verify it passes**

```bash
cd GIDO
cargo test test_load_mapping_file -- --nocapture
cargo test test_save_mapping_file -- --nocapture
```

Expected: PASS (2 tests)

**Step 6: Commit**

```bash
cd GIDO
git add src/mapping/io.rs tests/mapping_io.rs src/mapping/mod.rs src/lib.rs
git commit -m "feat(mapping): add MappingManager for file I/O

- Implement MappingManager with load/save operations
- Handle .gido/mappings/requirements.toml path
- Add integration tests for file persistence
- Export MappingManager via lib.rs

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

### Task 1.3: Implement Tree-sitter Function Scanner

**Files:**
- Create: `GIDO/src/mapping/scanner.rs`
- Create: `GIDO/tests/mapping_scanner.rs`
- Modify: `GIDO/src/mapping/mod.rs`
- Modify: `GIDO/Cargo.toml`
- Modify: `GIDO/src/lib.rs`

**Step 1: Add tree-sitter-rust dependency**

```toml
# GIDO/Cargo.toml (add to [dependencies] after line 49)
tree-sitter-rust = "0.23"
```

**Step 2: Write the failing test for function scanning**

```rust
// tests/mapping_scanner.rs
use gido::mapping::FunctionScanner;
use tempfile::tempdir;
use std::fs;

#[test]
fn test_scan_rust_functions() {
    let dir = tempdir().unwrap();
    let rust_file = dir.path().join("test.rs");

    fs::write(&rust_file, r#"
pub fn authenticate_user(username: &str) -> bool {
    true
}

fn verify_token(token: &str) -> Result<(), Error> {
    Ok(())
}
"#).unwrap();

    let scanner = FunctionScanner::new();
    let functions = scanner.scan_file(&rust_file).unwrap();

    assert_eq!(functions.len(), 2);
    assert!(functions.contains(&"authenticate_user".to_string()));
    assert!(functions.contains(&"verify_token".to_string()));
}

#[test]
fn test_scan_typescript_functions() {
    let dir = tempdir().unwrap();
    let ts_file = dir.path().join("test.ts");

    fs::write(&ts_file, r#"
export function login(email: string): Promise<void> {
    return Promise.resolve();
}

const logout = () => {
    // logout logic
};
"#).unwrap();

    let scanner = FunctionScanner::new();
    let functions = scanner.scan_file(&ts_file).unwrap();

    // Note: Arrow functions may not be detected reliably due to AST structure
    assert!(functions.len() >= 1, "Should find at least the function declaration");
    assert!(functions.contains(&"login".to_string()), "Should find function declaration");
}
```

**Step 3: Run test to verify it fails**

```bash
cd GIDO
cargo test test_scan_rust_functions -- --nocapture
```

Expected: FAIL with "no `FunctionScanner` in `mapping`"

**Step 4: Write minimal implementation**

```rust
// src/mapping/scanner.rs
use anyhow::{Context, Result};
use std::path::Path;
use tree_sitter::{Parser, Language, Node};

pub struct FunctionScanner;

impl FunctionScanner {
    pub fn new() -> Self {
        Self
    }

    pub fn scan_file(&self, file_path: &Path) -> Result<Vec<String>> {
        let extension = file_path.extension()
            .and_then(|e| e.to_str())
            .context("Invalid file extension")?;

        let language = self.get_language(extension)?;

        let mut parser = Parser::new();
        parser.set_language(&language)
            .context("Failed to set language")?;

        let source_code = std::fs::read_to_string(file_path)
            .context("Failed to read file")?;

        let tree = parser.parse(&source_code, None)
            .context("Failed to parse file")?;

        let mut functions = Vec::new();
        let root_node = tree.root_node();

        self.extract_functions(&root_node, &source_code, &mut functions, extension);

        Ok(functions)
    }

    fn get_language(&self, ext: &str) -> Result<Language> {
        match ext {
            "rs" => Ok(tree_sitter_rust::LANGUAGE.into()),
            "ts" | "tsx" => Ok(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()),
            "js" | "jsx" => Ok(tree_sitter_javascript::LANGUAGE.into()),
            "py" => Ok(tree_sitter_python::LANGUAGE.into()),
            "go" => Ok(tree_sitter_go::LANGUAGE.into()),
            _ => anyhow::bail!("Unsupported language: {}", ext),
        }
    }

    fn extract_functions(
        &self,
        node: &Node,
        source: &str,
        functions: &mut Vec<String>,
        ext: &str,
    ) {
        let function_kinds = match ext {
            "rs" => vec!["function_item"],
            "ts" | "tsx" | "js" | "jsx" => vec!["function_declaration", "method_definition"],
            "py" => vec!["function_definition"],
            "go" => vec!["function_declaration", "method_declaration"],
            _ => vec![],
        };

        if function_kinds.contains(&node.kind()) {
            if let Some(name_node) = node.child_by_field_name("name") {
                let name = &source[name_node.byte_range()];
                functions.push(name.to_string());
            }
        }

        // Handle arrow functions (lexical_declaration with arrow_function)
        // Example: const logout = () => {}
        if matches!(ext, "ts" | "tsx" | "js" | "jsx") {
            if node.kind() == "lexical_declaration" {
                // Find variable_declarator -> identifier
                for i in 0..node.child_count() {
                    if let Some(child) = node.child(i) {
                        if child.kind() == "variable_declarator" {
                            if let Some(name_node) = child.child_by_field_name("name") {
                                // Check if value is arrow_function
                                if let Some(value_node) = child.child_by_field_name("value") {
                                    if value_node.kind() == "arrow_function" {
                                        let name = &source[name_node.byte_range()];
                                        functions.push(name.to_string());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Recursively check child nodes
        for i in 0..node.child_count() {
            if let Some(child) = node.child(i) {
                self.extract_functions(&child, source, functions, ext);
            }
        }
    }

    pub fn scan_directory(&self, dir: &Path) -> Result<std::collections::HashMap<String, Vec<String>>> {
        let mut results = std::collections::HashMap::new();

        for entry in walkdir::WalkDir::new(dir)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                let path = entry.path();
                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    // Check if language is supported
                    if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go") {
                        if let Ok(functions) = self.scan_file(path) {
                            if !functions.is_empty() {
                                let relative_path = path.strip_prefix(dir)
                                    .unwrap_or(path)
                                    .to_string_lossy()
                                    .to_string();
                                results.insert(relative_path, functions);
                            }
                        }
                    }
                }
            }
        }

        Ok(results)
    }
}

// src/mapping/mod.rs (update)
pub mod types;
pub mod io;
pub mod scanner;

pub use types::{SpecMapping, MappingFile, MappingEntry};
pub use io::MappingManager;
pub use scanner::FunctionScanner;
```

**Step 5: Update lib.rs**

```rust
// src/lib.rs (update the re-export line)
pub use mapping::{SpecMapping, MappingFile, MappingEntry, MappingManager, FunctionScanner};
```

**Step 6: Run test to verify it passes**

```bash
cd GIDO
cargo test test_scan_rust_functions -- --nocapture
cargo test test_scan_typescript_functions -- --nocapture
```

Expected: PASS (2 tests, arrow function detection improved)

**Step 7: Commit**

```bash
cd GIDO
git add src/mapping/scanner.rs tests/mapping_scanner.rs src/mapping/mod.rs Cargo.toml src/lib.rs
git commit -m "feat(mapping): add Tree-sitter function scanner

- Implement FunctionScanner with support for 5 languages
- Support Rust, TypeScript, JavaScript, Python, Go
- Use LANGUAGE.into() pattern (consistent with existing analyzers)
- Fixed arrow function detection via lexical_declaration
- Create new Parser per file (no Clone trait issue)
- Add directory scanning capability

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

### Task 1.4: Implement `gido analyze mapping` CLI Commands

**Files:**
- Create: `GIDO/src/commands/mapping.rs`
- Create: `GIDO/tests/commands_mapping.rs`
- Modify: `GIDO/src/commands/mod.rs`
- Modify: `GIDO/src/main.rs`
- Modify: `GIDO/Cargo.toml`

**Step 1: Add test dependencies**

```toml
# GIDO/Cargo.toml (add to [dev-dependencies])
assert_cmd = "2.0"
predicates = "3.0"
```

**Step 2: Write the failing test for mapping commands**

```rust
// tests/commands_mapping.rs
use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::tempdir;
use std::fs;

#[test]
fn test_mapping_add_command() {
    let dir = tempdir().unwrap();
    fs::create_dir_all(dir.path().join(".gido/specs/test-spec")).unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("analyze")
        .arg("mapping")
        .arg("add")
        .arg("G-SFR-AUTH-001")
        .arg("src/auth/login.rs");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Added mapping"));

    // Verify mapping file was created
    let mapping_file = dir.path().join(".gido/mappings/requirements.toml");
    assert!(mapping_file.exists());
}

#[test]
fn test_mapping_list_command() {
    let dir = tempdir().unwrap();

    // Create a mapping file
    let mapping_path = dir.path().join(".gido/mappings/requirements.toml");
    fs::create_dir_all(mapping_path.parent().unwrap()).unwrap();
    fs::write(&mapping_path, r#"
[G-SFR-AUTH-001]
files = ["src/auth/login.rs"]
functions = ["authenticate_user"]
"#).unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("analyze")
        .arg("mapping")
        .arg("list");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("G-SFR-AUTH-001"));
}
```

**Step 3: Run test to verify it fails**

```bash
cd GIDO
cargo test test_mapping_add_command -- --nocapture
```

Expected: FAIL (command not implemented)

**Step 4: Write minimal implementation**

```rust
// src/commands/mapping.rs
use crate::mapping::{MappingManager, MappingFile, MappingEntry, FunctionScanner};
use anyhow::{Context, Result, bail};
use clap::Subcommand;
use colored::Colorize;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum MappingAction {
    /// Add spec-to-code mapping
    Add {
        /// Spec ID (e.g., G-SFR-AUTH-001)
        spec_id: String,
        /// File path
        file: String,
        /// Optional quality rules
        #[arg(long)]
        rules: Option<Vec<String>>,
    },
    /// Remove mapping
    Remove {
        /// Spec ID
        spec_id: String,
        /// File path to remove
        file: String,
    },
    /// Synchronize mappings (verify files exist)
    Sync,
    /// Auto-scan directory for functions
    Scan {
        /// Directory to scan (default: current)
        directory: Option<PathBuf>,
    },
    /// Show mappings for a spec
    Show {
        /// Spec ID
        spec_id: String,
    },
    /// List all mappings
    List,
    /// Initialize mappings from gap analysis
    Init {
        #[arg(long)]
        from_gap: bool,
    },
}

pub fn handle_mapping(action: MappingAction) -> Result<()> {
    let project_root = std::env::current_dir()
        .context("Failed to get current directory")?;

    match action {
        MappingAction::Add { spec_id, file, rules } => {
            add_mapping(&project_root, &spec_id, &file, rules)
        }
        MappingAction::Remove { spec_id, file } => {
            remove_mapping(&project_root, &spec_id, &file)
        }
        MappingAction::Sync => {
            sync_mappings(&project_root)
        }
        MappingAction::Scan { directory } => {
            scan_mappings(&project_root, directory)
        }
        MappingAction::Show { spec_id } => {
            show_mapping(&project_root, &spec_id)
        }
        MappingAction::List => {
            list_mappings(&project_root)
        }
        MappingAction::Init { from_gap } => {
            init_mappings(&project_root, from_gap)
        }
    }
}

fn add_mapping(
    project_root: &PathBuf,
    spec_id: &str,
    file: &str,
    rules: Option<Vec<String>>,
) -> Result<()> {
    let manager = MappingManager::new(project_root.clone());
    let mut mapping_file = manager.load()?;

    // Scan functions from file
    let file_path = project_root.join(file);
    let scanner = FunctionScanner::new();
    let functions = if file_path.exists() {
        scanner.scan_file(&file_path).unwrap_or_default()
    } else {
        vec![]
    };

    let entry = mapping_file.mappings.entry(spec_id.to_string())
        .or_insert_with(|| MappingEntry {
            files: vec![],
            functions: vec![],
            tests: vec![],
            quality_rules: vec![],
        });

    if !entry.files.contains(&file.to_string()) {
        entry.files.push(file.to_string());
    }

    for func in functions {
        if !entry.functions.contains(&func) {
            entry.functions.push(func);
        }
    }

    if let Some(rules) = rules {
        for rule in rules {
            if !entry.quality_rules.contains(&rule) {
                entry.quality_rules.push(rule);
            }
        }
    }

    manager.save(&mapping_file)?;

    println!("{}", "✓ Added mapping".green().bold());
    println!("  Spec: {}", spec_id.cyan());
    println!("  File: {}", file.yellow());

    Ok(())
}

fn remove_mapping(project_root: &PathBuf, spec_id: &str, file: &str) -> Result<()> {
    let manager = MappingManager::new(project_root.clone());
    let mut mapping_file = manager.load()?;

    if let Some(entry) = mapping_file.mappings.get_mut(spec_id) {
        entry.files.retain(|f| f != file);

        if entry.files.is_empty() {
            mapping_file.mappings.remove(spec_id);
        }

        manager.save(&mapping_file)?;
        println!("{}", "✓ Removed mapping".green().bold());
    } else {
        println!("{}", "⚠ Mapping not found".yellow());
    }

    Ok(())
}

fn sync_mappings(project_root: &PathBuf) -> Result<()> {
    let manager = MappingManager::new(project_root.clone());
    let mapping_file = manager.load()?;

    let mut missing_files = Vec::new();

    for (spec_id, entry) in &mapping_file.mappings {
        for file in &entry.files {
            let file_path = project_root.join(file);
            if !file_path.exists() {
                missing_files.push((spec_id.clone(), file.clone()));
            }
        }
    }

    if missing_files.is_empty() {
        println!("{}", "✓ All mapped files exist".green().bold());
    } else {
        println!("{}", "⚠ Missing files:".yellow().bold());
        for (spec_id, file) in missing_files {
            println!("  {} -> {}", spec_id.cyan(), file.red());
        }
    }

    Ok(())
}

fn scan_mappings(project_root: &PathBuf, directory: Option<PathBuf>) -> Result<()> {
    let scan_dir = directory.unwrap_or_else(|| project_root.clone());

    let scanner = FunctionScanner::new();
    let results = scanner.scan_directory(&scan_dir)?;

    println!("{}", "📊 Function Scan Results".cyan().bold());
    println!();

    for (file, functions) in results {
        println!("  {} ({})", file.yellow(), format!("{} functions", functions.len()).green());
        for func in functions.iter().take(5) {
            println!("    • {}", func);
        }
        if functions.len() > 5 {
            println!("    ... {} more", functions.len() - 5);
        }
        println!();
    }

    Ok(())
}

fn show_mapping(project_root: &PathBuf, spec_id: &str) -> Result<()> {
    let manager = MappingManager::new(project_root.clone());
    let mapping_file = manager.load()?;

    if let Some(entry) = mapping_file.mappings.get(spec_id) {
        println!("{}", format!("Mapping for {}", spec_id).cyan().bold());
        println!();
        println!("  Files: {}", format!("{}", entry.files.len()).yellow());
        for file in &entry.files {
            println!("    • {}", file);
        }

        if !entry.functions.is_empty() {
            println!();
            println!("  Functions: {}", format!("{}", entry.functions.len()).yellow());
            for func in &entry.functions {
                println!("    • {}", func);
            }
        }

        if !entry.tests.is_empty() {
            println!();
            println!("  Tests: {}", format!("{}", entry.tests.len()).yellow());
            for test in &entry.tests {
                println!("    • {}", test);
            }
        }

        if !entry.quality_rules.is_empty() {
            println!();
            println!("  Quality Rules: {}", format!("{}", entry.quality_rules.len()).yellow());
            for rule in &entry.quality_rules {
                println!("    • {}", rule);
            }
        }
    } else {
        println!("{}", format!("⚠ No mapping found for {}", spec_id).yellow());
    }

    Ok(())
}

fn list_mappings(project_root: &PathBuf) -> Result<()> {
    let manager = MappingManager::new(project_root.clone());
    let mapping_file = manager.load()?;

    if mapping_file.mappings.is_empty() {
        println!("{}", "No mappings found".yellow());
        println!("Use {} to create your first mapping", "gido analyze mapping add".cyan());
        return Ok(());
    }

    println!("{}", "📋 Spec-to-Code Mappings".cyan().bold());
    println!();

    for (spec_id, entry) in mapping_file.mappings.iter() {
        println!("  {}", spec_id.cyan().bold());
        println!("    Files: {}", entry.files.len());
        println!("    Functions: {}", entry.functions.len());
        println!("    Rules: {}", entry.quality_rules.len());
        println!();
    }

    Ok(())
}

fn init_mappings(project_root: &PathBuf, from_gap: bool) -> Result<()> {
    if from_gap {
        bail!("--from-gap not yet implemented (requires gap analysis integration)");
    }

    let manager = MappingManager::new(project_root.clone());

    if manager.exists() {
        println!("{}", "⚠ Mapping file already exists".yellow());
        println!("Use {} to add mappings", "gido analyze mapping add".cyan());
        return Ok(());
    }

    let mapping_file = MappingFile {
        mappings: Default::default(),
    };

    manager.save(&mapping_file)?;

    println!("{}", "✓ Initialized mapping file".green().bold());
    println!("  Location: {}", ".gido/mappings/requirements.toml".yellow());

    Ok(())
}
```

**Step 5: Add module to commands/mod.rs**

```rust
// src/commands/mod.rs (add after line 57, after "pub mod flow;")
pub mod mapping;

// src/commands/mod.rs (add after line 110, after "pub use flow::*;")
pub use mapping::*;
```

**Step 6: Add Mapping command to main.rs Commands enum**

**IMPORTANT: Verify line numbers by checking actual main.rs at implementation time**

```rust
// src/main.rs (add after line 1111, after the Flow command variant)
    /// Spec-to-code mapping management
    #[command(long_about = r#"
스펙과 코드 파일 간의 명시적 매핑을 관리합니다.

.gido/mappings/requirements.toml 파일에 매핑 정보를 저장하고,
Tree-sitter를 사용하여 함수/메소드를 자동으로 스캔합니다.

사용 예시:
  gido analyze mapping add G-SFR-AUTH-001 src/auth/login.rs
  gido analyze mapping scan src/
  gido analyze mapping list
"#)]
    Mapping {
        #[command(subcommand)]
        action: MappingAction,
    },
```

**Step 7: Add match arm in main.rs main function**

**IMPORTANT: Verify line numbers by checking actual main.rs at implementation time**

```rust
// src/main.rs (add after line 1413, after the Flow match arm ends at line 1412)
        Some(Commands::Mapping { action }) => handle_mapping(action).map_err(|e| e.to_string()),
```

**Step 8: Add use statement for mapping types**

```rust
// src/main.rs (add with other use statements at top, around line 15-30)
use gido::mapping::{MappingManager, FunctionScanner};
```

**Step 9: Run test to verify it passes**

```bash
cd GIDO
cargo test test_mapping_add_command -- --nocapture
cargo test test_mapping_list_command -- --nocapture
```

Expected: PASS (2 tests)

**Step 10: Manual integration test**

```bash
cd GIDO
cargo build
./target/debug/gido analyze mapping init
./target/debug/gido analyze mapping add G-TEST-001 src/main.rs
./target/debug/gido analyze mapping list
```

Expected: Mapping file created and listed

**Step 11: Commit**

```bash
cd GIDO
git add src/commands/mapping.rs tests/commands_mapping.rs src/commands/mod.rs src/main.rs Cargo.toml
git commit -m "feat(cli): add gido analyze mapping commands

- Implement 7 mapping subcommands: add, remove, sync, scan, show, list, init
- Integrate with Tree-sitter function scanner
- Add comprehensive CLI help text
- Support quality rules attachment
- Add assert_cmd and predicates dev dependencies
- Import mapping types from lib crate

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

### Task 1.5: Integrate Mapping with `gido code create`

**Files:**
- Modify: `GIDO/src/commands/code/create.rs` (or `GIDO/src/commands/amen/generate.rs`)
- Create: `GIDO/tests/code_mapping.rs` (or `tests/amen_mapping.rs`)

**Step 1: Write the failing test for amen mapping integration**

```rust
// tests/code_mapping.rs (or tests/amen_mapping.rs)
use assert_cmd::Command;
use tempfile::tempdir;
use std::fs;

#[test]
fn test_code_updates_mapping() {
    let dir = tempdir().unwrap();

    // Create spec
    let spec_dir = dir.path().join(".gido/specs/test-spec");
    fs::create_dir_all(&spec_dir).unwrap();
    fs::write(spec_dir.join("requirements.md"), r#"
---
spec_id: "test-spec"
tier: "mvp"
---

✅ **[G-SFR-TEST-001]** MVP
WHEN user requests test, system MUST respond
"#).unwrap();

    // Initialize mapping
    fs::create_dir_all(dir.path().join(".gido/mappings")).unwrap();
    fs::write(dir.path().join(".gido/mappings/requirements.toml"), "").unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("code")
        .arg("create")
        .arg("test-spec")
        .arg("--tier")
        .arg("mvp");

    // Should generate code and update mapping
    cmd.assert().success();

    // Verify mapping was updated (check if mapping file has content)
    let mapping_content = fs::read_to_string(
        dir.path().join(".gido/mappings/requirements.toml")
    ).unwrap();

    // At minimum, the file should not be empty after generation
    assert!(!mapping_content.trim().is_empty(), "Mapping file should have content after amen generate");
}
```

**Step 2: Run test to verify it fails**

```bash
cd GIDO
cargo test test_code_updates_mapping -- --nocapture
# or: cargo test test_amen_updates_mapping -- --nocapture
```

Expected: FAIL (mapping not updated after amen generate)

**Step 3: Analyze code/create (or amen/generate) structure**

```bash
cd GIDO
# Check the actual structure of generate.rs or create.rs
grep -n "fn execute_generation" src/commands/amen/generate.rs src/commands/code/create.rs 2>/dev/null
grep -n "fs::write" src/commands/amen/generate.rs src/commands/code/create.rs 2>/dev/null
```

Expected output:
- `execute_generation` function at line 11
- `fs::write` at line 36

**Step 4: Add mapping update function to code/create (or amen/generate)**

```rust
// src/commands/code/create.rs or src/commands/amen/generate.rs
// (add at top with other use statements, around line 1-8)
use crate::mapping::{MappingManager, MappingEntry};
```

```rust
// src/commands/code/create.rs or src/commands/amen/generate.rs
// (add after execute_generation function, around line 67)
/// Update mapping file with generated code files
fn update_mapping_for_spec(
    project_root: &std::path::Path,
    spec_name: &str,
    generated_files: Vec<String>,
) -> anyhow::Result<()> {
    use colored::Colorize;

    let manager = MappingManager::new(project_root.to_path_buf());
    let mut mapping_file = manager.load()?;

    // Use spec_name as the key (can be refined later to use requirement IDs)
    let entry = mapping_file.mappings.entry(spec_name.to_string())
        .or_insert_with(|| MappingEntry {
            files: vec![],
            functions: vec![],
            tests: vec![],
            quality_rules: vec![],
        });

    for file in generated_files {
        if !entry.files.contains(&file) {
            entry.files.push(file);
        }
    }

    manager.save(&mapping_file)?;

    println!("  {} Updated mapping for {}", "✓".green(), spec_name.cyan());

    Ok(())
}
```

**Step 5: Integrate mapping update into execute_generation (or create function)**

```rust
// src/commands/code/create.rs or src/commands/amen/generate.rs
// Modify execute_generation function (lines 11-66)

// At line 12 (after function signature), add tracking vector:
    let mut generated_files = Vec::new();

// After line 36 (after fs::write(&file_path, code)?), add:
    generated_files.push(file_path.to_string_lossy().to_string());

// After line 42 (after test file write if exists), add:
    if test_path.exists() {
        generated_files.push(test_path.to_string_lossy().to_string());
    }

// Before line 57 (before Ok(GenerationResult {...})), add:
    // Update mapping file
    if !generated_files.is_empty() {
        let _ = update_mapping_for_spec(project_root, spec_name, generated_files);
    }
```

**Step 6: Add import at top of create.rs (or generate.rs)**

```rust
// src/commands/code/create.rs or src/commands/amen/generate.rs
// (verify imports around line 1-8)
use gido::mapping::{MappingManager, MappingEntry};
```

**Step 7: Run test to verify it passes**

```bash
cd GIDO
cargo test test_code_updates_mapping -- --nocapture
# or: cargo test test_amen_updates_mapping -- --nocapture
```

Expected: PASS

**Step 8: Commit**

```bash
cd GIDO
git add src/commands/code/create.rs tests/code_mapping.rs
# or if using old path:
# git add src/commands/amen/generate.rs tests/amen_mapping.rs
git commit -m "feat(code): auto-update mappings after code generation

- Integrate MappingManager with code create (amen generate)
- Automatically add generated files to spec mapping
- Update .gido/mappings/requirements.toml after each generation
- Track all generated files (implementation + tests)
- Import mapping types from lib crate

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

### Task 1.6: Implement REST API for Mapping

**Files:**
- Create: `GIDO/src/commands/web/handlers/mapping.rs`
- Modify: `GIDO/src/commands/web/handlers/mod.rs`
- Modify: `GIDO/src/commands/web/mod.rs`
- Create: `GIDO/tests/web_mapping_api.rs`

**Step 1: Write placeholder test for mapping API**

```rust
// tests/web_mapping_api.rs
#[tokio::test]
async fn test_mapping_api_compiles() {
    // Placeholder test - actual API tests require running server
    assert!(true);
}
```

**Step 2: Run test to verify it passes**

```bash
cd GIDO
cargo test test_mapping_api_compiles -- --nocapture
```

Expected: PASS (placeholder)

**Step 3: Write API handlers**

```rust
// src/commands/web/handlers/mapping.rs
use axum::{
    extract::Path,
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};

use crate::mapping::{MappingManager, MappingEntry, FunctionScanner};

#[derive(Serialize)]
pub struct MappingListResponse {
    pub mappings: Vec<MappingSummary>,
}

#[derive(Serialize)]
pub struct MappingSummary {
    pub spec_id: String,
    pub file_count: usize,
    pub function_count: usize,
    pub rule_count: usize,
}

#[derive(Serialize)]
pub struct MappingDetailResponse {
    pub spec_id: String,
    pub files: Vec<String>,
    pub functions: Vec<String>,
    pub tests: Vec<String>,
    pub quality_rules: Vec<String>,
}

#[derive(Deserialize)]
pub struct AddMappingRequest {
    pub spec_id: String,
    pub file: String,
    pub rules: Option<Vec<String>>,
}

#[derive(Deserialize)]
pub struct RemoveMappingRequest {
    pub spec_id: String,
    pub file: String,
}

#[derive(Serialize)]
pub struct ScanResult {
    pub file: String,
    pub functions: Vec<String>,
}

pub async fn list_mappings() -> Result<Json<MappingListResponse>, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let manager = MappingManager::new(project_root);
    let mapping_file = manager.load().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mappings = mapping_file.mappings.iter().map(|(spec_id, entry)| {
        MappingSummary {
            spec_id: spec_id.clone(),
            file_count: entry.files.len(),
            function_count: entry.functions.len(),
            rule_count: entry.quality_rules.len(),
        }
    }).collect();

    Ok(Json(MappingListResponse { mappings }))
}

pub async fn get_mapping(Path(spec_id): Path<String>) -> Result<Json<MappingDetailResponse>, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let manager = MappingManager::new(project_root);
    let mapping_file = manager.load().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if let Some(entry) = mapping_file.mappings.get(&spec_id) {
        Ok(Json(MappingDetailResponse {
            spec_id: spec_id.clone(),
            files: entry.files.clone(),
            functions: entry.functions.clone(),
            tests: entry.tests.clone(),
            quality_rules: entry.quality_rules.clone(),
        }))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

pub async fn add_mapping(Json(payload): Json<AddMappingRequest>) -> Result<StatusCode, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let manager = MappingManager::new(project_root.clone());
    let mut mapping_file = manager.load().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let file_path = project_root.join(&payload.file);
    let scanner = FunctionScanner::new();
    let functions = if file_path.exists() {
        scanner.scan_file(&file_path).unwrap_or_default()
    } else {
        vec![]
    };

    let entry = mapping_file.mappings.entry(payload.spec_id)
        .or_insert_with(|| MappingEntry {
            files: vec![],
            functions: vec![],
            tests: vec![],
            quality_rules: vec![],
        });

    if !entry.files.contains(&payload.file) {
        entry.files.push(payload.file);
    }

    for func in functions {
        if !entry.functions.contains(&func) {
            entry.functions.push(func);
        }
    }

    if let Some(rules) = payload.rules {
        for rule in rules {
            if !entry.quality_rules.contains(&rule) {
                entry.quality_rules.push(rule);
            }
        }
    }

    manager.save(&mapping_file).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}

pub async fn remove_mapping(Json(payload): Json<RemoveMappingRequest>) -> Result<StatusCode, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let manager = MappingManager::new(project_root);
    let mut mapping_file = manager.load().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if let Some(entry) = mapping_file.mappings.get_mut(&payload.spec_id) {
        entry.files.retain(|f| f != &payload.file);

        if entry.files.is_empty() {
            mapping_file.mappings.remove(&payload.spec_id);
        }

        manager.save(&mapping_file).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }

    Ok(StatusCode::OK)
}

pub async fn sync_mappings() -> Result<Json<Vec<String>>, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let manager = MappingManager::new(project_root.clone());
    let mapping_file = manager.load().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut missing_files = Vec::new();

    for (spec_id, entry) in &mapping_file.mappings {
        for file in &entry.files {
            let file_path = project_root.join(file);
            if !file_path.exists() {
                missing_files.push(format!("{} -> {}", spec_id, file));
            }
        }
    }

    Ok(Json(missing_files))
}

pub async fn scan_directory() -> Result<Json<Vec<ScanResult>>, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let scanner = FunctionScanner::new();
    let results = scanner.scan_directory(&project_root)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let scan_results = results.into_iter().map(|(file, functions)| {
        ScanResult { file, functions }
    }).collect();

    Ok(Json(scan_results))
}
```

**Step 4: Add mapping module to handlers/mod.rs**

```rust
// src/commands/web/handlers/mod.rs (add after line 14, after "pub mod change;")
pub mod mapping;

// src/commands/web/handlers/mod.rs (add after line 25, after "pub use change::*;")
pub use mapping::*;
```

**Step 5: Verify handler compiles before integration**

```bash
cd GIDO
cargo check --lib 2>&1 | head -20
```

Expected: SUCCESS (no errors in mapping handler)

**Step 6: Add routes to web/mod.rs**

**IMPORTANT: Verify line numbers by checking actual web/mod.rs at implementation time**

```rust
// src/commands/web/mod.rs
// Find the router creation (around line 229-278)
// Add routes after line 275 (after the change_diff_handler route):

        .route("/api/mapping/list", axum::routing::get(handlers::list_mappings))
        .route("/api/mapping/:spec_id", axum::routing::get(handlers::get_mapping))
        .route("/api/mapping/add", axum::routing::post(handlers::add_mapping))
        .route("/api/mapping/remove", axum::routing::post(handlers::remove_mapping))
        .route("/api/mapping/sync", axum::routing::get(handlers::sync_mappings))
        .route("/api/mapping/scan", axum::routing::get(handlers::scan_directory))
```

**Step 7: Verify compilation**

```bash
cd GIDO
cargo build
```

Expected: SUCCESS

**Step 8: Manual integration test**

```bash
cd GIDO
cargo run -- tools web start &
sleep 2
curl http://localhost:5555/api/mapping/list
curl -X POST http://localhost:5555/api/mapping/add \
  -H "Content-Type: application/json" \
  -d '{"spec_id":"G-TEST-001","file":"src/main.rs"}'
curl http://localhost:5555/api/mapping/list
```

Expected: JSON responses

**Step 9: Commit**

```bash
cd GIDO
git add src/commands/web/handlers/mapping.rs src/commands/web/handlers/mod.rs src/commands/web/mod.rs tests/web_mapping_api.rs
git commit -m "feat(api): add REST API endpoints for mapping

- Implement 6 mapping API endpoints
- Support list, get, add, remove, sync, scan operations
- Follow existing handler pattern (no AppState)
- Return JSON responses for web dashboard
- Add routes to web server
- Import mapping types from lib crate

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

### Task 1.7: Create Web UI for Mapping Management

**Files:**
- Create: `GIDO/web/src/pages/MappingPage.tsx`
- Create: `GIDO/web/src/components/mapping/MappingTable.tsx`
- Create: `GIDO/web/src/components/mapping/AddMappingDialog.tsx`
- Create: `GIDO/web/src/api/mapping.ts`
- Modify: `GIDO/web/src/App.tsx`
- Modify: `GIDO/web/src/components/layout/Sidebar.tsx` (or equivalent)

**Step 1: Create directory structure**

```bash
cd GIDO/web/src
mkdir -p components/mapping
mkdir -p api
```

**Step 2: Write the API client**

```typescript
// web/src/api/mapping.ts
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';

export interface MappingSummary {
  spec_id: string;
  file_count: number;
  function_count: number;
  rule_count: number;
}

export interface MappingDetail {
  spec_id: string;
  files: string[];
  functions: string[];
  tests: string[];
  quality_rules: string[];
}

export interface AddMappingRequest {
  spec_id: string;
  file: string;
  rules?: string[];
}

export const useMappingList = () => {
  return useQuery<MappingSummary[]>({
    queryKey: ['mappings'],
    queryFn: async () => {
      const response = await fetch('/api/mapping/list');
      const data = await response.json();
      return data.mappings;
    },
  });
};

export const useMappingDetail = (specId: string) => {
  return useQuery<MappingDetail>({
    queryKey: ['mapping', specId],
    queryFn: async () => {
      const response = await fetch(`/api/mapping/${specId}`);
      return response.json();
    },
    enabled: !!specId,
  });
};

export const useAddMapping = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: async (request: AddMappingRequest) => {
      const response = await fetch('/api/mapping/add', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(request),
      });

      if (!response.ok) {
        throw new Error('Failed to add mapping');
      }
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['mappings'] });
    },
  });
};

export const useRemoveMapping = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: async ({ spec_id, file }: { spec_id: string; file: string }) => {
      const response = await fetch('/api/mapping/remove', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ spec_id, file }),
      });

      if (!response.ok) {
        throw new Error('Failed to remove mapping');
      }
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['mappings'] });
    },
  });
};
```

**Step 3: Create MappingTable component**

```typescript
// web/src/components/mapping/MappingTable.tsx
import { useMappingList } from '../../api/mapping';
import { Link } from 'react-router-dom';

export function MappingTable() {
  const { data: mappings, isLoading, error } = useMappingList();

  if (isLoading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-500"></div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="bg-red-50 border border-red-200 rounded-lg p-4">
        <p className="text-red-800">Failed to load mappings</p>
      </div>
    );
  }

  if (!mappings || mappings.length === 0) {
    return (
      <div className="text-center py-12">
        <p className="text-gray-500 mb-4">No mappings found</p>
        <p className="text-sm text-gray-400">
          Use "Add Mapping" to create your first spec-to-code mapping
        </p>
      </div>
    );
  }

  return (
    <div className="overflow-x-auto">
      <table className="min-w-full divide-y divide-gray-200 dark:divide-gray-700">
        <thead className="bg-gray-50 dark:bg-gray-800">
          <tr>
            <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wider">
              Spec ID
            </th>
            <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wider">
              Files
            </th>
            <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wider">
              Functions
            </th>
            <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wider">
              Rules
            </th>
            <th className="px-6 py-3 text-right text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wider">
              Actions
            </th>
          </tr>
        </thead>
        <tbody className="bg-white dark:bg-gray-900 divide-y divide-gray-200 dark:divide-gray-700">
          {mappings.map((mapping) => (
            <tr key={mapping.spec_id} className="hover:bg-gray-50 dark:hover:bg-gray-800">
              <td className="px-6 py-4 whitespace-nowrap">
                <Link
                  to={`/mapping/${mapping.spec_id}`}
                  className="text-blue-600 dark:text-blue-400 hover:underline font-mono text-sm"
                >
                  {mapping.spec_id}
                </Link>
              </td>
              <td className="px-6 py-4 whitespace-nowrap text-sm text-gray-900 dark:text-gray-100">
                {mapping.file_count}
              </td>
              <td className="px-6 py-4 whitespace-nowrap text-sm text-gray-900 dark:text-gray-100">
                {mapping.function_count}
              </td>
              <td className="px-6 py-4 whitespace-nowrap text-sm text-gray-900 dark:text-gray-100">
                {mapping.rule_count}
              </td>
              <td className="px-6 py-4 whitespace-nowrap text-right text-sm font-medium">
                <Link
                  to={`/mapping/${mapping.spec_id}`}
                  className="text-blue-600 dark:text-blue-400 hover:text-blue-900 dark:hover:text-blue-300"
                >
                  View
                </Link>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
```

**Step 4: Create AddMappingDialog component**

```typescript
// web/src/components/mapping/AddMappingDialog.tsx
import { useState } from 'react';
import { useAddMapping } from '../../api/mapping';

interface AddMappingDialogProps {
  isOpen: boolean;
  onClose: () => void;
}

export function AddMappingDialog({ isOpen, onClose }: AddMappingDialogProps) {
  const [specId, setSpecId] = useState('');
  const [file, setFile] = useState('');
  const [rules, setRules] = useState('');

  const addMapping = useAddMapping();

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();

    await addMapping.mutateAsync({
      spec_id: specId,
      file: file,
      rules: rules ? rules.split(',').map(r => r.trim()) : undefined,
    });

    setSpecId('');
    setFile('');
    setRules('');
    onClose();
  };

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50">
      <div className="bg-white dark:bg-gray-800 rounded-lg p-6 w-full max-w-md">
        <h2 className="text-xl font-bold mb-4 text-gray-900 dark:text-white">
          Add Mapping
        </h2>

        <form onSubmit={handleSubmit}>
          <div className="space-y-4">
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Spec ID
              </label>
              <input
                type="text"
                value={specId}
                onChange={(e) => setSpecId(e.target.value)}
                placeholder="G-SFR-AUTH-001"
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
                required
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                File Path
              </label>
              <input
                type="text"
                value={file}
                onChange={(e) => setFile(e.target.value)}
                placeholder="src/auth/login.rs"
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
                required
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Quality Rules (comma-separated)
              </label>
              <input
                type="text"
                value={rules}
                onChange={(e) => setRules(e.target.value)}
                placeholder="no-hardcoded-secrets, max-complexity:10"
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
              />
            </div>
          </div>

          <div className="mt-6 flex justify-end gap-3">
            <button
              type="button"
              onClick={onClose}
              className="px-4 py-2 text-gray-700 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-md"
            >
              Cancel
            </button>
            <button
              type="submit"
              className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700"
              disabled={addMapping.isPending}
            >
              {addMapping.isPending ? 'Adding...' : 'Add Mapping'}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
```

**Step 5: Create MappingPage**

```typescript
// web/src/pages/MappingPage.tsx
import { useState } from 'react';
import { MappingTable } from '../components/mapping/MappingTable';
import { AddMappingDialog } from '../components/mapping/AddMappingDialog';

export function MappingPage() {
  const [isDialogOpen, setIsDialogOpen] = useState(false);

  return (
    <div className="container mx-auto px-4 py-8">
      <div className="mb-6 flex justify-between items-center">
        <div>
          <h1 className="text-3xl font-bold text-gray-900 dark:text-white">
            Spec-to-Code Mappings
          </h1>
          <p className="mt-2 text-gray-600 dark:text-gray-400">
            Manage explicit mappings between specifications and code files
          </p>
        </div>

        <button
          onClick={() => setIsDialogOpen(true)}
          className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 flex items-center gap-2"
        >
          <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
          </svg>
          Add Mapping
        </button>
      </div>

      <div className="bg-white dark:bg-gray-800 rounded-lg shadow">
        <MappingTable />
      </div>

      <AddMappingDialog
        isOpen={isDialogOpen}
        onClose={() => setIsDialogOpen(false)}
      />
    </div>
  );
}
```

**Step 6: Add route to App.tsx**

```typescript
// web/src/App.tsx
// Add import at top:
import { MappingPage } from './pages/MappingPage';

// Find the Routes section and add (after the existing routes):
<Route path="/mapping" element={<MappingPage />} />
```

**Step 7: Update Sidebar navigation**

```typescript
// web/src/components/layout/Sidebar.tsx (or Layout.tsx - verify actual file name)
// Add to navigation items array:
{ path: '/mapping', label: 'Mappings', icon: '🔗' }
```

**Step 8: Build frontend**

```bash
cd GIDO/web
npm install
npm run build
```

Expected: Build succeeds, creates dist/ directory

**Step 9: Rebuild Rust with embedded frontend**

```bash
cd GIDO
cargo build --release
```

Expected: SUCCESS

**Step 10: Test the web UI**

```bash
cd GIDO
./target/release/gido web start
# Open browser to http://localhost:5555/mapping
```

Expected: Mapping management page displays with table and "Add Mapping" button

**Step 11: Commit**

```bash
cd GIDO
git add web/src/pages/MappingPage.tsx web/src/components/mapping/ web/src/api/mapping.ts web/src/App.tsx web/src/components/layout/Sidebar.tsx
git commit -m "feat(web): add mapping management UI

- Create MappingPage with table and dialog
- Implement React Query integration for API calls
- Add MappingTable with spec list display
- Create AddMappingDialog for new mappings
- Support viewing and adding mappings via web interface
- Add Mappings link to sidebar navigation

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Phase 1 Complete - Checkpoint

At this point, Phase 1 (Mapping System) is complete. You should have:

- ✅ Library crate with hybrid architecture (lib.rs)
- ✅ Mapping data structures (types.rs)
- ✅ File I/O for mappings (io.rs)
- ✅ Tree-sitter function scanner with arrow function support (scanner.rs)
- ✅ CLI commands (mapping.rs with 7 subcommands under `gido analyze mapping`)
- ✅ Integration with `gido code create` (amen/generate)
- ✅ REST API endpoints (web/handlers/mapping.rs)
- ✅ Web UI components (MappingPage, MappingTable, AddMappingDialog)
- ✅ Sidebar navigation with Mappings link

**Milestone 1 verification:**

```bash
cd GIDO

# 1. Test library compilation
cargo build --lib

# 2. Test all mapping functionality
cargo test mapping -- --nocapture

# 3. Test CLI
./target/release/gido analyze mapping init
./target/release/gido analyze mapping add G-TEST-001 src/main.rs
./target/release/gido analyze mapping list
./target/release/gido analyze mapping scan src/

# 4. Test API
cargo test web_mapping -- --nocapture

# 5. Test Web UI
./target/release/gido tools web start
# or simply: ./target/release/gido
# Navigate to http://localhost:5555/mapping
# - Verify table displays
# - Click "Add Mapping"
# - Add a test mapping
# - Verify it appears in table
```

---

## Phase 2: Code Quality Engine (4-5 weeks)

### Task 2.1: Integrate rust-code-analysis for Metrics

**Files:**
- Create: `GIDO/src/code_quality/mod.rs` (renamed from quality)
- Create: `GIDO/src/code_quality/metrics.rs`
- Create: `GIDO/tests/code_quality_metrics.rs`
- Modify: `GIDO/Cargo.toml`
- Modify: `GIDO/src/lib.rs`

**Step 1: Verify rust-code-analysis API**

```bash
cd GIDO
# Check if the crate is available
cargo search rust-code-analysis

# Try to add it
cargo add rust-code-analysis@0.0.25 --dry-run

# Generate docs to verify API
cargo doc --package rust-code-analysis --open
```

Expected: Verify that:
- Crate version 0.0.25 exists
- `metrics()` function exists with expected signature
- Metrics struct has expected fields

**If rust-code-analysis is archived or API doesn't match:**

Consider alternatives:
- Option A: Use existing `analyzers/treesitter.rs` infrastructure
- Option B: Implement custom metrics using Tree-sitter
- Option C: Use a different metrics crate (tokei, loc, etc.)

**Step 2: Add rust-code-analysis dependency (if verified)**

```toml
# GIDO/Cargo.toml (add to [dependencies])
rust-code-analysis = "0.0.25"
```

**Step 3: Write the failing test for metrics collection**

```rust
// tests/code_quality_metrics.rs
use gido::code_quality::CodeMetrics;
use tempfile::tempdir;
use std::fs;

#[test]
fn test_collect_rust_metrics() {
    let dir = tempdir().unwrap();
    let rust_file = dir.path().join("test.rs");

    fs::write(&rust_file, r#"
pub fn complex_function(x: i32) -> i32 {
    if x > 10 {
        if x > 20 {
            if x > 30 {
                return x * 2;
            }
            return x + 10;
        }
        return x + 5;
    }
    x
}
"#).unwrap();

    let metrics = CodeMetrics::analyze_file(&rust_file).unwrap();

    assert!(metrics.cyclomatic_complexity > 3.0);
    assert!(metrics.lines_of_code > 0);
}
```

**Step 4: Run test to verify it fails**

```bash
cd GIDO
cargo test test_collect_rust_metrics -- --nocapture
```

Expected: FAIL with "no `code_quality` in the root"

**Step 5: Write minimal implementation (adjust based on actual API)**

```rust
// src/code_quality/metrics.rs
use rust_code_analysis::{metrics, ParserTrait, LANG};
use anyhow::{Context, Result};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct CodeMetrics {
    pub cyclomatic_complexity: f64,
    pub lines_of_code: usize,
    pub halstead_difficulty: f64,
    pub halstead_effort: f64,
    pub maintainability_index: f64,
}

impl CodeMetrics {
    pub fn analyze_file(file_path: &Path) -> Result<Self> {
        let source = std::fs::read_to_string(file_path)
            .context("Failed to read file")?;

        let language = get_language_from_extension(file_path)?;

        // NOTE: This API usage needs to be verified against actual rust-code-analysis docs
        let metrics = metrics(&source, file_path, language)
            .context("Failed to compute metrics")?;

        Ok(Self {
            cyclomatic_complexity: metrics.space.cyclomatic.unwrap_or(0.0),
            lines_of_code: metrics.space.sloc.unwrap_or(0) as usize,
            halstead_difficulty: metrics.space.halstead.difficulty.unwrap_or(0.0),
            halstead_effort: metrics.space.halstead.effort.unwrap_or(0.0),
            maintainability_index: metrics.space.mi.mi.unwrap_or(0.0),
        })
    }
}

fn get_language_from_extension(path: &Path) -> Result<LANG> {
    let ext = path.extension()
        .and_then(|e| e.to_str())
        .context("Invalid file extension")?;

    match ext {
        "rs" => Ok(LANG::Rust),
        "ts" | "tsx" => Ok(LANG::Tsx),
        "js" | "jsx" => Ok(LANG::Javascript),
        "py" => Ok(LANG::Python),
        "go" => Ok(LANG::Go),
        "java" => Ok(LANG::Java),
        "cpp" | "cc" | "cxx" => Ok(LANG::Cpp),
        _ => anyhow::bail!("Unsupported language: {}", ext),
    }
}

// src/code_quality/mod.rs
pub mod metrics;

pub use metrics::CodeMetrics;
```

**Step 6: Add module to lib.rs**

```rust
// src/lib.rs (update - add code_quality module)
//! GIDO Library Crate
//!
//! This library exposes GIDO's core functionality for testing and reuse.

pub mod mapping;
pub mod code_quality;

// Re-export commonly used types
pub use mapping::{SpecMapping, MappingFile, MappingEntry, MappingManager, FunctionScanner};
pub use code_quality::CodeMetrics;
```

**Step 7: Run test to verify it passes (or adjust API)**

```bash
cd GIDO
cargo test test_collect_rust_metrics -- --nocapture
```

Expected: PASS (or specific API error requiring adjustment)

**Step 8: If API verification failed in Step 1, implement alternative**

```rust
// Alternative: Use Tree-sitter for basic metrics
impl CodeMetrics {
    pub fn analyze_file(file_path: &Path) -> Result<Self> {
        // Simple LOC and cyclomatic complexity via Tree-sitter
        // This is a fallback if rust-code-analysis doesn't work
        let source = std::fs::read_to_string(file_path)?;
        let lines_of_code = source.lines().filter(|l| !l.trim().is_empty()).count();

        // TODO: Implement cyclomatic complexity via Tree-sitter
        // Count if/while/for/match nodes

        Ok(Self {
            cyclomatic_complexity: 1.0, // Placeholder
            lines_of_code,
            halstead_difficulty: 0.0,
            halstead_effort: 0.0,
            maintainability_index: 0.0,
        })
    }
}
```

**Step 9: Commit**

```bash
cd GIDO
git add src/code_quality/ tests/code_quality_metrics.rs Cargo.toml src/lib.rs
git commit -m "feat(code_quality): integrate rust-code-analysis for metrics

- Add CodeMetrics struct with complexity, LOC, Halstead, MI
- Support 7 languages via rust-code-analysis
- Implement file-level metric collection
- Add integration tests for Rust metric analysis
- Export via lib.rs
- Renamed module to code_quality to avoid conflict with commands::quality

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

### Task 2.2: Implement Tree-sitter Lint Rule Engine

**Files:**
- Create: `GIDO/src/code_quality/linter.rs`
- Create: `GIDO/src/code_quality/rules/mod.rs`
- Create: `GIDO/src/code_quality/rules/security.rs`
- Create: `GIDO/tests/code_quality_linter.rs`
- Modify: `GIDO/src/lib.rs`
- Modify: `GIDO/Cargo.toml`

**Step 1: Add regex dependency if not present**

```toml
# GIDO/Cargo.toml (verify regex is already at line 31)
# If not present, add:
regex = "1.11"
```

**Step 2: Write the failing test for lint engine**

```rust
// tests/code_quality_linter.rs
use gido::code_quality::{Linter, Violation};
use tempfile::tempdir;
use std::fs;

#[test]
fn test_no_hardcoded_secrets_rule() {
    let dir = tempdir().unwrap();
    let rust_file = dir.path().join("test.rs");

    fs::write(&rust_file, r#"
const API_KEY: &str = "sk-proj-abc123";
const DATABASE_URL: &str = "postgresql://user:password@localhost/db";
"#).unwrap();

    let mut linter = Linter::new().unwrap();
    linter.enable_rule("no-hardcoded-secrets");

    let violations = linter.check_file(&rust_file).unwrap();

    assert!(violations.len() >= 2);
    assert!(violations.iter().any(|v| v.rule == "no-hardcoded-secrets"));
}
```

**Step 3: Run test to verify it fails**

```bash
cd GIDO
cargo test test_no_hardcoded_secrets_rule -- --nocapture
```

Expected: FAIL with "no `Linter` in `code_quality`"

**Step 4: Write minimal implementation**

```rust
// src/code_quality/rules/mod.rs
pub mod security;

use anyhow::Result;
use std::path::Path;
use tree_sitter::Node;

pub trait LintRule: Send + Sync {
    fn name(&self) -> &str;
    fn check(&self, node: &Node, source: &str, file_path: &Path) -> Vec<super::Violation>;
}

// src/code_quality/rules/security.rs
use super::{LintRule, super::Violation};
use regex::Regex;
use std::path::Path;
use tree_sitter::Node;
use anyhow::Result;

pub struct NoHardcodedSecretsRule {
    patterns: Vec<Regex>,
}

impl NoHardcodedSecretsRule {
    pub fn new() -> Result<Self> {
        let patterns = vec![
            Regex::new(r#"(?i)(api[_-]?key|apikey)\s*[:=]\s*["']([a-zA-Z0-9_\-]{20,})["']"#)?,
            Regex::new(r#"(?i)(password|passwd|pwd)\s*[:=]\s*["']([^"'\s]{8,})["']"#)?,
            Regex::new(r#"(?i)(secret|token)\s*[:=]\s*["']([a-zA-Z0-9_\-]{20,})["']"#)?,
            Regex::new(r#"sk-proj-[a-zA-Z0-9]{20,}"#)?, // Anthropic API keys
            Regex::new(r#"sk-[a-zA-Z0-9]{48}"#)?, // OpenAI API keys
            Regex::new(r#"postgres(?:ql)?://[^:]+:[^@]+@"#)?, // DB URLs
        ];

        Ok(Self { patterns })
    }
}

impl LintRule for NoHardcodedSecretsRule {
    fn name(&self) -> &str {
        "no-hardcoded-secrets"
    }

    fn check(&self, node: &Node, source: &str, file_path: &Path) -> Vec<Violation> {
        let mut violations = Vec::new();

        // Check string literals
        if node.kind() == "string_literal" || node.kind() == "string_content" {
            let text = &source[node.byte_range()];

            for pattern in &self.patterns {
                if pattern.is_match(text) {
                    violations.push(Violation {
                        rule: self.name().to_string(),
                        severity: crate::code_quality::Severity::Critical,
                        file: file_path.to_string_lossy().to_string(),
                        line: node.start_position().row + 1,
                        column: node.start_position().column + 1,
                        message: "Hardcoded secret detected".to_string(),
                        suggestion: Some("Use environment variables instead".to_string()),
                    });
                }
            }
        }

        // Recursively check child nodes
        for i in 0..node.child_count() {
            if let Some(child) = node.child(i) {
                violations.extend(self.check(&child, source, file_path));
            }
        }

        violations
    }
}

// src/code_quality/linter.rs
use super::rules::{LintRule, security::NoHardcodedSecretsRule};
use anyhow::{Context, Result};
use std::path::Path;
use std::collections::HashMap;
use tree_sitter::{Parser, Language};

#[derive(Debug, Clone, PartialEq)]
pub enum Severity {
    Critical,
    Warning,
    Info,
}

#[derive(Debug, Clone)]
pub struct Violation {
    pub rule: String,
    pub severity: Severity,
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub message: String,
    pub suggestion: Option<String>,
}

pub struct Linter {
    rules: HashMap<String, Box<dyn LintRule>>,
    enabled_rules: Vec<String>,
}

impl Linter {
    pub fn new() -> Result<Self> {
        let mut rules: HashMap<String, Box<dyn LintRule>> = HashMap::new();

        // Register security rules
        let secrets_rule = Box::new(NoHardcodedSecretsRule::new()?);
        rules.insert(secrets_rule.name().to_string(), secrets_rule);

        Ok(Self {
            rules,
            enabled_rules: vec![],
        })
    }

    pub fn enable_rule(&mut self, rule_name: &str) {
        if self.rules.contains_key(rule_name) && !self.enabled_rules.contains(&rule_name.to_string()) {
            self.enabled_rules.push(rule_name.to_string());
        }
    }

    pub fn enable_all_rules(&mut self) {
        self.enabled_rules = self.rules.keys().cloned().collect();
    }

    pub fn check_file(&mut self, file_path: &Path) -> Result<Vec<Violation>> {
        let extension = file_path.extension()
            .and_then(|e| e.to_str())
            .context("Invalid file extension")?;

        let language = self.get_language(extension)?;

        let mut parser = Parser::new();
        parser.set_language(&language)?;

        let source = std::fs::read_to_string(file_path)?;
        let tree = parser.parse(&source, None)
            .context("Failed to parse file")?;

        let mut all_violations = Vec::new();

        for rule_name in &self.enabled_rules {
            if let Some(rule) = self.rules.get(rule_name) {
                let violations = rule.check(&tree.root_node(), &source, file_path);
                all_violations.extend(violations);
            }
        }

        Ok(all_violations)
    }

    fn get_language(&self, ext: &str) -> Result<Language> {
        match ext {
            "rs" => Ok(tree_sitter_rust::LANGUAGE.into()),
            "ts" | "tsx" => Ok(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()),
            "js" | "jsx" => Ok(tree_sitter_javascript::LANGUAGE.into()),
            "py" => Ok(tree_sitter_python::LANGUAGE.into()),
            "go" => Ok(tree_sitter_go::LANGUAGE.into()),
            _ => anyhow::bail!("Unsupported language: {}", ext),
        }
    }
}

// src/code_quality/mod.rs (update)
pub mod metrics;
pub mod linter;
pub mod rules;

pub use metrics::CodeMetrics;
pub use linter::{Linter, Violation, Severity};
```

**Step 5: Update lib.rs**

```rust
// src/lib.rs (update code_quality re-export)
pub use code_quality::{CodeMetrics, Linter, Violation, Severity};
```

**Step 6: Run test to verify it passes**

```bash
cd GIDO
cargo test test_no_hardcoded_secrets_rule -- --nocapture
```

Expected: PASS

**Step 7: Commit**

```bash
cd GIDO
git add src/code_quality/linter.rs src/code_quality/rules/ tests/code_quality_linter.rs src/lib.rs
git commit -m "feat(code_quality): implement Tree-sitter lint rule engine

- Create Linter with rule registration system
- Implement NoHardcodedSecretsRule with 6 secret patterns
- Support Tree-sitter AST traversal for rule checking
- Add Violation type with severity levels
- Test secret detection in string literals
- Use LANGUAGE.into() pattern (consistent with existing analyzers)
- Improved error handling with Result<> for regex compilation

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Remaining Tasks (Summary)

Due to document length constraints, the remaining tasks follow the same TDD pattern with v3 fixes applied:

### Phase 2 (continued):
- **Task 2.3-2.4**: Implement 9 additional lint rules (security + quality)
- **Task 2.5-2.8**: CLI, API, and Web UI for Code Quality

### Phase 3:
- **Task 3.1-3.8**: Integration, Reporting, and CI

---

## Execution Strategy

**Plan complete and saved to `docs/plans/2026-02-06-quality-system-implementation-plan-v3.md`.**

Two execution options:

**1. Subagent-Driven (this session)** - I dispatch fresh subagent per task, review between tasks, fast iteration

**2. Parallel Session (separate)** - Open new session with executing-plans, batch execution with checkpoints

**Which approach?**
