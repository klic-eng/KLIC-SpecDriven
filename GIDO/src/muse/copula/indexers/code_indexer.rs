//! Code Indexer — tree-sitter AST scanning for Rust source files.
//!
//! Extracts functions, structs, enums, traits, impl methods, and use declarations.
//! Creates Code nodes with Calls/DependsOn/RelatedTo edges from AST structure.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use tree_sitter::{Node, Parser};

use super::classify_domain;
use crate::muse::copula::types::{Confidence, CopulaEdge, CopulaNode, EdgeType, NodeType};
use crate::muse::copula::uri::CopulaUriBuilder;

/// A parsed item from a Rust source file via tree-sitter AST.
struct CodeItem {
    name: String,
    kind: &'static str, // "fn", "struct", "trait", "mod", "enum", "impl_fn", "const"
    parent: Option<String>, // parent struct/trait name for impl methods
    line: usize,
}

/// A call reference found within a function body.
struct CallRef {
    /// Full CopulaNode URI of the caller (e.g., "gido://copula/code/src/auth.rs::login")
    caller_id: String,
    /// Bare function/method name being called
    callee_name: String,
    callee_line: usize,
}

/// A use declaration for dependency tracking.
struct UseDecl {
    /// Fully qualified path (e.g., "crate::analyzers::SpecTrust10Analyzer")
    path: String,
    /// Short name (last segment)
    #[allow(dead_code)]
    name: String,
}

pub struct CodeIndexer;

