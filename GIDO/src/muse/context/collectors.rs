//! 6-Layer Context Collectors
//!
//! Each collector gathers context from a specific layer of the Dash-inspired model

use super::layers::{ContextItem, ContextLayer};
use crate::gido_paths;
use crate::muse::memvid_store::MuseStore;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Generate unique context ID
fn generate_id(layer: &str, index: usize) -> String {
    format!("ctx-{}-{:04x}", layer, index)
}

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
}

fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file())
}

fn read_real_file_to_string(path: &Path) -> io::Result<String> {
    if !is_real_file(path) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected regular file",
        ));
    }

    fs::read_to_string(path)
}

/// Collect file structure context (Layer 1)
///
/// Analyzes directory structure, module relationships, and file counts
pub async fn collect_file_structure(base_dir: &Path) -> Vec<ContextItem> {
    let mut items = Vec::new();
    let src_dir = base_dir.join("src");

    if !is_real_dir(&src_dir) {
        return items;
    }

    let mut content = String::from("# File Structure Analysis\n\n");

    // Collect directory structure
    content.push_str("## Directory Structure\n\n```\n");
    if let Ok(tree) = build_directory_tree(&src_dir, 0) {
        content.push_str(&tree);
    }
    content.push_str("```\n\n");

    // Count files by type
    content.push_str("## File Counts\n\n");
    let file_counts = count_files_by_extension(&src_dir);
    for (ext, count) in file_counts.iter() {
        content.push_str(&format!("- **{}**: {} files\n", ext, count));
    }
    content.push('\n');

    // Module relationships
    content.push_str("## Module Relationships\n\n");
    if let Ok(modules) = analyze_module_relationships(&src_dir) {
        content.push_str(&modules);
    }

    items.push(ContextItem::new(
        generate_id("file-structure", 1),
        ContextLayer::FileStructure,
        content,
        base_dir.to_path_buf(),
    ));

    items
}

/// Build ASCII tree representation of directory
fn build_directory_tree(dir: &Path, depth: usize) -> Result<String, std::io::Error> {
    let mut result = String::new();
    let indent = "  ".repeat(depth);

    if !is_real_dir(dir) {
        return Ok(result);
    }

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            // Skip target, build directories
            if name_str == "target" || name_str == "build" || name_str == "node_modules" {
                continue;
            }
            result.push_str(&format!("{}{}/\n", indent, name_str));
            result.push_str(&build_directory_tree(&entry.path(), depth + 1)?);
        } else if file_type.is_file() {
            // Only show source files
            if let Some(ext) = entry.path().extension() {
                let ext_str = ext.to_string_lossy();
                if ["rs", "toml", "md", "json", "yaml", "yml"].contains(&ext_str.as_ref()) {
                    result.push_str(&format!("{}{}\n", indent, name_str));
                }
            }
        }
    }

    Ok(result)
}

/// Count files by extension
fn count_files_by_extension(dir: &Path) -> HashMap<String, usize> {
    let mut counts = HashMap::new();

    if !is_real_dir(dir) {
        return counts;
    }

    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };

            if file_type.is_dir() {
                // Recurse into subdirectories
                for (ext, count) in count_files_by_extension(&path) {
                    *counts.entry(ext).or_insert(0) += count;
                }
            } else if file_type.is_file() {
                if let Some(ext) = path.extension() {
                    let ext_str = ext.to_string_lossy().to_string();
                    *counts.entry(ext_str).or_insert(0) += 1;
                }
            }
        }
    }

    counts
}

