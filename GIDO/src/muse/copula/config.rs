//! Copula configuration — manages `.gido/config/copula.toml`
//!
//! Defines which source directories to index and indexing behavior.

use crate::gido_paths;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Supported languages for source indexing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceLanguage {
    Rust,
    Typescript,
    Javascript,
    Markdown,
    Python,
    Generic,
}

impl std::fmt::Display for SourceLanguage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rust => write!(f, "rust"),
            Self::Typescript => write!(f, "typescript"),
            Self::Javascript => write!(f, "javascript"),
            Self::Markdown => write!(f, "markdown"),
            Self::Python => write!(f, "python"),
            Self::Generic => write!(f, "generic"),
        }
    }
}

/// A single source directory entry in copula.toml.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceEntry {
    /// Unique name for this source (used as ID for add/remove).
    pub name: String,
    /// Path relative to project root (e.g., "GIDO/src", "web/src", "docs").
    pub path: String,
    /// Language hint for parsing strategy.
    pub language: SourceLanguage,
    /// Whether this source is active.
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

/// Copula configuration file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopulaConfig {
    /// Whether to auto-index on web server start.
    #[serde(default = "default_true")]
    pub auto_index_on_start: bool,

    /// Source directories to index.
    #[serde(default)]
    pub sources: Vec<SourceEntry>,
}

impl Default for CopulaConfig {
    fn default() -> Self {
        Self {
            auto_index_on_start: true,
            sources: Vec::new(),
        }
    }
}

impl CopulaConfig {
    /// Load from `.gido/config/copula.toml`, or return defaults if not found.
    pub fn load_or_create() -> Self {
        let path = gido_paths::copula_toml();
        Self::load_or_default_from_path(&path)
    }

    fn load_or_default_from_path(path: &Path) -> Self {
        if !is_real_file(path) {
            return Self::default();
        }
        let content = std::fs::read_to_string(path).unwrap_or_default();
        toml::from_str(&content).unwrap_or_else(|e| {
            eprintln!("[copula] config parse error: {}, using defaults", e);
            Self::default()
        })
    }

    /// Save to `.gido/config/copula.toml`.
    pub fn save(&self) -> Result<(), String> {
        let path = gido_paths::copula_toml();
        self.save_to_path(&path)
    }

    fn save_to_path(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            ensure_config_dir(parent)?;
        }
        if path_exists_no_follow(path) && !is_real_file(path) {
            return Err(format!(
                "Copula config path is not a real file: {}",
                path.display()
            ));
        }
        let toml =
            toml::to_string_pretty(self).map_err(|e| format!("Serialize copula config: {}", e))?;
        std::fs::write(path, toml).map_err(|e| format!("Write copula config: {}", e))
    }

    /// Get all enabled sources with resolved absolute paths.
    pub fn enabled_sources(&self) -> Vec<ResolvedSource> {
        let project_root = gido_paths::project_root();
        self.sources
            .iter()
            .filter(|s| s.enabled)
            .map(|s| ResolvedSource {
                name: s.name.clone(),
                absolute_path: project_root.join(&s.path),
                relative_path: s.path.clone(),
                language: s.language,
            })
            .collect()
    }

    /// Add a new source. Returns error if name already exists.
    pub fn add_source(&mut self, entry: SourceEntry) -> Result<(), String> {
        if self.sources.iter().any(|s| s.name == entry.name) {
            return Err(format!("Source '{}' already exists", entry.name));
        }
        self.sources.push(entry);
        Ok(())
    }

    /// Remove a source by name.
    pub fn remove_source(&mut self, name: &str) -> bool {
        let before = self.sources.len();
        self.sources.retain(|s| s.name != name);
        self.sources.len() < before
    }
}

/// A source with resolved absolute path.
#[derive(Debug, Clone)]
pub struct ResolvedSource {
    pub name: String,
    pub absolute_path: PathBuf,
    pub relative_path: String,
    pub language: SourceLanguage,
}

impl ResolvedSource {
    /// Collect all scannable files in this source directory.
    pub fn collect_files(&self) -> Vec<PathBuf> {
        let dir = &self.absolute_path;
        if !is_real_dir(dir) {
            return Vec::new();
        }
        let extensions = match self.language {
            SourceLanguage::Rust => &["rs"][..],
            SourceLanguage::Typescript => &["ts", "tsx"][..],
            SourceLanguage::Javascript => &["js", "jsx"][..],
            SourceLanguage::Markdown => &["md"][..],
            SourceLanguage::Python => &["py"][..],
            SourceLanguage::Generic => &["rs", "ts", "tsx", "js", "jsx", "md", "py"][..],
        };
        Self::scan_dir(dir, extensions)
    }

