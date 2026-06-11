//! 실제 소스 코드 파일 간의 의존성 분석
//!
//! tree-sitter를 사용하여 import/require 관계를 파싱하고 의존성 그래프 생성

use axum::{
    extract::{Path, Query},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path as StdPath, PathBuf};

use super::super::helpers::{find_specs_dir, safe_spec_dir_path};

#[derive(Deserialize)]
pub struct CodeDepsQuery {
    pub path: Option<String>,
    pub lang: Option<String>,
}

#[derive(Serialize)]
pub struct CodeDepsResponse {
    pub project_path: String,
    pub total_files: usize,
    pub dependencies: Vec<CodeDependency>,
    pub mermaid_diagram: String,
    pub languages: HashMap<String, usize>,
}

#[derive(Serialize)]
pub struct CodeDependency {
    pub from: String,
    pub to: String,
    #[serde(rename = "type")]
    pub dep_type: String,
    pub language: String,
}

/// 소스 코드 의존성 분석 API
pub async fn code_dependencies_handler(
    Path(id): Path<String>,
    Query(query): Query<CodeDepsQuery>,
) -> Result<Json<CodeDepsResponse>, StatusCode> {
    // 스펙 디렉토리 찾기
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_path = safe_spec_dir_path(&specs_dir, &id).map_err(|_| StatusCode::BAD_REQUEST)?;

    if !spec_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    // requirements.md에서 프로젝트 경로 추출
    let req_path = spec_path.join("requirements.md");
    let project_base = if let Ok(content) = std::fs::read_to_string(&req_path) {
        extract_project_path(&content, &id)
    } else {
        // 기본 경로: 현재 디렉토리
        current_dir_or_dot()
    };

    let lang = query.lang.as_deref().unwrap_or("all");
    let target_path = resolve_code_deps_target_path(&project_base, query.path.as_deref())?;

    // 의존성 분석
    let deps = analyze_dependencies(&target_path, lang)?;

    let total_files = deps.len();
    let languages = count_languages(&deps);

    // Mermaid 다이어그램 생성
    let mermaid_diagram = generate_mermaid(&deps, &id);

    Ok(Json(CodeDepsResponse {
        project_path: target_path.to_string_lossy().to_string(),
        total_files,
        dependencies: deps,
        mermaid_diagram,
        languages,
    }))
}

fn current_dir_or_dot() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn compile_regex(pattern: &str) -> Result<regex::Regex, regex::Error> {
    regex::Regex::new(pattern)
}

fn safe_code_deps_relative_path(path: &str) -> Option<PathBuf> {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed == "." {
        return Some(PathBuf::from("."));
    }
    if trimmed.contains('\\') {
        return None;
    }

    let relative = PathBuf::from(trimmed);
    let safe = relative
        .components()
        .all(|component| matches!(component, Component::Normal(_) | Component::CurDir));

    safe.then_some(relative)
}

fn resolve_code_deps_target_path(
    project_base: &StdPath,
    query_path: Option<&str>,
) -> Result<PathBuf, StatusCode> {
    let target = match query_path {
        Some(path) => {
            let relative = safe_code_deps_relative_path(path).ok_or(StatusCode::BAD_REQUEST)?;
            project_base.join(relative)
        }
        None => project_base.to_path_buf(),
    };

    ensure_code_deps_target_path(project_base, &target)?;
    Ok(target)
}

fn ensure_code_deps_target_path(
    project_base: &StdPath,
    target_path: &StdPath,
) -> Result<(), StatusCode> {
    if path_exists_no_follow(project_base) && !is_real_dir(project_base) {
        return Err(StatusCode::BAD_REQUEST);
    }

    if !path_exists_no_follow(target_path) {
        return Ok(());
    }

    if !is_real_dir(target_path) && !is_real_file(target_path) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let base = project_base
        .canonicalize()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let target = target_path
        .canonicalize()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if target != base && !target.starts_with(&base) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(())
}

fn path_exists_no_follow(path: &StdPath) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

fn is_real_dir(path: &StdPath) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
}

fn is_real_file(path: &StdPath) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