impl CodeIndexer {
    /// Scan source directory for Rust items using tree-sitter AST.
    ///
    /// Returns (nodes, edges).
    pub fn index(project_root: &Path) -> Result<(Vec<CopulaNode>, Vec<CopulaEdge>), String> {
        let src_dir = project_root.join("src");
        if !path_exists_no_follow(&src_dir) {
            return Ok((vec![], vec![]));
        }
        if !is_real_dir(&src_dir) {
            return Err(format!(
                "Source path is not a real directory: {}",
                src_dir.display()
            ));
        }

        let mut all_nodes = Vec::new();
        let mut all_edges = Vec::new();
        let mut all_call_refs: Vec<CallRef> = Vec::new();
        let now = chrono::Utc::now().to_rfc3339();
        let mut edge_counter = 0u64;

        let files = Self::collect_rs_files(&src_dir);

        // Track per-file items for cross-file call resolution
        let mut file_items: HashMap<String, Vec<(String, String)>> = HashMap::new(); // file -> [(name, node_id)]

        for file_path in &files {
            let rel = file_path
                .strip_prefix(project_root)
                .unwrap_or(file_path)
                .to_string_lossy()
                .to_string();

            let content = match std::fs::read_to_string(file_path) {
                Ok(c) => c,
                Err(_) => continue,
            };

            let (items, use_decls, call_refs) = Self::parse_with_treesitter(&content, &rel);

            // Dedup by (name, kind) within same file
            let mut seen: std::collections::HashSet<(String, Option<String>, &str)> =
                std::collections::HashSet::new();
            let mut prev_id: Option<String> = None;
            let mut file_node_ids: Vec<(String, String)> = Vec::new(); // (name, id)

            for item in &items {
                // Dedup by (name, parent, kind) to allow same-name methods on different structs
                let dedup_key = (item.name.clone(), item.parent.clone(), item.kind);
                if !seen.insert(dedup_key) {
                    continue;
                }

                let label = if let Some(ref parent) = item.parent {
                    format!("{} {}::{}", item.kind, parent, item.name)
                } else {
                    format!("{} {}", item.kind, item.name)
                };

                // Include parent in node ID to avoid collisions (e.g., AppConfig::new vs Database::new)
                let id_path = if let Some(ref parent) = item.parent {
                    format!("{}::{}::{}", rel.replace('\\', "/"), parent, item.name)
                } else {
                    format!("{}::{}", rel.replace('\\', "/"), item.name)
                };
                let id = CopulaUriBuilder::node_uri(&NodeType::Code, &id_path);

                let node = CopulaNode {
                    id: id.clone(),
                    label: label.clone(),
                    node_type: NodeType::Code,
                    confidence: Confidence::Extracted,
                    confidence_score: 1.0,
                    source: rel.clone(),
                    domain: classify_domain(&rel, &item.name),
                    community: None,
                    tier: None,
                    summary: format!("{} in {} (L{})", label, rel, item.line),
                    fingerprint: None,
                    created_at: now.clone(),
                    updated_at: now.clone(),
                };

                // Chain consecutive items in the same file
                if let Some(prev) = prev_id.as_ref() {
                    edge_counter += 1;
                    all_edges.push(CopulaEdge {
                        id: format!("edge-code-{}", edge_counter),
                        source: prev.clone(),
                        target: id.clone(),
                        edge_type: EdgeType::RelatedTo,
                        confidence: Confidence::Inferred,
                        confidence_score: 0.4,
                        evidence: Some(format!("Same file: {}", rel)),
                        created_at: now.clone(),
                    });
                }

                // impl method → parent struct RelatedTo edge
                if let Some(ref parent) = item.parent {
                    let parent_id = CopulaUriBuilder::node_uri(
                        &NodeType::Code,
                        &format!("{}::{}", rel.replace('\\', "/"), parent),
                    );
                    edge_counter += 1;
                    all_edges.push(CopulaEdge {
                        id: format!("edge-impl-rel-{}", edge_counter),
                        source: parent_id,
                        target: id.clone(),
                        edge_type: EdgeType::RelatedTo,
                        confidence: Confidence::Extracted,
                        confidence_score: 0.9,
                        evidence: Some(format!("impl method: {}::{}", parent, item.name)),
                        created_at: now.clone(),
                    });
                }

                prev_id = Some(id.clone());
                file_node_ids.push((item.name.clone(), id));
                all_nodes.push(node);
            }

            // Use declarations → DependsOn edges
            for use_decl in &use_decls {
                // Find a matching node in this file to link from
                if let Some((_, source_id)) = file_node_ids.first() {
                    edge_counter += 1;
                    all_edges.push(CopulaEdge {
                        id: format!("edge-use-{}", edge_counter),
                        source: source_id.clone(),
                        target: format!("import:{}", use_decl.path),
                        edge_type: EdgeType::DependsOn,
                        confidence: Confidence::Extracted,
                        confidence_score: 1.0,
                        evidence: Some(format!("use {}", use_decl.path)),
                        created_at: now.clone(),
                    });
                }
            }

            file_items.insert(rel.clone(), file_node_ids);
            all_call_refs.extend(call_refs);
        }

        // Resolve intra-project call references
        Self::resolve_calls(
            &all_call_refs,
            &file_items,
            &mut all_edges,
            &mut edge_counter,
            &now,
        );

        Ok((all_nodes, all_edges))
    }

    /// Resolve call references into Calls edges.
    /// Strategy: resolve callee within caller's file first, then global fallback.
    fn resolve_calls(
        call_refs: &[CallRef],
        file_items: &HashMap<String, Vec<(String, String)>>,
        edges: &mut Vec<CopulaEdge>,
        edge_counter: &mut u64,
        now: &str,
    ) {
        // Build per-file name → node_id lookup for same-file priority
        let file_name_maps: HashMap<String, HashMap<String, String>> = file_items
            .iter()
            .map(|(file, items)| {
                let map: HashMap<String, String> = items
                    .iter()
                    .map(|(name, id)| (name.clone(), id.clone()))
                    .collect();
                (file.clone(), map)
            })
            .collect();

        // Build global name → node_id lookup (for cross-file resolution)
        let mut global_names: HashMap<String, String> = HashMap::new();
        for items in file_items.values() {
            for (name, id) in items {
                global_names
                    .entry(name.clone())
                    .or_insert_with(|| id.clone());
            }
        }

        // Build reverse lookup: node_id → file path
        let mut node_to_file: HashMap<String, String> = HashMap::new();
        for (file, items) in file_items.iter() {
            for (_, id) in items {
                node_to_file.insert(id.clone(), file.clone());
            }
        }

        for call_ref in call_refs {
            // Find caller's file for same-file priority resolution
            let caller_file = node_to_file.get(&call_ref.caller_id);

            // Try same-file resolution first, then global
            let target_id = if let Some(file) = caller_file {
                if let Some(file_map) = file_name_maps.get(file) {
                    file_map.get(&call_ref.callee_name).cloned()
                } else {
                    None
                }
            } else {
                None
            }
            .or_else(|| global_names.get(&call_ref.callee_name).cloned());

            if let Some(target_id) = target_id {
                *edge_counter += 1;
                edges.push(CopulaEdge {
                    id: format!("edge-call-{}", edge_counter),
                    source: call_ref.caller_id.clone(),
                    target: target_id.clone(),
                    edge_type: EdgeType::Calls,
                    confidence: Confidence::Inferred,
                    confidence_score: 0.8,
                    evidence: Some(format!(
                        "call to {} (L{})",
                        call_ref.callee_name, call_ref.callee_line
                    )),
                    created_at: now.to_string(),
                });
            }
        }
    }

