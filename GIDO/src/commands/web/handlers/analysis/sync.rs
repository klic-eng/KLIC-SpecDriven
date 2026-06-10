//! Sync API handler
//!
//! Real code scan-based spec-to-code sync status

use crate::commands::web::helpers::*;
use crate::commands::web::types::*;
use crate::requirement_ids::{extract_requirement_ids_from_spec, requirement_id_regex};
use axum::response::Json;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Requirement info
#[derive(Debug, Clone)]
struct RequirementInfo {
    id: String,
    spec_id: String,
    description: String,
}

/// Code reference info
#[derive(Debug, Clone)]
struct CodeRef {
    req_id: String,
    file: String,
    line: usize,
    context: String,
}

/// Sync handler - returns actual code scan-based sync status
pub async fn sync_handler() -> Json<SyncResponse> {
    let specs_dir = find_specs_dir();
    let code_path = PathBuf::from("src");

    // 1. Extract requirements from all specs
    let mut all_requirements: Vec<RequirementInfo> = Vec::new();

    if let Some(ref dir) = specs_dir {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                if entry.path().is_dir() {
                    if let Some(name) = entry.file_name().to_str() {
                        if !name.starts_with('_') && !name.starts_with('.') {
                            let reqs = extract_spec_requirements(dir, name);
                            all_requirements.extend(reqs);
                        }
                    }
                }
            }
        }
    }

    // 2. Scan code for requirement ID references
    let code_refs = scan_code_for_req_ids(&code_path, &all_requirements);

    // 3. Classify implemented/missing
    let mut implemented_ids: HashMap<String, Vec<String>> = HashMap::new();
    for r in &code_refs {
        implemented_ids
            .entry(r.req_id.clone())
            .or_default()
            .push(format!("{}:{}", r.file, r.line));
    }

    let all_ids: HashSet<String> = all_requirements.iter().map(|r| r.id.clone()).collect();

    // 4. Build results
    let mut implemented_items: Vec<SyncItem> = Vec::new();
    let mut missing_items: Vec<SyncItem> = Vec::new();

    for req in &all_requirements {
        if let Some(locations) = implemented_ids.get(&req.id) {
            implemented_items.push(SyncItem {
                requirement_id: req.id.clone(),
                spec_id: req.spec_id.clone(),
                status: "implemented".to_string(),
                locations: Some(locations.clone()),
            });
        } else {
            missing_items.push(SyncItem {
                requirement_id: req.id.clone(),
                spec_id: req.spec_id.clone(),
                status: "missing".to_string(),
                locations: None,
            });
        }
    }

    // 5. Detect orphan code (req IDs not in specs)
    let mut orphans: Vec<OrphanCode> = Vec::new();
    for r in &code_refs {
        if !all_ids.contains(&r.req_id) {
            orphans.push(OrphanCode {
                id: r.req_id.clone(),
                file: r.file.clone(),
                line: r.line as u32,
                content: r.context.clone(),
            });
        }
    }

    let implemented = implemented_items.len() as u32;
    let missing = missing_items.len() as u32;
    let rate = if implemented + missing > 0 {
        (implemented as f64 / (implemented + missing) as f64) * 100.0
    } else {
        100.0
    };

    Json(SyncResponse {
        status: SyncStatusDetail {
            rate,
            implemented,
            missing,
            orphans: orphans.len() as u32,
        },
        implemented: implemented_items,
        missing: missing_items,
        orphans,
    })
}

/// Extract requirement IDs from spec
fn extract_spec_requirements(spec_dir: &Path, spec_name: &str) -> Vec<RequirementInfo> {
    let req_path = spec_dir.join(spec_name).join("requirements.md");
    let mut requirements = Vec::new();

    if !req_path.exists() {
        return requirements;
    }

    let content = match std::fs::read_to_string(&req_path) {
        Ok(c) => c,
        Err(_) => return requirements,
    };

    for id in extract_requirement_ids_from_spec(&content) {
        let description = content
            .lines()
            .find(|line| line.contains(&id))
            .unwrap_or_default()
            .trim()
            .to_string();

        requirements.push(RequirementInfo {
            id,
            spec_id: spec_name.to_string(),
            description,
        });
    }

    requirements
}

/// Scan code for requirement ID references
fn scan_code_for_req_ids(path: &PathBuf, requirements: &[RequirementInfo]) -> Vec<CodeRef> {
    let mut refs = Vec::new();

    if !path.exists() {
        return refs;
    }

    let valid_ids: HashSet<String> = requirements.iter().map(|r| r.id.clone()).collect();
    let Ok(requirement_regex) = requirement_id_regex() else {
        return refs;
    };

    scan_dir_recursive(path, requirement_regex, &valid_ids, &mut refs);

    refs
}

fn scan_dir_recursive(
    dir: &PathBuf,
    re: &Regex,
    valid_ids: &HashSet<String>,
    refs: &mut Vec<CodeRef>,
) {
    if !dir.is_dir() {
        return;
    }

    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();

        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') || name == "node_modules" || name == "target" || name == "dist"
            {
                continue;
            }
        }

        if path.is_dir() {
            scan_dir_recursive(&path, re, valid_ids, refs);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if matches!(
                ext,
                "rs" | "ts"
                    | "tsx"
                    | "js"
                    | "jsx"
                    | "py"
                    | "go"
                    | "java"
                    | "kt"
                    | "swift"
                    | "c"
                    | "cpp"
                    | "h"
            ) {
                scan_single_file(&path, re, valid_ids, refs);
            }
        }
    }
}

fn scan_single_file(
    path: &PathBuf,
    re: &Regex,
    _valid_ids: &HashSet<String>,
    refs: &mut Vec<CodeRef>,
) {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return,
    };

    for (line_num, line) in content.lines().enumerate() {
        for cap in re.captures_iter(line) {
            let id = cap[0].to_string();
            // Track valid IDs or new IDs (for orphan detection)
            refs.push(CodeRef {
                req_id: id,
                file: path.to_string_lossy().to_string(),
                line: line_num + 1,
                context: line.trim().chars().take(100).collect(),
            });
        }
    }
}

#[cfg(test)]
pub(crate) fn extract_spec_requirement_ids_for_test(content: &str) -> Vec<String> {
    extract_requirement_ids_from_spec(content)
}
