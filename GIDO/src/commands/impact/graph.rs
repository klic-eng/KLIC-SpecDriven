//! 의존성 그래프 생성

use colored::Colorize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;
use regex::Regex;

use super::types::{DependencyGraph, FileDependency};
use super::helpers::{is_excluded_dir, normalize_path};

/// 의존성 그래프 핸들러
pub fn handle_dependency_graph(
    scan_path: &str,
    format: &str,
    output: Option<&str>,
) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🕸️ Dependency Graph".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n  {} 경로: {}", "📁".cyan(), scan_path);
    println!("  {} 형식: {}", "📊".cyan(), format);

    // 그래프 구축
    println!("\n  {}", "의존성 분석 중...".yellow());
    let graph = build_dependency_graph(scan_path, false)?;

    println!("    파일: {} 개", graph.files.len());
    println!("    의존성: {} 개", graph.edges.len());

    // 그래프 생성
    let graph_content = match format {
        "dot" => generate_dot_graph(&graph),
        _ => generate_mermaid_graph(&graph),
    };

    // 출력
    if let Some(output_path) = output {
        fs::write(output_path, &graph_content)
            .map_err(|e| format!("파일 저장 실패: {}", e))?;
        println!("\n  {} {}", "✅".green(), output_path);
    } else {
        println!("\n{}", "─".repeat(50));
        println!("{}", graph_content);
    }

    Ok(())
}

/// 의존성 그래프 구축
pub fn build_dependency_graph(scan_path: &str, verbose: bool) -> Result<DependencyGraph, String> {
    let mut graph = DependencyGraph::default();
    let extensions = ["rs", "ts", "tsx", "js", "jsx", "py", "go"];

    // 1단계: 모든 파일 스캔
    for entry in WalkDir::new(scan_path)
        .into_iter()
        .filter_entry(|e| !is_excluded_dir(e.path()))
        .filter_map(|e| e.ok())
    {
        let file_path = entry.path();
        if !file_path.is_file() {
            continue;
        }

        let ext = file_path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !extensions.contains(&ext) {
            continue;
        }

        if let Ok(content) = fs::read_to_string(file_path) {
            let path_str = normalize_path(&file_path.display().to_string());
            let imports = extract_imports(&content, &path_str);

            graph.files.insert(path_str.clone(), FileDependency {
                path: path_str.clone(),
                imports: imports.clone(),
                imported_by: Vec::new(),
                functions: extract_function_names(&content),
                calls: Vec::new(),
            });

            // 엣지 추가
            for imp in &imports {
                graph.edges.push((path_str.clone(), imp.clone()));
            }

            if verbose {
                println!("    {} {} ({} imports)", "✓".green(), path_str, imports.len());
            }
        }
    }

    // 2단계: 역방향 참조 구축
    for (from, to) in &graph.edges {
        if let Some(dep) = graph.files.get_mut(to) {
            dep.imported_by.push(from.clone());
        }
    }

    Ok(graph)
}

/// Import 문 추출
pub fn extract_imports(content: &str, file_path: &str) -> Vec<String> {
    let mut imports = Vec::new();

    // Rust: use crate::..., use super::..., mod ...
    let rust_re = Regex::new(r#"(?:use|mod)\s+((?:crate|super|self)?(?:::\w+)+)"#).unwrap();

    // JavaScript/TypeScript: import ... from '...'
    let js_re = Regex::new(r#"(?:import|from)\s+['"]([^'"]+)['"]"#).unwrap();

    // Python: from ... import ..., import ...
    let py_re = Regex::new(r#"(?:from|import)\s+([\w.]+)"#).unwrap();

    // Go: import "..."
    let go_re = Regex::new(r#"import\s+(?:\w+\s+)?["']([^"']+)["']"#).unwrap();

    let ext = Path::new(file_path).extension().and_then(|e| e.to_str()).unwrap_or("");

    let patterns: Vec<&Regex> = match ext {
        "rs" => vec![&rust_re],
        "ts" | "tsx" | "js" | "jsx" => vec![&js_re],
        "py" => vec![&py_re],
        "go" => vec![&go_re],
        _ => vec![&rust_re, &js_re, &py_re, &go_re],
    };

    for pattern in patterns {
        for cap in pattern.captures_iter(content) {
            if let Some(imp) = cap.get(1) {
                imports.push(imp.as_str().to_string());
            }
        }
    }

    imports
}

/// 함수 이름 추출
pub fn extract_function_names(content: &str) -> Vec<String> {
    let mut functions = Vec::new();

    let patterns = [
        r"fn\s+(\w+)\s*[<(]",
        r"function\s+(\w+)\s*\(",
        r"def\s+(\w+)\s*\(",
        r"func\s+(\w+)\s*\(",
    ];

    for pattern in patterns {
        if let Ok(re) = Regex::new(pattern) {
            for cap in re.captures_iter(content) {
                if let Some(func) = cap.get(1) {
                    functions.push(func.as_str().to_string());
                }
            }
        }
    }

    functions
}

/// Mermaid 그래프 생성
fn generate_mermaid_graph(graph: &DependencyGraph) -> String {
    let mut mmd = String::from("---\ntitle: Dependency Graph\n---\n");
    mmd.push_str("flowchart LR\n\n");

    // 노드 생성 (짧은 이름 사용)
    let mut node_ids: HashMap<String, String> = HashMap::new();
    for (i, path) in graph.files.keys().enumerate() {
        let short_name = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(path);
        let node_id = format!("N{}", i);
        mmd.push_str(&format!("    {}[\"{}\"]\n", node_id, short_name));
        node_ids.insert(path.clone(), node_id);
    }

    mmd.push_str("\n");

    // 엣지 생성
    for (from, to) in &graph.edges {
        if let (Some(from_id), Some(to_id)) = (node_ids.get(from), node_ids.get(to)) {
            mmd.push_str(&format!("    {} --> {}\n", from_id, to_id));
        }
    }

    mmd
}

/// DOT 그래프 생성
fn generate_dot_graph(graph: &DependencyGraph) -> String {
    let mut dot = String::from("digraph Dependencies {\n");
    dot.push_str("    rankdir=LR;\n");
    dot.push_str("    node [shape=box, fontname=\"Courier\", fontsize=10];\n\n");

    // 노드
    for path in graph.files.keys() {
        let short_name = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(path);
        let safe_id = path.replace("/", "_").replace(".", "_").replace("-", "_");
        dot.push_str(&format!("    {} [label=\"{}\"];\n", safe_id, short_name));
    }

    dot.push_str("\n");

    // 엣지
    for (from, to) in &graph.edges {
        let from_id = from.replace("/", "_").replace(".", "_").replace("-", "_");
        let to_id = to.replace("/", "_").replace(".", "_").replace("-", "_");
        dot.push_str(&format!("    {} -> {};\n", from_id, to_id));
    }

    dot.push_str("}\n");
    dot
}
