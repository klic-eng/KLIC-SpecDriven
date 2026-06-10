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
use std::path::{Path as StdPath, PathBuf};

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
    let specs_dir = super::super::helpers::find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_path = spec_dir_path(&specs_dir, &id)?;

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
    let target_path = if let Some(ref p) = query.path {
        project_base.join(p)
    } else {
        project_base
    };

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

fn spec_dir_path(specs_dir: &StdPath, id: &str) -> Result<PathBuf, StatusCode> {
    if id.is_empty() || id.starts_with('/') || id.starts_with('\\') || id.contains('\\') {
        return Err(StatusCode::BAD_REQUEST);
    }

    let mut path = specs_dir.to_path_buf();
    for segment in id.split('/') {
        if segment.is_empty() || segment == "." || segment.contains("..") {
            return Err(StatusCode::BAD_REQUEST);
        }
        path.push(segment);
    }

    Ok(path)
}

fn compile_regex(pattern: &str) -> Result<regex::Regex, regex::Error> {
    regex::Regex::new(pattern)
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
            PathBuf::from(&first_file[..idx])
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

    // 지원하는 언어별 파일 패턴
    let patterns = if lang_filter == "all" || lang_filter.is_empty() {
        vec![
            ("**/*.java", "java"),
            ("**/*.ts", "typescript"),
            ("**/*.tsx", "typescript"),
            ("**/*.js", "javascript"),
            ("**/*.jsx", "javascript"),
            ("**/*.py", "python"),
            ("**/*.go", "go"),
        ]
    } else {
        match lang_filter {
            "java" => vec![("**/*.java", "java")],
            "typescript" | "ts" => vec![("**/*.ts", "typescript"), ("**/*.tsx", "typescript")],
            "javascript" | "js" => vec![("**/*.js", "javascript"), ("**/*.jsx", "javascript")],
            "python" | "py" => vec![("**/*.py", "python")],
            "go" => vec![("**/*.go", "go")],
            _ => return Ok(dependencies),
        }
    };

    for (pattern, language) in patterns {
        let glob_match = glob::glob(&format!("{}/**", project_path.display()))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        for entry in glob_match.filter_map(|e| e.ok()) {
            if entry.extension().and_then(|e| e.to_str())
                != Some(pattern.split('*').next_back().unwrap_or(""))
            {
                continue;
            }

            let file_deps = extract_file_imports(&entry, language);
            dependencies.extend(file_deps);
        }
    }

    Ok(dependencies)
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
    fn spec_dir_path_rejects_path_traversal_segments() {
        let base = StdPath::new("/tmp/specs");

        assert!(spec_dir_path(base, "../outside").is_err());
        assert!(spec_dir_path(base, "spec/../../outside").is_err());
        assert!(spec_dir_path(base, "/absolute").is_err());
        assert!(spec_dir_path(base, r"spec\phase").is_err());
        assert!(spec_dir_path(base, "spec//phase").is_err());
    }

    #[test]
    fn spec_dir_path_accepts_plain_ids() {
        let base = StdPath::new("/tmp/specs");

        assert_eq!(
            spec_dir_path(base, "spec-a").expect("id should be accepted"),
            base.join("spec-a")
        );
    }

    #[test]
    fn compile_regex_reports_invalid_patterns() {
        assert!(compile_regex("(").is_err());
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
