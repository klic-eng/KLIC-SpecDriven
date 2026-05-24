//! Project Context API handler
//!
//! GET /api/analyze/context - Returns project context as JSON

use axum::response::Json;
use serde_json::{json, Value};
use std::path::PathBuf;

use crate::analyzers::ProjectContextGenerator;

pub async fn project_context_handler() -> Json<Value> {
    let root = crate::gido_paths::gido_dir()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));

    // Run scanning on blocking thread to avoid blocking the async runtime
    let ctx = tokio::task::spawn_blocking(move || {
        let generator = ProjectContextGenerator::new(&root);
        generator.generate()
    })
    .await
    .unwrap_or_else(|e| {
        eprintln!("Failed to generate project context: {}", e);
        // Return empty context on failure
        crate::analyzers::ProjectContext {
            project_name: "unknown".to_string(),
            root_path: ".".to_string(),
            stats: crate::analyzers::ContextStats {
                total_files: 0,
                total_lines: 0,
                total_classes: 0,
                total_functions: 0,
                total_traits: 0,
                total_enums: 0,
                languages: Default::default(),
            },
            file_tree: String::new(),
            class_diagram: String::new(),
            dependency_graph: String::new(),
            symbol_index: String::new(),
            modules: vec![],
        }
    });

    Json(json!({
        "project_name": ctx.project_name,
        "root_path": ctx.root_path,
        "stats": {
            "total_files": ctx.stats.total_files,
            "total_lines": ctx.stats.total_lines,
            "total_classes": ctx.stats.total_classes,
            "total_functions": ctx.stats.total_functions,
            "total_traits": ctx.stats.total_traits,
            "total_enums": ctx.stats.total_enums,
            "languages": ctx.stats.languages,
        },
        "file_tree": ctx.file_tree,
        "class_diagram": ctx.class_diagram,
        "dependency_graph": ctx.dependency_graph,
        "symbol_index": ctx.symbol_index,
        "modules": ctx.modules,
    }))
}