/// requirements.md에서 프로젝트 경로 추출
fn extract_project_path(content: &str, spec_id: &str) -> PathBuf {
    // related_files 필드에서 첫 번째 경로 추출
    let Ok(re) = compile_regex(r#"related_files:\s*\n\s*-\s*"([^"]+)""#) else {
        return spec_id.replace('-', "/").into();
    };
    if let Some(caps) = re.captures(content) {
        let first_file = &caps[1];
        // 파일 경로에서 프로젝트 루트 추출 (예: src/main/java/... → 프로젝트 루트)
        if let Some(idx) = first_file.find("src") {
            safe_code_deps_relative_path(&first_file[..idx]).unwrap_or_else(current_dir_or_dot)
        } else {
            current_dir_or_dot()
        }
    } else {
        // spec_id에서 경로 유추
        spec_id.replace('-', "/").into()
    }
}

/// 의존성 분석 (tree-sitter 또는 regex 기반)
fn analyze_dependencies(
    project_path: &StdPath,
    lang_filter: &str,
) -> Result<Vec<CodeDependency>, StatusCode> {
    let mut dependencies = Vec::new();

    // 지원하는 언어별 확장자
    let extensions = if lang_filter == "all" || lang_filter.is_empty() {
        vec![
            ("java", "java"),
            ("ts", "typescript"),
            ("tsx", "typescript"),
            ("js", "javascript"),
            ("jsx", "javascript"),
            ("py", "python"),
            ("go", "go"),
        ]
    } else {
        match lang_filter {
            "java" => vec![("java", "java")],
            "typescript" | "ts" => vec![("ts", "typescript"), ("tsx", "typescript")],
            "javascript" | "js" => vec![("js", "javascript"), ("jsx", "javascript")],
            "python" | "py" => vec![("py", "python")],
            "go" => vec![("go", "go")],
            _ => return Ok(dependencies),
        }
    };

    if is_real_file(project_path) {
        if let Some(language) = language_for_path(project_path, &extensions) {
            dependencies.extend(extract_file_imports(project_path, language));
        }
        return Ok(dependencies);
    }

    if !is_real_dir(project_path) {
        return Ok(dependencies);
    }

    for entry in walkdir::WalkDir::new(project_path)
        .follow_links(false)
        .max_depth(30)
        .into_iter()
        .filter_map(|entry| entry.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }

        if let Some(language) = language_for_path(entry.path(), &extensions) {
            let file_deps = extract_file_imports(entry.path(), language);
            dependencies.extend(file_deps);
        }
    }

    Ok(dependencies)
}

fn language_for_path<'a>(path: &StdPath, extensions: &'a [(&str, &str)]) -> Option<&'a str> {
    let ext = path.extension().and_then(|ext| ext.to_str())?;
    extensions
        .iter()
        .find_map(|(candidate, language)| (*candidate == ext).then_some(*language))
}

/// 파일에서 import 문 추출 (regex 기반)
fn extract_file_imports(file_path: &StdPath, language: &str) -> Vec<CodeDependency> {
    let mut deps = Vec::new();

    let content = match std::fs::read_to_string(file_path) {
        Ok(c) => c,
        Err(_) => return deps,
    };

    let file_name = file_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    let imports = match language {
        "java" => extract_java_imports(&content),
        "typescript" | "javascript" => extract_js_imports(&content),
        "python" => extract_python_imports(&content),
        "go" => extract_go_imports(&content),
        _ => return deps,
    };

    for import in imports {
        deps.push(CodeDependency {
            from: file_name.clone(),
            to: import,
            dep_type: "imports".to_string(),
            language: language.to_string(),
        });
    }

    deps
}

/// Java import 추출
fn extract_java_imports(content: &str) -> Vec<String> {
    let Ok(re) = compile_regex(r#"import\s+static\s+([^{;]+);"#) else {
        return Vec::new();
    };
    let Ok(re_static) = compile_regex(r#"import\s+([^{;]+);"#) else {
        return Vec::new();
    };

    let mut imports = HashSet::new();

    for caps in re.captures_iter(content) {
        if let Some(import) = caps.get(1) {
            let import_path = import.as_str().trim();
            // 클래스 이름만 추출
            if let Some(last) = import_path.split('.').next_back() {
                imports.insert(last.to_string());
            }
        }
    }

    for caps in re_static.captures_iter(content) {
        if let Some(import) = caps.get(1) {
            let import_path = import.as_str().trim();
            if let Some(last) = import_path.split('.').next_back() {
                imports.insert(last.to_string());
            }
        }
    }

    imports.into_iter().collect()
}

