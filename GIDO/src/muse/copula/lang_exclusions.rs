use std::path::Path;

/// Manages file exclusion patterns for indexing.
pub struct ExclusionRules {
    patterns: Vec<String>,
}

impl Default for ExclusionRules {
    fn default() -> Self {
        let mut patterns = Self::default_exclusions()
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();

        // Add common language patterns
        for lang in &["rust", "typescript", "python", "go", "java", "cpp"] {
            patterns.extend(
                Self::language_exclusions(lang)
                    .into_iter()
                    .map(String::from),
            );
        }

        Self { patterns }
    }
}

impl ExclusionRules {
    /// Default exclusion patterns applicable to all projects.
    pub fn default_exclusions() -> Vec<&'static str> {
        vec![
            ".git",
            ".svn",
            ".hg",
            "node_modules",
            "vendor",
            "__pycache__",
            "target",
            "build",
            "dist",
            "out",
            ".next",
            ".nuxt",
            ".cache",
            ".env",
            "package-lock.json",
            "yarn.lock",
            "pnpm-lock.yaml",
            "coverage",
            ".coverage",
            "htmlcov",
            ".idea",
            ".vscode",
            ".DS_Store",
            ".gido",
        ]
    }

    /// Language-specific exclusion patterns.
    pub fn language_exclusions(lang: &str) -> Vec<&'static str> {
        match lang {
            "rust" => vec!["target/", "Cargo.lock", "*.rs.bk"],
            "javascript" | "typescript" => vec![
                "node_modules/",
                "dist/",
                "build/",
                ".next/",
                ".nuxt/",
                "coverage/",
                "*.min.js",
                "*.min.ts",
                "*.bundle.*",
            ],
            "python" => vec![
                "__pycache__/",
                ".venv/",
                "venv/",
                "*.egg-info/",
                ".tox/",
                ".mypy_cache/",
                "*.pyc",
            ],
            "go" => vec!["vendor/", "bin/"],
            "java" | "kotlin" => vec!["build/", ".gradle/", "*.class"],
            "c" | "cpp" => vec!["build/", "cmake-build-*/", "*.o", "*.a"],
            _ => vec![],
        }
    }

    /// Load custom exclusion rules from a TOML file.
    pub fn load_custom(exclusions_path: &Path) -> Result<Self, String> {
        let mut rules = Self::default();

        if !path_exists_no_follow(exclusions_path) {
            return Ok(rules);
        }
        if !is_real_file(exclusions_path) {
            return Err(format!(
                "Exclusions path is not a real file: {}",
                exclusions_path.display()
            ));
        }

        let content = std::fs::read_to_string(exclusions_path)
            .map_err(|e| format!("Read exclusions: {}", e))?;
        let value: toml::Value =
            toml::from_str(&content).map_err(|e| format!("Parse exclusions: {}", e))?;

        if let Some(custom) = value.get("custom").and_then(|v| v.as_array()) {
            for item in custom {
                if let Some(pattern) = item.as_str() {
                    rules.patterns.push(pattern.to_string());
                }
            }
        }

        Ok(rules)
    }

    /// Check if a file path should be excluded.
    pub fn is_excluded(&self, path: &Path) -> bool {
        let path_str = path.to_string_lossy();

        for pattern in &self.patterns {
            // Directory name match
            if path_str.contains(pattern) {
                return true;
            }
            // Check path components
            for component in path.components() {
                if component.as_os_str() == std::ffi::OsStr::new(pattern.as_str()) {
                    return true;
                }
            }
        }

        false
    }

    /// Check if a file extension should be excluded.
    pub fn is_excluded_extension(path: &Path) -> bool {
        let excluded_exts = [
            "pyc",
            "so",
            "dll",
            "dylib",
            "exe",
            "o",
            "a",
            "class",
            "lock",
            "min.js",
            "min.css",
            "bundle.js",
        ];

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        excluded_exts.iter().any(|e| ext.ends_with(e))
    }

    /// Check if a file is too large for indexing.
    pub fn is_too_large(path: &Path, max_kb: u64) -> bool {
        if !is_real_file(path) {
            return true;
        }

        match std::fs::metadata(path) {
            Ok(meta) => meta.len() > max_kb * 1024,
            Err(_) => true,
        }
    }
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_default_exclusions() {
        let rules = ExclusionRules::default();
        assert!(!rules.patterns.is_empty());
        assert!(rules.patterns.contains(&".git".to_string()));
        assert!(rules.patterns.contains(&"node_modules".to_string()));
    }

    #[test]
    fn test_is_excluded_git() {
        let rules = ExclusionRules::default();
        assert!(rules.is_excluded(&PathBuf::from("src/.git/config")));
        assert!(rules.is_excluded(&PathBuf::from("project/node_modules/react/index.js")));
    }

    #[test]
    fn test_is_not_excluded_source() {
        let rules = ExclusionRules::default();
        assert!(!rules.is_excluded(&PathBuf::from("src/main.rs")));
        assert!(!rules.is_excluded(&PathBuf::from("lib/auth.py")));
    }

    #[test]
    fn test_language_exclusions_rust() {
        let exc = ExclusionRules::language_exclusions("rust");
        assert!(exc.contains(&"target/"));
        assert!(exc.contains(&"Cargo.lock"));
    }

    #[test]
    fn test_language_exclusions_python() {
        let exc = ExclusionRules::language_exclusions("python");
        assert!(exc.contains(&"__pycache__/"));
        assert!(exc.contains(&".venv/"));
    }

    #[test]
    fn test_language_exclusions_unknown() {
        let exc = ExclusionRules::language_exclusions("brainfuck");
        assert!(exc.is_empty());
    }

    #[test]
    fn test_is_excluded_extension() {
        assert!(ExclusionRules::is_excluded_extension(&PathBuf::from(
            "file.pyc"
        )));
        assert!(ExclusionRules::is_excluded_extension(&PathBuf::from(
            "lib.so"
        )));
        assert!(!ExclusionRules::is_excluded_extension(&PathBuf::from(
            "main.rs"
        )));
        assert!(!ExclusionRules::is_excluded_extension(&PathBuf::from(
            "app.py"
        )));
    }

    #[test]
    fn test_load_custom_nonexistent() {
        let rules = ExclusionRules::load_custom(Path::new("/nonexistent/exclusions.toml")).unwrap();
        assert!(!rules.patterns.is_empty());
    }

    #[test]
    fn test_load_custom_with_patterns() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("exclusions.toml");
        std::fs::write(
            &path,
            r#"
custom = ["*.generated.*", "migrations/"]
"#,
        )
        .unwrap();

        let rules = ExclusionRules::load_custom(&path).unwrap();
        assert!(rules.patterns.contains(&"*.generated.*".to_string()));
        assert!(rules.patterns.contains(&"migrations/".to_string()));
        // Also contains defaults
        assert!(rules.patterns.contains(&".git".to_string()));
    }

    #[cfg(unix)]
    #[test]
    fn load_custom_rejects_symlinked_exclusions_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(outside.path(), r#"custom = ["outside/"]"#).unwrap();
        let path = dir.path().join("exclusions.toml");
        std::os::unix::fs::symlink(outside.path(), &path).unwrap();

        assert!(ExclusionRules::load_custom(&path).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn is_too_large_treats_symlinked_files_as_too_large() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(outside.path(), "small").unwrap();
        let path = dir.path().join("linked.txt");
        std::os::unix::fs::symlink(outside.path(), &path).unwrap();

        assert!(ExclusionRules::is_too_large(&path, 1024));
    }
}