    fn scan_dir(dir: &Path, extensions: &[&str]) -> Vec<PathBuf> {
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
                    // Skip common non-source directories
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    if matches!(
                        name.as_str(),
                        "node_modules"
                            | ".git"
                            | "target"
                            | "dist"
                            | "__pycache__"
                            | ".next"
                            | "build"
                    ) {
                        continue;
                    }
                    files.extend(Self::scan_dir(&path, extensions));
                } else if file_type.is_file() {
                    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                        if extensions.contains(&ext) {
                            files.push(path);
                        }
                    }
                }
            }
        }
        files.sort();
        files
    }
}

/// Browse a directory tree (for web UI folder picker).
/// Returns directories and files at the given level.
pub fn browse_dir(base_path: &Path, depth: usize) -> Vec<DirEntry> {
    let mut entries = Vec::new();
    if !is_real_dir(base_path) || depth == 0 {
        return entries;
    }

    let skip_dirs = &[
        "node_modules",
        ".git",
        "target",
        "dist",
        "__pycache__",
        ".next",
        "build",
        ".claude",
    ];

    if let Ok(dir_entries) = std::fs::read_dir(base_path) {
        for entry in dir_entries.flatten() {
            let path = entry.path();
            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(_) => continue,
            };
            if !file_type.is_dir() && !file_type.is_file() {
                continue;
            }
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();

            // Skip hidden files (except .gido) and skip dirs
            if name.starts_with('.') && name != ".gido" {
                continue;
            }
            if file_type.is_dir() && skip_dirs.contains(&name.as_str()) {
                continue;
            }

            let is_dir = file_type.is_dir();
            entries.push(DirEntry {
                name,
                path: path.to_string_lossy().to_string(),
                is_dir,
                children: if is_dir && depth > 1 {
                    Some(browse_dir(&path, depth - 1))
                } else {
                    None
                },
            });
        }
    }

    entries.sort_by(|a, b| {
        // Directories first, then alphabetical
        match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.cmp(&b.name),
        }
    });

    entries
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn ensure_config_dir(path: &Path) -> Result<(), String> {
    if path_exists_no_follow(path) {
        if is_real_dir(path) {
            return Ok(());
        }
        return Err(format!(
            "Copula config dir is not a real directory: {}",
            path.display()
        ));
    }
    std::fs::create_dir_all(path).map_err(|e| format!("Create config dir: {}", e))?;
    if is_real_dir(path) {
        Ok(())
    } else {
        Err(format!(
            "Copula config dir is not a real directory: {}",
            path.display()
        ))
    }
}

