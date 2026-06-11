// src/mapping/scanner.rs
use std::path::Path;
use tree_sitter::{Language, Node, Parser};

pub struct FunctionScanner;

impl Default for FunctionScanner {
    fn default() -> Self {
        Self
    }
}

impl FunctionScanner {
    pub fn new() -> Self {
        Self
    }

    pub fn scan_file(&self, file_path: &Path) -> std::result::Result<Vec<String>, String> {
        if !is_real_file(file_path) {
            return Err(format!("Not a real file: {}", file_path.display()));
        }

        let extension = file_path
            .extension()
            .and_then(|e| e.to_str())
            .ok_or("Invalid file extension")?;

        let language = self.get_language(extension)?;

        let mut parser = Parser::new();
        parser
            .set_language(&language)
            .map_err(|_| "Failed to set language".to_string())?;

        let source_code = std::fs::read_to_string(file_path)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        let tree = parser
            .parse(&source_code, None)
            .ok_or("Failed to parse file")?;

        let mut functions = Vec::new();
        let root_node = tree.root_node();

        self.extract_functions(&root_node, &source_code, &mut functions, extension);

        Ok(functions)
    }

    fn get_language(&self, ext: &str) -> std::result::Result<Language, String> {
        match ext {
            "rs" => Ok(tree_sitter_rust::LANGUAGE.into()),
            "ts" | "tsx" => Ok(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()),
            "js" | "jsx" => Ok(tree_sitter_javascript::LANGUAGE.into()),
            "py" => Ok(tree_sitter_python::LANGUAGE.into()),
            "go" => Ok(tree_sitter_go::LANGUAGE.into()),
            _ => Err(format!("Unsupported language: {}", ext)),
        }
    }

    fn extract_functions(&self, node: &Node, source: &str, functions: &mut Vec<String>, ext: &str) {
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
        if matches!(ext, "ts" | "tsx" | "js" | "jsx") && node.kind() == "lexical_declaration" {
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

        // Recursively check child nodes
        for i in 0..node.child_count() {
            if let Some(child) = node.child(i) {
                self.extract_functions(&child, source, functions, ext);
            }
        }
    }

    pub fn scan_directory(
        &self,
        dir: &Path,
    ) -> std::result::Result<std::collections::HashMap<String, Vec<String>>, String> {
        let mut results = std::collections::HashMap::new();

        for entry in walkdir::WalkDir::new(dir)
            .follow_links(false)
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
                                let relative_path = path
                                    .strip_prefix(dir)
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

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn scan_directory_does_not_follow_symlinked_directories() {
        let dir = tempfile::tempdir().expect("temp dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::fs::write(dir.path().join("local.rs"), "pub fn local_function() {}\n")
            .expect("local file");
        std::fs::write(
            outside.path().join("outside.rs"),
            "pub fn outside_function() {}\n",
        )
        .expect("outside file");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("linked")).expect("symlink dir");

        let scanner = FunctionScanner::new();
        let results = scanner.scan_directory(dir.path()).expect("scan directory");

        assert!(results.contains_key("local.rs"));
        assert!(!results.contains_key("linked/outside.rs"));
    }

    #[cfg(unix)]
    #[test]
    fn scan_file_rejects_symlinked_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::fs::write(outside.path(), "pub fn outside_function() {}\n").expect("outside content");
        let link = dir.path().join("linked.rs");
        std::os::unix::fs::symlink(outside.path(), &link).expect("symlink file");

        let scanner = FunctionScanner::new();

        assert!(scanner.scan_file(&link).is_err());
    }
}