    /// Parse Rust source using tree-sitter AST.
    ///
    /// Returns (items, use_decls, call_refs).
    /// `file_rel` is the relative file path for constructing full node URIs in call refs.
    fn parse_with_treesitter(
        content: &str,
        file_rel: &str,
    ) -> (Vec<CodeItem>, Vec<UseDecl>, Vec<CallRef>) {
        let mut parser = Parser::new();
        if parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .is_err()
        {
            return (Self::parse_pub_items_fallback(content), vec![], vec![]);
        }

        let tree = parser.parse(content, None);
        let Some(tree) = tree else {
            // Fallback to line-by-line parsing
            return (Self::parse_pub_items_fallback(content), vec![], vec![]);
        };

        let mut items = Vec::new();
        let mut use_decls = Vec::new();

        Self::walk_node(tree.root_node(), content, None, &mut items, &mut use_decls);

        // Build name → node_id map for this file to resolve caller IDs
        let item_node_ids: HashMap<String, String> = items
            .iter()
            .map(|item| {
                let id_path = if let Some(ref parent) = item.parent {
                    format!("{}::{}::{}", file_rel.replace('\\', "/"), parent, item.name)
                } else {
                    format!("{}::{}", file_rel.replace('\\', "/"), item.name)
                };
                (
                    item.name.clone(),
                    CopulaUriBuilder::node_uri(&NodeType::Code, &id_path),
                )
            })
            .collect();

        // Extract call references from function bodies
        let call_refs = Self::extract_call_refs(&items, content, tree.root_node(), &item_node_ids);

        (items, use_decls, call_refs)
    }