/// A directory entry for the browse API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub children: Option<Vec<DirEntry>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = CopulaConfig::default();
        assert!(config.auto_index_on_start);
        assert!(config.sources.is_empty());
    }

    #[test]
    fn test_add_remove_source() {
        let mut config = CopulaConfig::default();
        config
            .add_source(SourceEntry {
                name: "test".into(),
                path: "src".into(),
                language: SourceLanguage::Rust,
                enabled: true,
            })
            .unwrap();
        assert_eq!(config.sources.len(), 1);

        // Duplicate name
        assert!(config
            .add_source(SourceEntry {
                name: "test".into(),
                path: "other".into(),
                language: SourceLanguage::Rust,
                enabled: true,
            })
            .is_err());

        // Remove
        assert!(config.remove_source("test"));
        assert!(!config.remove_source("test")); // already removed
        assert!(config.sources.is_empty());
    }

    #[test]
    fn test_source_language_display() {
        assert_eq!(SourceLanguage::Rust.to_string(), "rust");
        assert_eq!(SourceLanguage::Typescript.to_string(), "typescript");
    }

    #[test]
    fn test_collect_files() {
        let dir = tempfile::TempDir::new().unwrap();
        let src = dir.path().join("src");
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::write(src.join("lib.rs"), "").unwrap();
        std::fs::write(src.join("mod.rs"), "").unwrap();
        std::fs::write(src.join("sub").join("helper.rs"), "").unwrap();
        // Non-source file
        std::fs::write(src.join("data.txt"), "").unwrap();
        // Skipped directory
        std::fs::create_dir_all(src.join("target")).unwrap();

        let source = ResolvedSource {
            name: "test".into(),
            absolute_path: src.clone(),
            relative_path: "src".into(),
            language: SourceLanguage::Rust,
        };

        let files = source.collect_files();
        assert_eq!(files.len(), 3); // lib.rs, mod.rs, sub/helper.rs
    }

    #[cfg(unix)]
    #[test]
    fn collect_files_rejects_symlinked_source_dir() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::TempDir::new().unwrap();
        std::fs::write(outside.path().join("lib.rs"), "").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("src")).unwrap();

        let source = ResolvedSource {
            name: "test".into(),
            absolute_path: dir.path().join("src"),
            relative_path: "src".into(),
            language: SourceLanguage::Rust,
        };

        assert!(source.collect_files().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn collect_files_skips_symlinked_entries() {
        let dir = tempfile::TempDir::new().unwrap();
        let src = dir.path().join("src");
        let outside_dir = tempfile::TempDir::new().unwrap();
        let outside_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("lib.rs"), "").unwrap();
        std::fs::write(outside_dir.path().join("hidden.rs"), "").unwrap();
        std::fs::write(outside_file.path(), "").unwrap();
        std::os::unix::fs::symlink(outside_dir.path(), src.join("linked_dir")).unwrap();
        std::os::unix::fs::symlink(outside_file.path(), src.join("linked.rs")).unwrap();

        let source = ResolvedSource {
            name: "test".into(),
            absolute_path: src,
            relative_path: "src".into(),
            language: SourceLanguage::Rust,
        };

        let files = source.collect_files();

        assert_eq!(files.len(), 1);
        assert!(files[0].ends_with("lib.rs"));
    }

    #[cfg(unix)]
    #[test]
    fn browse_dir_skips_symlinked_entries() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside_dir = tempfile::TempDir::new().unwrap();
        let outside_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::create_dir_all(dir.path().join("real")).unwrap();
        std::fs::write(dir.path().join("local.md"), "").unwrap();
        std::os::unix::fs::symlink(outside_dir.path(), dir.path().join("linked_dir")).unwrap();
        std::os::unix::fs::symlink(outside_file.path(), dir.path().join("linked.md")).unwrap();

        let entries = browse_dir(dir.path(), 2);
        let names: Vec<_> = entries.iter().map(|entry| entry.name.as_str()).collect();

        assert!(names.contains(&"real"));
        assert!(names.contains(&"local.md"));
        assert!(!names.contains(&"linked_dir"));
        assert!(!names.contains(&"linked.md"));
    }

    #[cfg(unix)]
    #[test]
    fn browse_dir_rejects_symlinked_root() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::TempDir::new().unwrap();
        std::fs::write(outside.path().join("local.md"), "").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("linked_root")).unwrap();

        assert!(browse_dir(&dir.path().join("linked_root"), 2).is_empty());
    }

    #[test]
    fn test_serialize_deserialize() {
        let config = CopulaConfig {
            auto_index_on_start: false,
            sources: vec![SourceEntry {
                name: "gido-rust".into(),
                path: "GIDO/src".into(),
                language: SourceLanguage::Rust,
                enabled: true,
            }],
        };
        let toml = toml::to_string(&config).unwrap();
        let loaded: CopulaConfig = toml::from_str(&toml).unwrap();
        assert!(!loaded.auto_index_on_start);
        assert_eq!(loaded.sources.len(), 1);
        assert_eq!(loaded.sources[0].name, "gido-rust");
        assert_eq!(loaded.sources[0].language, SourceLanguage::Rust);
    }

    #[cfg(unix)]
    #[test]
    fn load_or_default_from_path_ignores_symlinked_config_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(
            outside.path(),
            "auto_index_on_start = false\n[[sources]]\nname = \"outside\"\npath = \"outside\"\nlanguage = \"rust\"\n",
        )
        .unwrap();
        let path = dir.path().join("copula.toml");
        std::os::unix::fs::symlink(outside.path(), &path).unwrap();

        let loaded = CopulaConfig::load_or_default_from_path(&path);

        assert!(loaded.auto_index_on_start);
        assert!(loaded.sources.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn save_to_path_rejects_symlinked_config_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(outside.path(), "outside").unwrap();
        let path = dir.path().join("copula.toml");
        std::os::unix::fs::symlink(outside.path(), &path).unwrap();

        assert!(CopulaConfig::default().save_to_path(&path).is_err());
        assert_eq!(std::fs::read_to_string(outside.path()).unwrap(), "outside");
    }
}
