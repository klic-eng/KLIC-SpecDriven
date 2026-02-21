//! Phase Progress API handler
//!
//! Tracks spec development phase progress

use crate::commands::web::helpers::*;
use crate::commands::web::types::*;
use axum::response::Json;
use std::path::Path;

/// Phase progress handler - returns actual spec-by-spec progress
pub async fn phases_handler() -> Json<PhaseProgressResponse> {
    let specs_dir = find_specs_dir();
    let mut phases: Vec<PhaseInfo> = Vec::new();
    let mut number = 1u32;

    if let Some(ref dir) = specs_dir {
        if let Ok(entries) = std::fs::read_dir(dir) {
            let mut spec_dirs: Vec<_> = entries
                .filter_map(|e| e.ok())
                .filter(|e| e.path().is_dir())
                .filter(|e| {
                    e.file_name()
                        .to_str()
                        .map(|n| !n.starts_with('_') && !n.starts_with('.'))
                        .unwrap_or(false)
                })
                .collect();

            // Sort by name
            spec_dirs.sort_by_key(|a| a.file_name());

            for entry in spec_dirs {
                let spec_name = entry.file_name().to_string_lossy().to_string();
                let spec_path = entry.path();

                // Parse tasks.md for progress
                let (tasks_completed, tasks_total) = parse_tasks_progress(&spec_path);

                // Extract spec title from requirements.md frontmatter
                let spec_title = extract_spec_title(&spec_path, &spec_name);

                let progress = if tasks_total > 0 {
                    (tasks_completed as f64 / tasks_total as f64) * 100.0
                } else {
                    0.0
                };

                let status = if tasks_total == 0 {
                    "pending".to_string()
                } else if tasks_completed >= tasks_total {
                    "completed".to_string()
                } else if tasks_completed > 0 {
                    "in_progress".to_string()
                } else {
                    "pending".to_string()
                };

                phases.push(PhaseInfo {
                    number,
                    name: spec_name.clone(),
                    name_ko: spec_title,
                    progress,
                    status,
                    tasks_completed,
                    tasks_total,
                });

                number += 1;
            }
        }
    }

    // Return empty list if no specs
    if phases.is_empty() {
        return Json(PhaseProgressResponse {
            current_phase: 0,
            phases: vec![],
        });
    }

    // Find current in-progress spec
    let current = phases
        .iter()
        .find(|p| p.status == "in_progress")
        .map(|p| p.number)
        .unwrap_or(1);

    Json(PhaseProgressResponse {
        current_phase: current,
        phases,
    })
}

/// Parse checkbox progress from tasks.md
fn parse_tasks_progress(spec_path: &Path) -> (u32, u32) {
    let tasks_path = spec_path.join("tasks.md");

    if !tasks_path.exists() {
        return (0, 0);
    }

    let content = match std::fs::read_to_string(&tasks_path) {
        Ok(c) => c,
        Err(_) => return (0, 0),
    };

    let mut completed = 0u32;
    let mut total = 0u32;

    for line in content.lines() {
        // Markdown checkbox format: - [x] or - [ ]
        if line.contains("- [x]") || line.contains("- [X]") {
            completed += 1;
            total += 1;
        } else if line.contains("- [ ]") {
            total += 1;
        }

        // Table checkbox format: ☐ (incomplete) or ☑ (complete)
        if line.contains("☑") || line.contains("✓") || line.contains("✔") {
            completed += 1;
            total += 1;
        } else if line.contains("☐") || line.contains("□") {
            total += 1;
        }
    }

    (completed, total)
}

/// Extract spec title from requirements.md or tasks.md
fn extract_spec_title(spec_path: &Path, default_name: &str) -> String {
    // First, try to find title in requirements.md
    let req_path = spec_path.join("requirements.md");
    if req_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&req_path) {
            // Extract title from YAML frontmatter
            if let Some(rest) = content.strip_prefix("---") {
                if let Some(end) = rest.find("---") {
                    let frontmatter = &rest[..end];
                    for line in frontmatter.lines() {
                        if let Some(v) = line.strip_prefix("title:") {
                            return v.trim().trim_matches('"').to_string();
                        }
                    }
                }
            }
            // # Title format
            for line in content.lines() {
                if let Some(v) = line.strip_prefix("# ") {
                    return v.trim().to_string();
                }
            }
        }
    }

    // Try tasks.md for title
    let tasks_path = spec_path.join("tasks.md");
    if tasks_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&tasks_path) {
            // Extract title from YAML frontmatter
            if let Some(rest) = content.strip_prefix("---") {
                if let Some(end) = rest.find("---") {
                    let frontmatter = &rest[..end];
                    for line in frontmatter.lines() {
                        if let Some(v) = line.strip_prefix("title:") {
                            return v.trim().trim_matches('"').to_string();
                        }
                    }
                }
            }
            // # Title format
            for line in content.lines() {
                if let Some(v) = line.strip_prefix("# ") {
                    return v.trim().to_string();
                }
            }
        }
    }

    // Default: use spec name as title
    default_name.replace(['-', '_'], " ")
}