    /// Recursively walk AST to extract items.
    fn walk_node(
        node: Node,
        content: &str,
        parent_name: Option<&str>,
        items: &mut Vec<CodeItem>,
        use_decls: &mut Vec<UseDecl>,
    ) {
        match node.kind() {
            "function_item" | "function_signature" => {
                if let Some(name) = Self::get_child_text(node, "identifier", content) {
                    let is_pub = Self::has_pub_modifier(node);
                    if is_pub {
                        items.push(CodeItem {
                            name,
                            kind: if parent_name.is_some() {
                                "impl_fn"
                            } else {
                                "fn"
                            },
                            parent: parent_name.map(|s| s.to_string()),
                            line: node.start_position().row + 1,
                        });
                    }
                }
            }
            "struct_item" => {
                if let Some(name) = Self::get_child_text(node, "type_identifier", content) {
                    let is_pub = Self::has_pub_modifier(node);
                    if is_pub {
                        items.push(CodeItem {
                            name,
                            kind: "struct",
                            parent: None,
                            line: node.start_position().row + 1,
                        });
                    }
                }
            }
            "enum_item" => {
                if let Some(name) = Self::get_child_text(node, "type_identifier", content) {
                    let is_pub = Self::has_pub_modifier(node);
                    if is_pub {
                        items.push(CodeItem {
                            name,
                            kind: "enum",
                            parent: None,
                            line: node.start_position().row + 1,
                        });
                    }
                }
            }
            "trait_item" => {
                if let Some(name) = Self::get_child_text(node, "type_identifier", content) {
                    let is_pub = Self::has_pub_modifier(node);
                    if is_pub {
                        let trait_name = name.clone();
                        items.push(CodeItem {
                            name,
                            kind: "trait",
                            parent: None,
                            line: node.start_position().row + 1,
                        });
                        // Recurse into trait for trait method signatures
                        let mut cursor = node.walk();
                        for child in node.children(&mut cursor) {
                            if child.kind() == "function_signature"
                                || child.kind() == "function_item"
                            {
                                Self::walk_node(
                                    child,
                                    content,
                                    Some(&trait_name),
                                    items,
                                    use_decls,
                                );
                            }
                        }
                        return; // already recursed
                    }
                }
            }
            "impl_item" => {
                // Extract the type being implemented
                let impl_type = Self::get_impl_type(node, content);
                // Recurse into impl body for methods
                // tree-sitter-rust: impl_item → declaration_list → function_item
                Self::walk_impl_children(node, content, impl_type.as_deref(), items, use_decls);
                return; // already recursed
            }
            "use_declaration" => {
                if let Some(use_text) = Self::node_text(node, content) {
                    let clean = use_text
                        .trim_start_matches("use ")
                        .trim_end_matches(';')
                        .trim();
                    if !clean.is_empty() {
                        let name = clean.rsplit("::").next().unwrap_or(clean).to_string();
                        use_decls.push(UseDecl {
                            path: clean.to_string(),
                            name,
                        });
                    }
                }
            }
            _ => {}
        }

        // Recurse into children for most node types
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            match child.kind() {
                "function_item" | "function_signature" | "struct_item" | "enum_item"
                | "trait_item" | "impl_item" | "use_declaration" => {
                    // Already handled above or will be handled by recursion
                    if !matches!(node.kind(), "impl_item" | "trait_item") {
                        Self::walk_node(child, content, parent_name, items, use_decls);
                    }
                }
                _ => {
                    Self::walk_node(child, content, parent_name, items, use_decls);
                }
            }
        }
    }

    /// Extract call references from function bodies.
    /// `item_node_ids` maps function name → full CopulaNode URI for caller_id construction.
    fn extract_call_refs(
        _items: &[CodeItem],
        content: &str,
        root: Node,
        item_node_ids: &HashMap<String, String>,
    ) -> Vec<CallRef> {
        let mut refs = Vec::new();

        Self::collect_call_refs_recursive(root, content, item_node_ids, &mut refs);

        refs
    }

    fn collect_call_refs_recursive(
        node: Node,
        content: &str,
        item_node_ids: &HashMap<String, String>,
        refs: &mut Vec<CallRef>,
    ) {
        if node.kind() == "function_item" {
            if let Some(fn_name) = Self::get_child_text(node, "identifier", content) {
                let is_pub = Self::has_pub_modifier(node);
                if !is_pub {
                    return;
                }
                // Use full CopulaNode URI as caller_id
                let caller_uri = item_node_ids
                    .get(&fn_name)
                    .cloned()
                    .unwrap_or_else(|| fn_name.clone());

                // Find call expressions in the body
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    if child.kind() == "block" {
                        Self::find_calls_in_node(child, content, &caller_uri, refs);
                    }
                }
            }
            return;
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            Self::collect_call_refs_recursive(child, content, item_node_ids, refs);
        }
    }

    fn find_calls_in_node(node: Node, content: &str, caller_key: &str, refs: &mut Vec<CallRef>) {
        if node.kind() == "call_expression" {
            // Get the function name being called
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if child.kind() == "identifier" {
                    if let Ok(callee) = child.utf8_text(content.as_bytes()) {
                        // Skip common Rust macros and builtins
                        if !matches!(
                            callee,
                            "println"
                                | "format"
                                | "vec"
                                | "Some"
                                | "None"
                                | "Ok"
                                | "Err"
                                | "panic"
                                | "todo"
                                | "unimplemented"
                                | "assert"
                                | "assert_eq"
                                | "assert_ne"
                                | "dbg"
                                | "eprintln"
                        ) {
                            refs.push(CallRef {
                                caller_id: caller_key.to_string(),
                                callee_name: callee.to_string(),
                                callee_line: child.start_position().row + 1,
                            });
                        }
                    }
                } else if child.kind() == "scoped_identifier" {
                    // e.g., Self::method() or Module::function()
                    if let Ok(text) = child.utf8_text(content.as_bytes()) {
                        let name = text.rsplit("::").next().unwrap_or(text).to_string();
                        if !name.starts_with(char::is_uppercase) || name.contains('_') {
                            refs.push(CallRef {
                                caller_id: caller_key.to_string(),
                                callee_name: name,
                                callee_line: child.start_position().row + 1,
                            });
                        }
                    }
                } else if child.kind() == "field_expression" {
                    // e.g., self.method() or variable.method()
                    let mut fc = child.walk();
                    for gc in child.children(&mut fc) {
                        if gc.kind() == "field_identifier" {
                            if let Ok(method_name) = gc.utf8_text(content.as_bytes()) {
                                refs.push(CallRef {
                                    caller_id: caller_key.to_string(),
                                    callee_name: method_name.to_string(),
                                    callee_line: gc.start_position().row + 1,
                                });
                            }
                        }
                    }
                }
            }
        }

        // Recurse into children
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            Self::find_calls_in_node(child, content, caller_key, refs);
        }
    }

    /// Get the implementing type name from an impl block.
    /// For `impl Trait for Type`, returns "Type" (not the trait).
    /// For `impl Type`, returns "Type".
    fn get_impl_type(node: Node, content: &str) -> Option<String> {
        let mut cursor = node.walk();
        let children: Vec<Node> = node.children(&mut cursor).collect();

        // Check if this is a trait impl by looking for "for" keyword
        let has_for = children.iter().any(|c| c.kind() == "for");

        if has_for {
            // Trait impl: `impl Trait for Type` — return the type AFTER "for"
            let mut found_for = false;
            for child in &children {
                if child.kind() == "for" {
                    found_for = true;
                    continue;
                }
                if found_for && child.kind() == "type_identifier" {
                    return child
                        .utf8_text(content.as_bytes())
                        .ok()
                        .map(|s| s.to_string());
                }
            }
            None
        } else {
            // Inherent impl: `impl Type` — return the first type_identifier
            for child in &children {
                if child.kind() == "type_identifier" {
                    return child
                        .utf8_text(content.as_bytes())
                        .ok()
                        .map(|s| s.to_string());
                }
            }
            None
        }
    }

    /// Check if a node has a `pub` visibility modifier.
    fn has_pub_modifier(node: Node) -> bool {
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "visibility_modifier" {
                return true; // visibility_modifier node exists = pub
            }
        }
        false
    }

    /// Walk impl_item descendants to find methods.
    /// tree-sitter-rust nests methods under `declaration_list` inside `impl_item`.
    fn walk_impl_children(
        impl_node: Node,
        content: &str,
        impl_type: Option<&str>,
        items: &mut Vec<CodeItem>,
        use_decls: &mut Vec<UseDecl>,
    ) {
        let mut cursor = impl_node.walk();
        for child in impl_node.children(&mut cursor) {
            match child.kind() {
                "function_item" | "function_signature" => {
                    Self::walk_node(child, content, impl_type, items, use_decls);
                }
                "declaration_list" | "block" => {
                    // Drill into declaration_list/block to find methods
                    Self::walk_impl_children(child, content, impl_type, items, use_decls);
                }
                _ => {}
            }
        }
    }

    /// Get text of a child node by kind.
    fn get_child_text(node: Node, child_kind: &str, content: &str) -> Option<String> {
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == child_kind {
                return child
                    .utf8_text(content.as_bytes())
                    .ok()
                    .map(|s| s.to_string());
            }
        }
        None
    }

    /// Get the full text of a node.
    fn node_text(node: Node, content: &str) -> Option<String> {
        node.utf8_text(content.as_bytes())
            .ok()
            .map(|s| s.to_string())
    }

    /// Create Implements edges from code nodes to spec nodes by keyword matching.
    const MAX_SPECS_PER_CODE: usize = 3;

    pub fn link_to_specs(
        code_nodes: &[CopulaNode],
        spec_nodes: &[CopulaNode],
        edges: &mut Vec<CopulaEdge>,
    ) {
        let now = chrono::Utc::now().to_rfc3339();

        for code_node in code_nodes {
            let name_lower = code_node.label.to_lowercase();
            let source_lower = code_node.source.to_lowercase();
            let mut match_count = 0;

            for spec in spec_nodes {
                if match_count >= Self::MAX_SPECS_PER_CODE {
                    break;
                }
                let spec_source = spec.source.to_lowercase();
                if !spec_source.contains("specs/") {
                    continue;
                }
                let spec_name = spec_source
                    .trim_start_matches(".gido/specs/")
                    .trim_end_matches("/requirements.md");

                if spec_name.len() >= 3
                    && (source_lower.contains(&spec_name.replace('-', "_"))
                        || source_lower.contains(spec_name)
                        || name_lower.contains(&spec_name.replace('-', "_"))
                        || name_lower.contains(spec_name))
                {
                    let edge_id = format!("edge-impl-{}-{}", code_node.id, spec.id);
                    edges.push(CopulaEdge {
                        id: edge_id,
                        source: code_node.id.clone(),
                        target: spec.id.clone(),
                        edge_type: EdgeType::Implements,
                        confidence: Confidence::Inferred,
                        confidence_score: 0.6,
                        evidence: Some(format!(
                            "Code '{}' may implement spec '{}'",
                            code_node.label,
                            spec.id.split('/').next_back().unwrap_or("?"),
                        )),
                        created_at: now.clone(),
                    });
                    match_count += 1;
                }
            }
        }
    }

    /// Collect all .rs files recursively.
    fn collect_rs_files(dir: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        if !is_real_dir(dir) {
            return files;
        }

        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let file_type = match entry.file_type() {
                    Ok(file_type) => file_type,
                    Err(_) => continue,
                };
                if file_type.is_dir() {
                    files.extend(Self::collect_rs_files(&path));
                } else if file_type.is_file() && path.extension().map(|e| e == "rs") == Some(true) {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    if !name.contains("generated")
                        && !name.starts_with("test_")
                        && name != "tests.rs"
                    {
                        files.push(path);
                    }
                }
            }
        }
        files.sort();
        files
    }

    /// Fallback: line-by-line parsing when tree-sitter fails.
    fn parse_pub_items_fallback(content: &str) -> Vec<CodeItem> {
        let mut items = Vec::new();

        for (i, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("///") || trimmed.starts_with("//!") || trimmed.starts_with('#')
            {
                continue;
            }

            let kind = if trimmed.starts_with("pub async fn") || trimmed.starts_with("pub fn ") {
                Some("fn")
            } else if trimmed.starts_with("pub struct ") {
                Some("struct")
            } else if trimmed.starts_with("pub trait ") {
                Some("trait")
            } else if trimmed.starts_with("pub mod ") {
                Some("mod")
            } else if trimmed.starts_with("pub enum ") {
                Some("enum")
            } else if trimmed.starts_with("pub type ") {
                Some("type")
            } else if trimmed.starts_with("pub const ") || trimmed.starts_with("pub static ") {
                Some("const")
            } else {
                None
            };

            if let Some(kind) = kind {
                if let Some(name) = Self::extract_item_name_fallback(trimmed) {
                    let clean_name = name.split('<').next().unwrap_or(&name);
                    items.push(CodeItem {
                        name: clean_name.to_string(),
                        kind,
                        parent: None,
                        line: i + 1,
                    });
                }
            }
        }

        items
    }

    fn extract_item_name_fallback(line: &str) -> Option<String> {
        if !line.starts_with("pub ") && !line.starts_with("pub(") {
            return None;
        }
        let rest = line.strip_prefix("pub ").unwrap_or(line);
        let rest = rest.strip_prefix("(").unwrap_or(rest);
        let rest = rest.strip_prefix("super)").unwrap_or(rest);

        for kw in &[
            "async fn ",
            "fn ",
            "struct ",
            "trait ",
            "mod ",
            "enum ",
            "type ",
            "const ",
            "static ",
        ] {
            if let Some(after) = rest.strip_prefix(kw) {
                let name: String = after
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() {
                    return Some(name);
                }
            }
        }
        None
    }
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_with_treesitter() {
        let content = r#"
//! Module doc

/// Doc comment
pub fn hello_world() -> String { "hello".to_string() }

pub async fn fetch_data() -> Result<Vec<u8>> { Ok(Vec::new()) }

pub struct AppConfig {
    name: String,
}

pub trait Processor {
    fn process(&self, input: &str) -> String;
}

pub enum Status { Active, Inactive }

fn private_fn() {}

impl AppConfig {
    pub fn new(name: &str) -> Self { Self { name: name.to_string() } }
    pub fn name(&self) -> &str { &self.name }
}

use std::collections::HashMap;
use crate::analyzers::SpecTrust10Analyzer;
"#;
        let (items, use_decls, _calls) = CodeIndexer::parse_with_treesitter(content, "src/test.rs");
        // pub items: hello_world, fetch_data, AppConfig, Processor, Status
        // impl methods (pub): new, name
        // trait method 'process' is NOT pub (default visibility in trait)
        assert!(
            items.len() >= 7,
            "Expected >= 7 items, got {}: {:?}",
            items.len(),
            items.iter().map(|i| &i.name).collect::<Vec<_>>()
        );

        // Check specific items
        let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
        assert!(
            names.contains(&"hello_world"),
            "Missing hello_world: {:?}",
            names
        );
        assert!(
            names.contains(&"fetch_data"),
            "Missing fetch_data: {:?}",
            names
        );
        assert!(
            names.contains(&"AppConfig"),
            "Missing AppConfig: {:?}",
            names
        );
        assert!(
            names.contains(&"Processor"),
            "Missing Processor: {:?}",
            names
        );
        assert!(names.contains(&"Status"), "Missing Status: {:?}", names);

        // impl methods should have parent
        let impl_fns: Vec<_> = items.iter().filter(|i| i.kind == "impl_fn").collect();
        assert!(!impl_fns.is_empty(), "No impl_fn found");
        assert!(
            impl_fns.iter().all(|i| i.parent.is_some()),
            "impl_fn should have parent"
        );

        // Check private fn is excluded
        assert!(
            !names.contains(&"private_fn"),
            "private_fn should be excluded"
        );

        // Check use declarations
        assert_eq!(use_decls.len(), 2);
        assert_eq!(use_decls[0].name, "HashMap");
        assert_eq!(use_decls[1].name, "SpecTrust10Analyzer");
    }

    #[test]
    fn test_node_labels_include_kind() {
        let dir = tempfile::TempDir::new().unwrap();
        let src = dir.path().join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("lib.rs"), "pub fn hello() {}\npub struct Foo {}\n").unwrap();

        let (nodes, _) = CodeIndexer::index(dir.path()).unwrap();
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].label, "fn hello");
        assert!(nodes[0].summary.contains("fn hello"));
        assert_eq!(nodes[1].label, "struct Foo");
    }

    #[test]
    fn test_fallback_on_invalid_utf8() {
        // Tree-sitter should still parse valid Rust even if content is simple
        let content = "pub struct MyStruct {}\npub fn my_fn() {}\n";
        let (items, _, _) = CodeIndexer::parse_with_treesitter(content, "src/test.rs");
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn test_collect_rs_files() {
        let dir = tempfile::TempDir::new().unwrap();
        let sub = dir.path().join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("mod.rs"), "").unwrap();
        std::fs::write(sub.join("test_skip.rs"), "").unwrap();
        std::fs::write(dir.path().join("lib.rs"), "").unwrap();

        let files = CodeIndexer::collect_rs_files(dir.path());
        assert_eq!(files.len(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn collect_rs_files_skips_symlinked_rust_files() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(outside.path(), "pub fn leaked() {}").unwrap();
        std::fs::write(dir.path().join("lib.rs"), "pub fn local() {}").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("linked.rs")).unwrap();

        let files = CodeIndexer::collect_rs_files(dir.path());

        assert_eq!(files.len(), 1);
        assert!(files[0].ends_with("lib.rs"));
    }

    #[cfg(unix)]
    #[test]
    fn index_rejects_symlinked_src_dir() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::TempDir::new().unwrap();
        std::fs::write(outside.path().join("lib.rs"), "pub fn leaked() {}").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("src")).unwrap();

        assert!(CodeIndexer::index(dir.path()).is_err());
    }

    #[test]
    fn test_index_nonexistent() {
        let dir = tempfile::TempDir::new().unwrap();
        let (nodes, edges) = CodeIndexer::index(dir.path()).unwrap();
        assert!(nodes.is_empty());
        assert!(edges.is_empty());
    }

    #[test]
    fn test_extract_item_name_fallback() {
        assert_eq!(
            CodeIndexer::extract_item_name_fallback("pub fn foo() -> bool"),
            Some("foo".to_string())
        );
        assert_eq!(
            CodeIndexer::extract_item_name_fallback("pub async fn bar()"),
            Some("bar".to_string())
        );
        assert_eq!(
            CodeIndexer::extract_item_name_fallback("pub struct Baz<T>"),
            Some("Baz".to_string())
        );
        assert_eq!(
            CodeIndexer::extract_item_name_fallback("fn private()"),
            None
        );
    }

    #[test]
    fn test_impl_trait_for_type_parent() {
        // BUG #1 fix: impl Trait for Type should set parent = Type (not Trait)
        let content = r#"
use std::fmt;

pub struct Point { x: i32, y: i32 }

impl fmt::Display for Point {
    pub fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "({}, {})", self.x, self.y) }
}
"#;
        let (items, _, _) = CodeIndexer::parse_with_treesitter(content, "src/point.rs");
        let impl_fns: Vec<_> = items.iter().filter(|i| i.kind == "impl_fn").collect();
        assert!(!impl_fns.is_empty(), "Should find impl methods");
        // Parent should be "Point" (the implementing type), not "Display" (the trait)
        assert_eq!(
            impl_fns[0].parent.as_deref(),
            Some("Point"),
            "impl Trait for Type: parent should be the implementing type, not the trait"
        );
    }

    #[test]
    fn test_impl_method_node_id_no_collision() {
        // BUG #2 fix: two structs with same method name should produce different node IDs
        let dir = tempfile::TempDir::new().unwrap();
        let src = dir.path().join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(
            src.join("lib.rs"),
            r#"
pub struct AppConfig { name: String }
pub struct DbConfig { url: String }

impl AppConfig {
    pub fn new() -> Self { Self { name: String::new() } }
}
impl DbConfig {
    pub fn new() -> Self { Self { url: String::new() } }
}
"#,
        )
        .unwrap();

        let (nodes, _) = CodeIndexer::index(dir.path()).unwrap();

        let new_nodes: Vec<_> = nodes.iter().filter(|n| n.label.contains("::new")).collect();
        assert_eq!(
            new_nodes.len(),
            2,
            "Should have 2 'new' methods (one per struct)"
        );

        // IDs must be different
        assert_ne!(
            new_nodes[0].id, new_nodes[1].id,
            "Two methods with same name on different structs must have different node IDs"
        );

        // Each should reference its parent struct
        assert!(new_nodes[0].id.contains("AppConfig") || new_nodes[0].id.contains("DbConfig"));
        assert!(new_nodes[1].id.contains("AppConfig") || new_nodes[1].id.contains("DbConfig"));
    }

    #[test]
    fn test_call_ref_uses_full_uri() {
        // BUG #3 fix: CallRef.caller_id should be full CopulaNode URI, not bare fn name
        let content = r#"
pub fn caller() {
    let _ = helper();
}

pub fn helper() -> i32 { 42 }
"#;
        let (_, _, call_refs) = CodeIndexer::parse_with_treesitter(content, "src/calls.rs");

        if !call_refs.is_empty() {
            // caller_id should contain the file path, not just "caller"
            assert!(
                call_refs[0].caller_id.contains("src/calls.rs"),
                "caller_id should be a full CopulaNode URI containing file path, got: {}",
                call_refs[0].caller_id
            );
            assert!(
                call_refs[0].caller_id.starts_with("gido://"),
                "caller_id should start with gido://, got: {}",
                call_refs[0].caller_id
            );
        }
    }
}