/// Analyze Rust module relationships
fn analyze_module_relationships(src_dir: &Path) -> Result<String, std::io::Error> {
    let mut result = String::from("### Module Declarations\n\n");
    let mut modules: Vec<String> = Vec::new();

    if !is_real_dir(src_dir) {
        result.push_str("No module declarations found.\n");
        return Ok(result);
    }

    // Find all mod.rs files and extract module declarations
    if let Ok(entries) = fs::read_dir(src_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };

            if file_type.is_file() && path.extension().is_some_and(|e| e == "rs") {
                if let Ok(content) = read_real_file_to_string(&path) {
                    // Extract module declarations
                    for line in content.lines() {
                        let line = line.trim();
                        if line.starts_with("pub mod ") || line.starts_with("mod ") {
                            let mod_name = line
                                .trim_start_matches("pub mod ")
                                .trim_start_matches("mod ")
                                .trim_end_matches(';')
                                .trim();
                            if !mod_name.is_empty() && !mod_name.contains('{') {
                                modules.push(format!("  - `{}` ({})", mod_name, path.display()));
                            }
                        }
                    }
                }
            }
        }
    }

    if modules.is_empty() {
        result.push_str("No module declarations found.\n");
    } else {
        modules.sort();
        for module in modules {
            result.push_str(&module);
            result.push('\n');
        }
    }

    Ok(result)
}

/// Collect code patterns context (Layer 2)
///
/// Extracts common patterns: Result<T,E>, async/await, traits, error handling
pub async fn collect_code_patterns(base_dir: &Path) -> Vec<ContextItem> {
    let mut items = Vec::new();

    let mut patterns: HashMap<String, HashMap<String, Vec<String>>> = HashMap::new();
    patterns.insert("Result<T,E>".to_string(), HashMap::new());
    patterns.insert("async/await".to_string(), HashMap::new());
    patterns.insert("Trait".to_string(), HashMap::new());
    patterns.insert("Option<T>".to_string(), HashMap::new());
    patterns.insert("Error Handling".to_string(), HashMap::new());
    patterns.insert("Struct".to_string(), HashMap::new());
    patterns.insert("Enum".to_string(), HashMap::new());
    patterns.insert("Impl".to_string(), HashMap::new());

    // 여러 가능한 src 위치 시도
    let src_candidates = vec![base_dir.join("src"), base_dir.join("GIDO/src")];

    let mut scanned_any = false;
    for src_dir in src_candidates {
        if is_real_dir(&src_dir) {
            scan_rust_files_recursive(&src_dir, &mut patterns);
            scanned_any = true;
        }
    }

    // src/가 없으면 프로젝트 루트에서 직접 스캔
    if !scanned_any {
        scan_rust_files_recursive(base_dir, &mut patterns);
    }

    // 각 패턴 타입별로 개별 ContextItem 생성
    let mut total_patterns = 0;
    for (pattern_name, occurrences) in patterns.iter() {
        let count: usize = occurrences.values().map(|v| v.len()).sum();
        if count > 0 {
            total_patterns += count;

            let mut content = format!("# {} Pattern\n\n", pattern_name);
            content.push_str(&format!("Occurrences: {}\n\n", count));

            for (file, examples) in occurrences.iter() {
                content.push_str(&format!("## {} ({} occurrences)\n\n", file, examples.len()));
                for example in examples.iter().take(2) {
                    content.push_str(&format!("```rust\n{}\n```\n\n", example));
                }
            }

            items.push(ContextItem::new(
                generate_id(&pattern_name.to_lowercase().replace(" ", "-"), count),
                ContextLayer::CodePatterns,
                content,
                base_dir.to_path_buf(),
            ));
        }
    }

    // 요약 ContextItem
    if total_patterns > 0 {
        let summary = format!(
            "# Code Patterns Summary\n\nTotal patterns detected: {}\n\nPatterns:\n{}",
            total_patterns,
            patterns
                .iter()
                .filter(|(_, occ)| !occ.is_empty())
                .map(|(name, occ)| format!(
                    "- {}: {} occurrences",
                    name,
                    occ.values().map(|v| v.len()).sum::<usize>()
                ))
                .collect::<Vec<_>>()
                .join("\n")
        );

        items.push(ContextItem::new(
            generate_id("code-patterns-summary", 0),
            ContextLayer::CodePatterns,
            summary,
            base_dir.to_path_buf(),
        ));
    }

    items
}

