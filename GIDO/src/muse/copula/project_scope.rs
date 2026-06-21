use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Type of project being indexed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProjectType {
    /// GIDO-managed project with .gido/ directory.
    Gido,
    /// Generic software project.
    Generic,
    /// User-specified knowledge repository.
    KnowledgeRepo,
}

/// A project scope within the global knowledge graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectScope {
    pub id: String,
    pub name: String,
    pub root_path: PathBuf,
    pub project_type: ProjectType,
    pub languages: Vec<String>,
    pub last_indexed: Option<String>,
}

/// Global configuration for Copula indexing.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GlobalConfig {
    pub projects: Vec<ProjectEntry>,
    pub sources: Vec<KnowledgeSource>,
    pub indexing: IndexingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectEntry {
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeSource {
    pub path: String,
    pub format: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexingConfig {
    #[serde(default = "default_max_file_size")]
    pub max_file_size_kb: u64,
    #[serde(default = "default_max_depth")]
    pub max_depth: usize,
}

fn default_max_file_size() -> u64 {
    500
}
fn default_max_depth() -> usize {
    10
}

impl Default for IndexingConfig {
    fn default() -> Self {
        Self {
            max_file_size_kb: default_max_file_size(),
            max_depth: default_max_depth(),
        }
    }
}

/// Discovers and classifies projects.
pub struct ProjectDiscovery;

impl ProjectDiscovery {
    /// Load global config from a TOML file.
    pub fn load_config(config_path: &Path) -> Result<GlobalConfig, String> {
        if !path_exists_no_follow(config_path) {
            return Ok(GlobalConfig::default());
        }
        if !is_real_file(config_path) {
            return Err(format!(
                "Config path is not a real file: {}",
                config_path.display()
            ));
        }

        let content =
            std::fs::read_to_string(config_path).map_err(|e| format!("Read config: {}", e))?;
        toml::from_str(&content).map_err(|e| format!("Parse config: {}", e))
    }

    /// Detect if a path is a project and classify it.
    pub fn detect_project(path: &Path) -> Option<ProjectScope> {
        if !is_real_dir(path) {
            return None;
        }

        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown".to_string());

        let project_type = if is_real_dir(&path.join(".gido")) {
            ProjectType::Gido
        } else {
            ProjectType::Generic
        };

        let languages = Self::detect_languages(path);
        let id = Self::compute_id(path);

        Some(ProjectScope {
            id,
            name,
            root_path: path.to_path_buf(),
            project_type,
            languages,
            last_indexed: None,
        })
    }

    /// Detect programming languages present in a project.
    pub fn detect_languages(path: &Path) -> Vec<String> {
        let mut languages = Vec::new();
        let mut lang_set: std::collections::HashSet<String> = std::collections::HashSet::new();
        if !is_real_dir(path) {
            return languages;
        }

        // Heuristic: check for language-specific files/indicators
        let indicators: &[(&str, &str)] = &[
            ("Cargo.toml", "rust"),
            ("package.json", "typescript"),
            ("tsconfig.json", "typescript"),
            ("go.mod", "go"),
            ("pom.xml", "java"),
            ("build.gradle", "java"),
            ("build.gradle.kts", "kotlin"),
            ("setup.py", "python"),
            ("pyproject.toml", "python"),
            ("requirements.txt", "python"),
            ("CMakeLists.txt", "cpp"),
            ("Makefile", "c"),
            ("Gemfile", "ruby"),
            ("composer.json", "php"),
        ];

        for (indicator, lang) in indicators {
            if is_real_file(&path.join(indicator)) && !lang_set.contains(*lang) {
                lang_set.insert(lang.to_string());
                languages.push(lang.to_string());
            }
        }

        // Fallback: scan for file extensions
        if languages.is_empty() {
            if let Ok(entries) = std::fs::read_dir(path) {
                let mut ext_counts: std::collections::HashMap<String, usize> =
                    std::collections::HashMap::new();
                for entry in entries.flatten() {
                    if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                        continue;
                    }
                    let path = entry.path();
                    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                        let lang = match ext {
                            "rs" => "rust",
                            "py" => "python",
                            "ts" | "tsx" => "typescript",
                            "js" | "jsx" => "javascript",
                            "go" => "go",
                            "java" => "java",
                            "kt" => "kotlin",
                            "cpp" | "cc" | "cxx" => "cpp",
                            "c" | "h" => "c",
                            _ => continue,
                        };
                        *ext_counts.entry(lang.to_string()).or_insert(0) += 1;
                    }
                }
                let mut sorted: Vec<_> = ext_counts.into_iter().collect();
                sorted.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
                for (lang, _) in sorted {
                    if !lang_set.contains(&lang) {
                        languages.push(lang);
                    }
                }
            }
        }

        languages
    }

    /// Compute a stable project ID from the path.
    fn compute_id(path: &Path) -> String {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        path.hash(&mut hasher);
        format!("{:x}", hasher.finish())
    }

    /// Create a ProjectScope for a knowledge source.
    pub fn knowledge_source_scope(path: &Path, label: &str) -> ProjectScope {
        let id = Self::compute_id(path);
        ProjectScope {
            id,
            name: label.to_string(),
            root_path: path.to_path_buf(),
            project_type: ProjectType::KnowledgeRepo,
            languages: vec!["markdown".to_string()],
            last_indexed: None,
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

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_project_nonexistent() {
        assert!(ProjectDiscovery::detect_project(Path::new("/nonexistent")).is_none());
    }

    #[test]
    fn test_detect_project_generic() {
        let dir = tempfile::TempDir::new().unwrap();
        let scope = ProjectDiscovery::detect_project(dir.path()).unwrap();
        assert_eq!(scope.project_type, ProjectType::Generic);
        assert!(!scope.id.is_empty());
    }

    #[test]
    fn test_detect_project_gido() {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::create_dir(dir.path().join(".gido")).unwrap();
        let scope = ProjectDiscovery::detect_project(dir.path()).unwrap();
        assert_eq!(scope.project_type, ProjectType::Gido);
    }

    #[test]
    fn test_detect_languages_rust() {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(dir.path().join("Cargo.toml"), "").unwrap();
        let langs = ProjectDiscovery::detect_languages(dir.path());
        assert!(langs.contains(&"rust".to_string()));
    }

    #[test]
    fn test_detect_languages_python() {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(dir.path().join("pyproject.toml"), "").unwrap();
        let langs = ProjectDiscovery::detect_languages(dir.path());
        assert!(langs.contains(&"python".to_string()));
    }

    #[test]
    fn test_detect_languages_multiple() {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(dir.path().join("Cargo.toml"), "").unwrap();
        std::fs::write(dir.path().join("package.json"), "{}").unwrap();
        let langs = ProjectDiscovery::detect_languages(dir.path());
        assert!(langs.contains(&"rust".to_string()));
        assert!(langs.contains(&"typescript".to_string()));
    }

    #[test]
    fn test_detect_languages_empty() {
        let dir = tempfile::TempDir::new().unwrap();
        let langs = ProjectDiscovery::detect_languages(dir.path());
        assert!(langs.is_empty());
    }

    #[test]
    fn test_load_config_nonexistent() {
        let config = ProjectDiscovery::load_config(Path::new("/nonexistent")).unwrap();
        assert!(config.projects.is_empty());
    }

    #[test]
    fn test_load_config_with_projects() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
[[projects]]
path = "~/projects/my-app"

[[sources]]
path = "~/notes"
format = "markdown"
label = "My Notes"

[indexing]
max_file_size_kb = 1000
max_depth = 15
"#,
        )
        .unwrap();

        let config = ProjectDiscovery::load_config(&path).unwrap();
        assert_eq!(config.projects.len(), 1);
        assert_eq!(config.sources.len(), 1);
        assert_eq!(config.indexing.max_file_size_kb, 1000);
        assert_eq!(config.indexing.max_depth, 15);
    }

    #[test]
    fn test_knowledge_source_scope() {
        let dir = tempfile::TempDir::new().unwrap();
        let scope = ProjectDiscovery::knowledge_source_scope(dir.path(), "My Notes");
        assert_eq!(scope.project_type, ProjectType::KnowledgeRepo);
        assert_eq!(scope.name, "My Notes");
    }

    #[test]
    fn test_project_id_stable() {
        let dir = tempfile::TempDir::new().unwrap();
        let id1 = ProjectDiscovery::detect_project(dir.path()).unwrap().id;
        let id2 = ProjectDiscovery::detect_project(dir.path()).unwrap().id;
        assert_eq!(id1, id2);
    }

    #[cfg(unix)]
    #[test]
    fn load_config_rejects_symlinked_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let target = tempfile::NamedTempFile::new().unwrap();
        let link = dir.path().join("config.toml");
        std::os::unix::fs::symlink(target.path(), &link).unwrap();

        assert!(ProjectDiscovery::load_config(&link).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn detect_project_rejects_symlinked_root() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::TempDir::new().unwrap();
        let link = dir.path().join("linked-project");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();

        assert!(ProjectDiscovery::detect_project(&link).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn detect_project_ignores_symlinked_gido_dir() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::TempDir::new().unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join(".gido")).unwrap();

        let scope = ProjectDiscovery::detect_project(dir.path()).unwrap();

        assert_eq!(scope.project_type, ProjectType::Generic);
    }

    #[cfg(unix)]
    #[test]
    fn detect_languages_ignores_symlinked_indicators_and_files() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside_indicator = tempfile::NamedTempFile::new().unwrap();
        let outside_source = tempfile::NamedTempFile::new().unwrap();
        std::os::unix::fs::symlink(outside_indicator.path(), dir.path().join("Cargo.toml"))
            .unwrap();
        std::os::unix::fs::symlink(outside_source.path(), dir.path().join("linked.py")).unwrap();

        let langs = ProjectDiscovery::detect_languages(dir.path());

        assert!(langs.is_empty());
    }
}