/// JavaScript/TypeScript import 추출
fn extract_js_imports(content: &str) -> Vec<String> {
    let mut imports = HashSet::new();

    // import { ... } from '...'
    let Ok(re1) =
        compile_regex(r#"import\s+(?:\{[^}]*\}|\*\s+as\s+\w+|\w+)\s+from\s+['"]([^'"]+)['"]"#)
    else {
        return Vec::new();
    };
    for caps in re1.captures_iter(content) {
        if let Some(path) = caps.get(1) {
            let import_path = path.as_str();
            // 로컬 경로만 포함
            if import_path.starts_with('.') || import_path.starts_with('/') {
                if let Some(name) = import_path.split('/').next_back() {
                    imports.insert(name.to_string());
                }
            }
        }
    }

    // require('...')
    let Ok(re2) = compile_regex(r#"require\(['"]([^'"]+)['"]\)"#) else {
        return imports.into_iter().collect();
    };
    for caps in re2.captures_iter(content) {
        if let Some(path) = caps.get(1) {
            let import_path = path.as_str();
            if import_path.starts_with('.') || import_path.starts_with('/') {
                if let Some(name) = import_path.split('/').next_back() {
                    imports.insert(name.to_string());
                }
            }
        }
    }

    imports.into_iter().collect()
}

/// Python import 추출
fn extract_python_imports(content: &str) -> Vec<String> {
    let mut imports = HashSet::new();

    // import xxx
    let Ok(re1) = compile_regex(r#"^import\s+([^\s#]+)"#) else {
        return Vec::new();
    };
    for caps in re1.captures_iter(content) {
        if let Some(module) = caps.get(1) {
            if let Some(name) = module.as_str().split('.').next_back() {
                imports.insert(name.to_string());
            }
        }
    }

    // from xxx import yyy
    let Ok(re2) = compile_regex(r#"^from\s+([^\s#]+)\s+import"#) else {
        return imports.into_iter().collect();
    };
    for caps in re2.captures_iter(content) {
        if let Some(module) = caps.get(1) {
            if let Some(name) = module.as_str().split('.').next_back() {
                imports.insert(name.to_string());
            }
        }
    }

    imports.into_iter().collect()
}

/// Go import 추출
fn extract_go_imports(content: &str) -> Vec<String> {
    let Ok(re) = compile_regex(r#""(.*?)"#) else {
        return Vec::new();
    };
    let mut imports = HashSet::new();

    let in_import = content
        .find("import")
        .and_then(|start| content[start..].find('('))
        .is_some();

    if in_import {
        // multi-line import
        for caps in re.captures_iter(content) {
            if let Some(path) = caps.get(1) {
                let import_path = path.as_str();
                if import_path.contains('/') {
                    if let Some(name) = import_path.split('/').next_back() {
                        imports.insert(name.to_string());
                    }
                } else {
                    imports.insert(import_path.to_string());
                }
            }
        }
    } else {
        // single line
        let Ok(re_single) = compile_regex(r#"import\s+"([^"]+)""#) else {
            return imports.into_iter().collect();
        };
        for caps in re_single.captures_iter(content) {
            if let Some(path) = caps.get(1) {
                if let Some(name) = path.as_str().split('/').next_back() {
                    imports.insert(name.to_string());
                }
            }
        }
    }

    imports.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_dir_or_dot_returns_a_usable_path() {
        assert!(!current_dir_or_dot().as_os_str().is_empty());
    }

    #[test]
    fn compile_regex_reports_invalid_patterns() {
        assert!(compile_regex("(").is_err());
    }

    #[test]
    fn safe_code_deps_relative_path_accepts_project_local_paths() {
        assert_eq!(
            safe_code_deps_relative_path("src/main.rs").expect("safe path"),
            PathBuf::from("src/main.rs")
        );
        assert_eq!(
            safe_code_deps_relative_path("").expect("empty path uses base"),
            PathBuf::from(".")
        );
        assert_eq!(
            safe_code_deps_relative_path(" . ").expect("dot path uses base"),
            PathBuf::from(".")
        );
    }

    #[test]
    fn safe_code_deps_relative_path_rejects_escape_paths() {
        for path in ["../src", "src/../Cargo.toml", "/tmp/src", r"src\main.rs"] {
            assert!(safe_code_deps_relative_path(path).is_none());
        }
    }

    #[test]
    fn resolve_code_deps_target_path_rejects_unsafe_query_paths() {
        let project_base = StdPath::new("/repo/project");

        assert_eq!(
            resolve_code_deps_target_path(project_base, Some("src")).expect("safe query path"),
            PathBuf::from("/repo/project/src")
        );
        assert_eq!(
            resolve_code_deps_target_path(project_base, Some("../outside"))
                .expect_err("unsafe query path"),
            StatusCode::BAD_REQUEST
        );
    }

    #[cfg(unix)]
    #[test]
    fn resolve_code_deps_target_path_rejects_symlinked_query_dirs() {
        let project = tempfile::tempdir().expect("project dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::os::unix::fs::symlink(outside.path(), project.path().join("src"))
            .expect("src symlink");

        assert_eq!(
            resolve_code_deps_target_path(project.path(), Some("src"))
                .expect_err("symlinked query dir must be rejected"),
            StatusCode::BAD_REQUEST
        );
    }

    #[cfg(unix)]
    #[test]
    fn resolve_code_deps_target_path_rejects_symlinked_project_base() {
        let root = tempfile::tempdir().expect("root dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::os::unix::fs::symlink(outside.path(), root.path().join("project"))
            .expect("project symlink");

        assert_eq!(
            resolve_code_deps_target_path(&root.path().join("project"), None)
                .expect_err("symlinked project base must be rejected"),
            StatusCode::BAD_REQUEST
        );
    }

    #[cfg(unix)]
    #[test]
    fn analyze_dependencies_does_not_follow_symlinked_dirs() {
        let project = tempfile::tempdir().expect("project dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::fs::write(project.path().join("local.py"), "import os\n").expect("local file");
        std::fs::write(outside.path().join("outside.py"), "import sys\n").expect("outside file");
        std::os::unix::fs::symlink(outside.path(), project.path().join("linked"))
            .expect("linked dir");

        let deps = analyze_dependencies(project.path(), "python").expect("dependencies");

        assert!(deps.iter().any(|dep| dep.from == "local.py"));
        assert!(!deps.iter().any(|dep| dep.from == "outside.py"));
    }

    #[test]
    fn extract_project_path_normalizes_empty_src_prefix_to_dot() {
        let content = r#"related_files:
  - "src/main.rs"
"#;

        assert_eq!(
            extract_project_path(content, "demo-spec"),
            PathBuf::from(".")
        );
    }

    #[test]
    fn extract_project_path_falls_back_for_unsafe_related_prefix() {
        let content = r#"related_files:
  - "../src/main.rs"
"#;

        assert_eq!(
            extract_project_path(content, "demo-spec"),
            current_dir_or_dot()
        );
    }
}

/// 언어별 파일 수 집계
fn count_languages(deps: &[CodeDependency]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for dep in deps {
        *counts.entry(dep.language.clone()).or_insert(0) += 1;
    }
    counts
}

/// Mermaid 다이어그램 생성
fn generate_mermaid(deps: &[CodeDependency], _spec_id: &str) -> String {
    let mut graph = String::from("graph TD\n");

    // 노드 집합 (중복 제거)
    let mut nodes: HashSet<String> = HashSet::new();
    for dep in deps {
        nodes.insert(dep.from.clone());
        nodes.insert(dep.to.clone());
    }

    // 노드 정의
    for node in &nodes {
        graph.push_str(&format!("    {}[{}]\n", node.replace('.', "_"), node));
    }

    // 엣지 정의
    let mut added_edges: HashSet<String> = HashSet::new();
    for dep in deps {
        let edge_key = format!(
            "{} --> {}",
            dep.from.replace('.', "_"),
            dep.to.replace('.', "_")
        );
        if !added_edges.contains(&edge_key) {
            graph.push_str(&format!(
                "    {} --> {} : {}\n",
                dep.from.replace('.', "_"),
                dep.to.replace('.', "_"),
                dep.dep_type
            ));
            added_edges.insert(edge_key);
        }
    }

    // 스타일
    graph.push_str("\n    classDef java fill:#f96,stroke:#333,stroke-width:2px\n");
    graph.push_str("    classDef typescript fill:#3178c6,stroke:#333,stroke-width:2px\n");
    graph.push_str("    classDef javascript fill:#f7df1e,stroke:#333,stroke-width:2px\n");
    graph.push_str("    classDef python fill:#3776ab,stroke:#333,stroke-width:2px\n");
    graph.push_str("    classDef go fill:#00add8,stroke:#333,stroke-width:2px\n");

    graph
}