/// 재귀적으로 Rust 파일 스캔
fn scan_rust_files_recursive(
    dir: &Path,
    patterns: &mut HashMap<String, HashMap<String, Vec<String>>>,
) {
    if !is_real_dir(dir) {
        return;
    }

    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };

            if file_type.is_dir() {
                // 하위 디렉토리 재귀 스캔 (target, node_modules 제외)
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if !["target", "node_modules", ".git", "dist"].contains(&name) {
                        scan_rust_files_recursive(&path, patterns);
                    }
                }
            } else if file_type.is_file() && path.extension().is_some_and(|e| e == "rs") {
                // 동기적으로 파일 분석 (async 컨텍스트 없이)
                if let Ok(content) = read_real_file_to_string(&path) {
                    analyze_rust_content_sync(&path, &content, patterns);
                }
            }
        }
    }
}

/// Rust 파일 내용 분석 (동기 버전)
fn analyze_rust_content_sync(
    path: &Path,
    content: &str,
    patterns: &mut HashMap<String, HashMap<String, Vec<String>>>,
) {
    let relative_path = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    let lines: Vec<&str> = content.lines().collect();

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        // Result<T,E> pattern
        if trimmed.contains("Result<") && (trimmed.contains("->") || trimmed.contains(":")) {
            let context = get_context(&lines, i, 2);
            record_pattern(patterns, "Result<T,E>", &relative_path, context);
        }

        // async/await pattern
        if trimmed.starts_with("async fn ") || trimmed.contains(".await") {
            let context = get_context(&lines, i, 2);
            record_pattern(patterns, "async/await", &relative_path, context);
        }

        // Trait pattern
        if trimmed.starts_with("trait ") {
            let context = get_context(&lines, i, 3);
            record_pattern(patterns, "Trait", &relative_path, context);
        }

        // Impl pattern
        if trimmed.starts_with("impl ") {
            let context = get_context(&lines, i, 2);
            record_pattern(patterns, "Impl", &relative_path, context);
        }

        // Option<T> pattern
        if trimmed.contains("Option<") && (trimmed.contains("->") || trimmed.contains(":")) {
            let context = get_context(&lines, i, 2);
            record_pattern(patterns, "Option<T>", &relative_path, context);
        }

        // Error handling pattern
        if trimmed.contains("?") || trimmed.contains(".map_err(") || trimmed.contains("unwrap_or") {
            let context = get_context(&lines, i, 1);
            record_pattern(patterns, "Error Handling", &relative_path, context);
        }

        // Struct pattern
        if trimmed.starts_with("pub struct ") || trimmed.starts_with("struct ") {
            let context = get_context(&lines, i, 5);
            record_pattern(patterns, "Struct", &relative_path, context);
        }

        // Enum pattern
        if trimmed.starts_with("pub enum ") || trimmed.starts_with("enum ") {
            let context = get_context(&lines, i, 5);
            record_pattern(patterns, "Enum", &relative_path, context);
        }
    }
}

fn record_pattern(
    patterns: &mut HashMap<String, HashMap<String, Vec<String>>>,
    pattern_name: &str,
    relative_path: &str,
    context: String,
) {
    patterns
        .entry(pattern_name.to_string())
        .or_default()
        .entry(relative_path.to_string())
        .or_default()
        .push(context);
}

/// Get context lines around a specific line
fn get_context(lines: &[&str], index: usize, context_size: usize) -> String {
    let start = index.saturating_sub(context_size);
    let end = (index + context_size + 1).min(lines.len());

    lines[start..end]
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Collect project rules context (Layer 3)
///
/// Parses CLAUDE.md, constitution.toml, and other config files
pub async fn collect_project_rules(base_dir: &Path) -> Vec<ContextItem> {
    let mut items = Vec::new();

    // Collect CLAUDE.md rules
    let claude_md = base_dir.join("CLAUDE.md");
    if let Ok(content) = read_real_file_to_string(&claude_md) {
        items.push(ContextItem::new(
            generate_id("project-rules", 1),
            ContextLayer::ProjectRules,
            format!("# CLAUDE.md Rules\n\n{}", content),
            claude_md.clone(),
        ));
    }

    // Collect constitution.toml rules
    let constitution_toml = gido_paths::constitution_toml();
    if let Ok(content) = read_real_file_to_string(&constitution_toml) {
        items.push(ContextItem::new(
            generate_id("project-rules", 2),
            ContextLayer::ProjectRules,
            format!("# Constitution Rules\n\n```toml\n{}\n```", content),
            constitution_toml.clone(),
        ));
    }

    // Collect global CLAUDE.md
    if let Ok(home) = std::env::var("HOME") {
        let global_claude = PathBuf::from(home).join(".claude/CLAUDE.md");
        if let Ok(content) = read_real_file_to_string(&global_claude) {
            items.push(ContextItem::new(
                generate_id("project-rules", 3),
                ContextLayer::ProjectRules,
                format!("# Global CLAUDE.md Rules\n\n{}", content),
                global_claude.clone(),
            ));
        }
    }

    // Collect Cargo.toml metadata
    let cargo_toml = base_dir.join("Cargo.toml");
    if let Ok(content) = read_real_file_to_string(&cargo_toml) {
        items.push(ContextItem::new(
            generate_id("project-rules", 4),
            ContextLayer::ProjectRules,
            format!("# Cargo.toml Metadata\n\n```toml\n{}\n```", content),
            cargo_toml.clone(),
        ));
    }

    items
}

fn dir_tests_rs_label(path: &Path) -> Option<String> {
    path.file_name()
        .map(|name| format!("{}/tests.rs", name.to_string_lossy()))
}

/// Collect test patterns context (Layer 4)
///
/// Analyzes test file naming, test patterns, and coverage goals
pub async fn collect_test_patterns(base_dir: &Path) -> Vec<ContextItem> {
    let mut items = Vec::new();
    let src_dir = base_dir.join("src");
    let tests_dir = base_dir.join("tests");

    let mut content = String::from("# Test Patterns Analysis\n\n");

    // Test file naming conventions
    content.push_str("## Test File Naming Conventions\n\n");
    let mut test_files = Vec::new();

    // Find test modules in src/
    if is_real_dir(&src_dir) {
        if let Ok(entries) = fs::read_dir(&src_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let Ok(file_type) = entry.file_type() else {
                    continue;
                };

                if file_type.is_file() {
                    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

                    if file_name.ends_with("_test.rs") || file_name == "tests.rs" {
                        test_files.push((file_name.to_string(), path.display().to_string()));
                    }
                } else if file_type.is_dir() {
                    // Check for tests.rs in subdirectories
                    let tests_rs = path.join("tests.rs");
                    if is_real_file(&tests_rs) {
                        test_files.push((
                            dir_tests_rs_label(&path).unwrap_or_else(|| "tests.rs".to_string()),
                            tests_rs.display().to_string(),
                        ));
                    }
                }
            }
        }
    }

    // Check tests/ directory
    if is_real_dir(&tests_dir) {
        if let Ok(entries) = fs::read_dir(&tests_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let Ok(file_type) = entry.file_type() else {
                    continue;
                };

                if !file_type.is_file() {
                    continue;
                }

                let Some(file_name) = path.file_name() else {
                    continue;
                };
                if path.extension().is_some_and(|ext| ext == "rs") {
                    test_files.push((
                        file_name.to_string_lossy().to_string(),
                        path.display().to_string(),
                    ));
                }
            }
        }
    }

    if test_files.is_empty() {
        content.push_str("No test files found.\n");
    } else {
        for (name, path) in &test_files {
            content.push_str(&format!("- **{}**: `{}`\n", name, path));
        }
    }
    content.push('\n');

    // Common test patterns
    content.push_str("## Common Test Patterns\n\n");
    let mut test_patterns = HashMap::new();

    for (_name, path) in &test_files {
        if let Ok(test_content) = read_real_file_to_string(Path::new(path)) {
            // Extract test patterns
            for line in test_content.lines() {
                let trimmed = line.trim();

                if trimmed.starts_with("#[test]") {
                    *test_patterns.entry("Unit Test".to_string()).or_insert(0) += 1;
                }
                if trimmed.starts_with("#[tokio::test]") || trimmed.starts_with("#[async_test]") {
                    *test_patterns.entry("Async Test".to_string()).or_insert(0) += 1;
                }
                if trimmed.contains("assert_eq!") || trimmed.contains("assert_ne!") {
                    *test_patterns
                        .entry("Equality Assertion".to_string())
                        .or_insert(0) += 1;
                }
                if trimmed.contains("assert!") {
                    *test_patterns
                        .entry("Boolean Assertion".to_string())
                        .or_insert(0) += 1;
                }
                if trimmed.contains("Result<") && trimmed.contains("Ok(") {
                    *test_patterns
                        .entry("Result Testing".to_string())
                        .or_insert(0) += 1;
                }
            }
        }
    }

    for (pattern, count) in test_patterns.iter() {
        content.push_str(&format!("- **{}**: {} occurrences\n", pattern, count));
    }
    content.push('\n');

    // Coverage goals
    content.push_str("## Coverage Goals\n\n");
    content.push_str("- Target: 80% minimum coverage\n");
    content.push_str("- Unit tests: Individual functions, utilities\n");
    content.push_str("- Integration tests: API endpoints, database operations\n");
    content.push_str("- E2E tests: Critical user flows\n\n");

    items.push(ContextItem::new(
        generate_id("test-patterns", 1),
        ContextLayer::TestPatterns,
        content,
        base_dir.to_path_buf(),
    ));

    items
}

/// Collect error learnings context (Layer 5)
///
/// Extracts ErrorResolved events from memvid observation data
pub async fn collect_error_learnings(store: &MuseStore) -> Vec<ContextItem> {
    let mut items = Vec::new();

    let mut content = String::from("# Error Learnings\n\n");
    let mut error_patterns: HashMap<String, Vec<(String, String)>> = HashMap::new();

    // Load observations from memvid
    if let Ok(entries) = store
        .get_json_by_scope(crate::muse::scopes::ScopeRegistry::MUSE_OBSERVATION)
        .await
    {
        for obs in entries {
            if obs.get("event_type").and_then(|v| v.as_str()).unwrap_or("") == "ErrorResolved" {
                let error_type = obs
                    .get("data")
                    .and_then(|d| d.get("error_type"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown")
                    .to_string();

                let error = obs
                    .get("data")
                    .and_then(|d| d.get("error"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                let solution = obs
                    .get("data")
                    .and_then(|d| d.get("solution"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                error_patterns
                    .entry(error_type.clone())
                    .or_default()
                    .push((error, solution));
            }
        }
    }

    if error_patterns.is_empty() {
        content.push_str("No error learnings recorded yet.\n");
        content
            .push_str("\nErrors will be recorded here as you resolve them during development.\n");
    } else {
        for (error_type, occurrences) in error_patterns.iter() {
            content.push_str(&format!(
                "## {} ({} occurrences)\n\n",
                error_type,
                occurrences.len()
            ));

            for (error, solution) in occurrences.iter().take(5) {
                content.push_str(&format!("### Error\n```\n{}\n```\n\n", error));
                content.push_str(&format!("### Solution\n{}\n\n", solution));
            }
        }
    }

    // Use muse_memvid path as the source path
    let source_path = crate::gido_paths::muse_memvid();

    items.push(ContextItem::new(
        generate_id("error-learnings", 1),
        ContextLayer::ErrorLearnings,
        content,
        source_path,
    ));

    items
}

/// Collect runtime context (Layer 6)
///
/// Captures current session information: session ID, git branch, environment
pub async fn collect_runtime_context() -> Vec<ContextItem> {
    let mut items = Vec::new();
    let mut content = String::from("# Runtime Context\n\n");

    // Session ID
    let session_id = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    content.push_str(&format!("## Session ID\n\n`{}`\n\n", session_id));

    // Git branch
    content.push_str("## Git Information\n\n");
    if let Ok(branch) = run_git_command("branch", &["--show-current"]) {
        content.push_str(&format!("- **Branch**: `{}`\n", branch.trim()));
    } else {
        content.push_str("- **Branch**: Not a git repository\n");
    }

    if let Ok(commit) = run_git_command("rev-parse", &["--short", "HEAD"]) {
        content.push_str(&format!("- **Commit**: `{}`\n", commit.trim()));
    }

    if let Ok(status) = run_git_command("status", &["--porcelain"]) {
        let changed_files = status.lines().count();
        if changed_files > 0 {
            content.push_str(&format!("- **Changed files**: {}\n", changed_files));
        } else {
            content.push_str("- **Working tree**: Clean\n");
        }
    }
    content.push('\n');

    // Environment
    content.push_str("## Environment\n\n");

    // Try to get Rust version
    if let Ok(output) = std::process::Command::new("rustc")
        .arg("--version")
        .output()
    {
        let version = String::from_utf8_lossy(&output.stdout);
        content.push_str(&format!("- **Rust Version**: {}", version.trim()));
    }

    // Try to get target architecture
    if let Ok(target) = std::env::var("CARGO_CFG_TARGET_ARCH") {
        content.push_str(&format!("- **Target Arch**: {}\n", target));
    } else {
        content.push_str("- **Target Arch**: Unknown\n");
    }

    // Current working directory
    if let Ok(cwd) = std::env::current_dir() {
        content.push_str(&format!("- **Working Directory**: `{}`\n", cwd.display()));
    }

    items.push(ContextItem::new(
        generate_id("runtime-context", 1),
        ContextLayer::RuntimeContext,
        content,
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    ));

    items
}

/// Run a git command and return output
fn run_git_command(subcommand: &str, args: &[&str]) -> Result<String, std::io::Error> {
    use std::process::Command;

    let output = Command::new("git").arg(subcommand).args(args).output()?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(std::io::Error::other("Git command failed"))
    }
}

/// Collection summary
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ContextCollectionSummary {
    pub total_items: usize,
    pub layers_collected: Vec<String>,
    pub items_per_layer: std::collections::HashMap<String, usize>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl ContextCollectionSummary {
    pub fn new(items_per_layer: std::collections::HashMap<String, usize>) -> Self {
        let total_items = items_per_layer.values().sum();
        let layers_collected = items_per_layer.keys().cloned().collect();

        Self {
            total_items,
            layers_collected,
            items_per_layer,
            timestamp: chrono::Utc::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_dir_tests_rs_label_skips_paths_without_file_name() {
        assert_eq!(dir_tests_rs_label(Path::new("/")), None);
    }

    #[tokio::test]
    async fn test_generate_id() {
        let id = generate_id("test", 42);
        assert!(id.starts_with("ctx-test-"));
    }

    #[test]
    fn test_record_pattern_creates_missing_bucket() {
        let mut patterns = HashMap::new();

        record_pattern(&mut patterns, "New Pattern", "sample.rs", "context".into());

        assert_eq!(
            patterns
                .get("New Pattern")
                .and_then(|paths| paths.get("sample.rs"))
                .map(Vec::len),
            Some(1)
        );
    }

    #[tokio::test]
    async fn test_collect_file_structure() {
        let temp_dir = tempfile::tempdir().unwrap();
        let src_dir = temp_dir.path().join("src");
        fs::create_dir_all(&src_dir).unwrap();

        // Create a test file
        fs::write(src_dir.join("test.rs"), "fn test() {}").unwrap();

        let items = collect_file_structure(temp_dir.path()).await;
        assert!(!items.is_empty());
        assert_eq!(items[0].layer, ContextLayer::FileStructure);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn test_collect_file_structure_skips_symlinked_rust_files() {
        let temp_dir = tempfile::tempdir().unwrap();
        let src_dir = temp_dir.path().join("src");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(src_dir.join("real.rs"), "pub mod real_module;\n").unwrap();

        let outside_file = tempfile::NamedTempFile::new().unwrap();
        fs::write(outside_file.path(), "pub mod outside_module;\n").unwrap();
        std::os::unix::fs::symlink(outside_file.path(), src_dir.join("linked.rs")).unwrap();

        let items = collect_file_structure(temp_dir.path()).await;
        let content = items
            .iter()
            .map(|item| item.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");

        assert!(content.contains("real_module"));
        assert!(content.contains("- **rs**: 1 files"));
        assert!(!content.contains("outside_module"));
        assert!(!content.contains("linked.rs"));
    }

    #[tokio::test]
    async fn test_collect_project_rules() {
        let temp_dir = tempfile::tempdir().unwrap();

        // Create a test CLAUDE.md
        fs::write(temp_dir.path().join("CLAUDE.md"), "# Test Rules").unwrap();

        let items = collect_project_rules(temp_dir.path()).await;
        assert!(!items.is_empty());

        let claude_item = items.iter().find(|i| i.source.ends_with("CLAUDE.md"));
        assert!(claude_item.is_some());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn test_collect_project_rules_skips_symlinked_local_rules() {
        let temp_dir = tempfile::tempdir().unwrap();
        let outside_file = tempfile::NamedTempFile::new().unwrap();
        fs::write(outside_file.path(), "# ExternalClaudeRule\n").unwrap();
        std::os::unix::fs::symlink(outside_file.path(), temp_dir.path().join("CLAUDE.md")).unwrap();

        let items = collect_project_rules(temp_dir.path()).await;
        let content = items
            .iter()
            .map(|item| item.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");

        assert!(!content.contains("ExternalClaudeRule"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn test_collect_test_patterns_skips_symlinked_test_files() {
        let temp_dir = tempfile::tempdir().unwrap();
        let tests_dir = temp_dir.path().join("tests");
        fs::create_dir_all(&tests_dir).unwrap();
        fs::write(tests_dir.join("real.rs"), "#[test]\nfn real_test() {}\n").unwrap();

        let outside_file = tempfile::NamedTempFile::new().unwrap();
        fs::write(outside_file.path(), "#[test]\nfn outside_test() {}\n").unwrap();
        std::os::unix::fs::symlink(outside_file.path(), tests_dir.join("linked.rs")).unwrap();

        let items = collect_test_patterns(temp_dir.path()).await;
        let content = items
            .iter()
            .map(|item| item.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");

        assert!(content.contains("- **real.rs**:"));
        assert!(content.contains("- **Unit Test**: 1 occurrences"));
        assert!(!content.contains("linked.rs"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn test_collect_code_patterns_skips_symlinked_directories() {
        let temp_dir = tempfile::tempdir().unwrap();
        let src_dir = temp_dir.path().join("src");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(src_dir.join("real.rs"), "pub struct RealPattern {}\n").unwrap();

        let outside_dir = tempfile::tempdir().unwrap();
        fs::write(
            outside_dir.path().join("secret.rs"),
            "pub struct ExternalSecretPattern {}\n",
        )
        .unwrap();
        std::os::unix::fs::symlink(outside_dir.path(), src_dir.join("linked")).unwrap();

        let items = collect_code_patterns(temp_dir.path()).await;
        let content = items
            .iter()
            .map(|item| item.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");

        assert!(content.contains("RealPattern"));
        assert!(!content.contains("ExternalSecretPattern"));
    }

    #[tokio::test]
    async fn test_collect_runtime_context() {
        let items = collect_runtime_context().await;
        assert!(!items.is_empty());
        assert_eq!(items[0].layer, ContextLayer::RuntimeContext);
    }
}
