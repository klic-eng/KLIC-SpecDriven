use std::path::Path;

use super::lang_exclusions::ExclusionRules;
use super::project_scope::{GlobalConfig, ProjectDiscovery, ProjectScope, ProjectType};
use super::store::CopulaStore;
use super::types::{Confidence, CopulaNode, NodeType};

/// Result of a global indexing run.
#[derive(Debug)]
pub struct GlobalIndexResult {
    pub projects_indexed: usize,
    pub nodes_added: usize,
    pub files_skipped: usize,
    pub duration_ms: u64,
}

/// Global indexer that indexes all registered projects.
pub struct GlobalIndexer {
    store: CopulaStore,
    config: GlobalConfig,
    exclusions: ExclusionRules,
}

impl GlobalIndexer {
    /// Create a new global indexer.
    pub fn new(store: CopulaStore, config: GlobalConfig) -> Self {
        let exclusions = ExclusionRules::default();
        Self {
            store,
            config,
            exclusions,
        }
    }

    /// Index all registered projects.
    pub async fn index_all(&mut self) -> Result<GlobalIndexResult, String> {
        let start = std::time::Instant::now();
        let mut projects_indexed = 0;
        let mut nodes_added = 0;
        let mut files_skipped = 0;

        // Clone paths to avoid borrow conflict
        let project_paths: Vec<String> = self
            .config
            .projects
            .iter()
            .map(|p| p.path.clone())
            .collect();
        let source_entries: Vec<(String, String)> = self
            .config
            .sources
            .iter()
            .map(|s| (s.path.clone(), s.label.clone()))
            .collect();

        for path_str in &project_paths {
            let path = expand_path(path_str);
            let project_path = Path::new(&path);

            if let Some(scope) = ProjectDiscovery::detect_project(project_path) {
                let (added, skipped) = self.index_project(&scope).await?;
                nodes_added += added;
                files_skipped += skipped;
                projects_indexed += 1;
            }
        }

        for (path_str, label) in &source_entries {
            let path = expand_path(path_str);
            let source_path = Path::new(&path);

            if is_real_dir(source_path) {
                let scope = ProjectDiscovery::knowledge_source_scope(source_path, label);
                let (added, skipped) = self.index_knowledge_source(&scope, source_path).await?;
                nodes_added += added;
                files_skipped += skipped;
                projects_indexed += 1;
            }
        }

        Ok(GlobalIndexResult {
            projects_indexed,
            nodes_added,
            files_skipped,
            duration_ms: start.elapsed().as_millis() as u64,
        })
    }

    /// Index a single project.
    pub async fn index_project(&mut self, scope: &ProjectScope) -> Result<(usize, usize), String> {
        match scope.project_type {
            ProjectType::Gido => {
                // GIDO projects use the existing CopulaIndexer
                // Here we just add a project-level marker node
                self.add_project_node(scope).await
            }
            ProjectType::Generic => self.index_source_code(scope).await,
            ProjectType::KnowledgeRepo => {
                self.index_knowledge_source(scope, &scope.root_path).await
            }
        }
    }

    async fn add_project_node(&mut self, scope: &ProjectScope) -> Result<(usize, usize), String> {
        let now = chrono::Utc::now().to_rfc3339();
        let node = CopulaNode {
            id: format!("gido://copula/project/{}/marker", scope.id),
            label: format!("Project: {}", scope.name),
            node_type: NodeType::Concept,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: scope.root_path.to_string_lossy().to_string(),
            domain: "core".to_string(),
            community: None,
            tier: None,
            summary: format!(
                "GIDO project '{}' ({})",
                scope.name,
                scope.languages.join(", ")
            ),
            fingerprint: None,
            created_at: now.clone(),
            updated_at: now,
        };
        self.store.add_node(&node).await?;
        Ok((1, 0))
    }

    async fn index_source_code(&mut self, scope: &ProjectScope) -> Result<(usize, usize), String> {
        let mut files_to_index: Vec<std::path::PathBuf> = Vec::new();
        let mut files_skipped = 0;

        Self::collect_source_files(
            &scope.root_path,
            scope,
            0,
            &self.config.indexing,
            &self.exclusions,
            &mut files_to_index,
            &mut files_skipped,
        );

        let mut nodes_added = 0;
        for path in &files_to_index {
            if let Some(node) = Self::create_code_node(path, scope) {
                self.store.add_node(&node).await?;
                nodes_added += 1;
            }
        }

        Ok((nodes_added, files_skipped))
    }

    #[allow(clippy::only_used_in_recursion)]
    fn collect_source_files(
        dir: &Path,
        scope: &ProjectScope,
        depth: usize,
        config: &super::project_scope::IndexingConfig,
        exclusions: &ExclusionRules,
        files: &mut Vec<std::path::PathBuf>,
        skipped: &mut usize,
    ) {
        if depth > config.max_depth {
            return;
        }
        if !is_real_dir(dir) {
            *skipped += 1;
            return;
        }

        let entries = match std::fs::read_dir(dir) {
            Ok(e) => e,
            Err(_) => return,
        };

        for entry in entries.flatten() {
            let path = entry.path();
            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(_) => {
                    *skipped += 1;
                    continue;
                }
            };

            if exclusions.is_excluded(&path) {
                *skipped += 1;
                continue;
            }

            if file_type.is_dir() {
                Self::collect_source_files(
                    &path,
                    scope,
                    depth + 1,
                    config,
                    exclusions,
                    files,
                    skipped,
                );
                continue;
            }
            if !file_type.is_file() {
                *skipped += 1;
                continue;
            }

            if ExclusionRules::is_too_large(&path, config.max_file_size_kb) {
                *skipped += 1;
                continue;
            }

            if !Self::is_source_file(&path) {
                continue;
            }

            files.push(path);
        }
    }

    fn is_source_file(path: &Path) -> bool {
        let source_exts = [
            "rs", "py", "ts", "tsx", "js", "jsx", "go", "java", "kt", "c", "cpp", "cc", "cxx", "h",
            "hpp", "rb", "php", "swift", "scala", "sh", "bash", "sql", "html", "css", "scss",
            "toml", "yaml", "yml", "json", "md",
        ];
        path.extension()
            .and_then(|e| e.to_str())
            .map(|ext| source_exts.contains(&ext))
            .unwrap_or(false)
    }

    fn create_code_node(path: &Path, scope: &ProjectScope) -> Option<CopulaNode> {
        let relative = path
            .strip_prefix(&scope.root_path)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();

        let label = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| relative.clone());

        let now = chrono::Utc::now().to_rfc3339();
        let slug = format!(
            "{}/{}",
            scope.id,
            relative.replace(['/', '\\', '.', ' '], "-")
        );

        Some(CopulaNode {
            id: format!("gido://copula/project/{}/code/{}", scope.id, slug),
            label,
            node_type: NodeType::Code,
            confidence: Confidence::Inferred,
            confidence_score: 0.6,
            source: path.to_string_lossy().to_string(),
            domain: "core".to_string(),
            community: None,
            tier: None,
            summary: relative,
            fingerprint: None,
            created_at: now.clone(),
            updated_at: now,
        })
    }

    async fn index_knowledge_source(
        &mut self,
        scope: &ProjectScope,
        path: &Path,
    ) -> Result<(usize, usize), String> {
        let mut nodes_added = 0;
        let mut files_skipped = 0;
        if !is_real_dir(path) {
            return Ok((nodes_added, 1));
        }

        Self::walk_knowledge_dir(
            self,
            scope,
            path,
            path,
            &mut nodes_added,
            &mut files_skipped,
            0,
        )
        .await?;

        Ok((nodes_added, files_skipped))
    }

    async fn walk_knowledge_dir(
        indexer: &mut GlobalIndexer,
        scope: &ProjectScope,
        root: &Path,
        path: &Path,
        nodes_added: &mut usize,
        files_skipped: &mut usize,
        depth: usize,
    ) -> Result<(), String> {
        if depth > 10 {
            return Ok(());
        }
        if !is_real_dir(path) {
            *files_skipped += 1;
            return Ok(());
        }

        let entries = std::fs::read_dir(path)
            .map_err(|e| format!("Read knowledge source {}: {}", path.display(), e))?;

        for entry in entries.flatten() {
            let entry_path = entry.path();
            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(_) => {
                    *files_skipped += 1;
                    continue;
                }
            };

            if file_type.is_dir() {
                Box::pin(Self::walk_knowledge_dir(
                    indexer,
                    scope,
                    root,
                    &entry_path,
                    nodes_added,
                    files_skipped,
                    depth + 1,
                ))
                .await?;
                continue;
            }
            if !file_type.is_file() {
                *files_skipped += 1;
                continue;
            }

            let ext = entry_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("");
            if ext != "md"
                && ext != "txt"
                && ext != "json"
                && ext != "toml"
                && ext != "yaml"
                && ext != "yml"
            {
                *files_skipped += 1;
                continue;
            }

            let content = std::fs::read_to_string(&entry_path).unwrap_or_default();
            let title = entry_path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "unknown".to_string());

            let summary: String = content.chars().take(200).collect();
            let now = chrono::Utc::now().to_rfc3339();
            // Use relative path for unique slug to avoid collisions across subdirectories
            let relative = entry_path
                .strip_prefix(root)
                .unwrap_or(&entry_path)
                .to_string_lossy()
                .to_string();
            let slug = format!(
                "{}-{}",
                scope.id,
                relative.replace(['/', '\\', '.', ' '], "-")
            );

            let node = CopulaNode {
                id: format!("gido://copula/source/{}/concept/{}", scope.id, slug),
                label: title,
                node_type: NodeType::Concept,
                confidence: Confidence::Inferred,
                confidence_score: 0.5,
                source: entry_path.to_string_lossy().to_string(),
                domain: "core".to_string(),
                community: None,
                tier: None,
                summary,
                fingerprint: None,
                created_at: now.clone(),
                updated_at: now,
            };

            indexer.store.add_node(&node).await?;
            *nodes_added += 1;
        }

        Ok(())
    }
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

/// Expand ~ to home directory.
fn expand_path(path: &str) -> String {
    if path.starts_with("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return format!("{}{}", home.to_string_lossy(), &path[1..]);
        }
    }
    path.to_string()
}

#[cfg(test)]
mod tests {
    use super::super::project_scope::KnowledgeSource;
    use super::*;
    use std::sync::Arc;
    use tempfile::TempDir;

    async fn make_indexer() -> (TempDir, GlobalIndexer) {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("global.muse");
        let muse = Arc::new(crate::muse::memvid_store::MuseStore::create(path).unwrap());
        let store = CopulaStore::from_store(muse).await.unwrap();
        let config = GlobalConfig::default();
        (dir, GlobalIndexer::new(store, config))
    }

    #[tokio::test]
    async fn test_index_empty_config() {
        let (_dir, mut indexer) = make_indexer().await;
        let result = indexer.index_all().await.unwrap();
        assert_eq!(result.projects_indexed, 0);
        assert_eq!(result.nodes_added, 0);
    }

    #[tokio::test]
    async fn test_index_nonexistent_project() {
        let (_dir, mut indexer) = make_indexer().await;
        indexer
            .config
            .projects
            .push(super::super::project_scope::ProjectEntry {
                path: "/nonexistent/project".to_string(),
            });
        let result = indexer.index_all().await.unwrap();
        assert_eq!(result.projects_indexed, 0);
    }

    #[tokio::test]
    async fn test_index_generic_project() {
        let project_dir = TempDir::new().unwrap();
        std::fs::write(project_dir.path().join("main.rs"), "fn main() {}").unwrap();
        std::fs::write(project_dir.path().join("lib.py"), "def hello(): pass").unwrap();

        let scope = ProjectDiscovery::detect_project(project_dir.path()).unwrap();
        let (_dir, mut indexer) = make_indexer().await;
        let (added, _) = indexer.index_project(&scope).await.unwrap();
        assert!(added >= 2);
    }

    #[tokio::test]
    async fn test_index_skips_excluded() {
        let project_dir = TempDir::new().unwrap();
        std::fs::create_dir(project_dir.path().join("node_modules")).unwrap();
        std::fs::write(
            project_dir.path().join("node_modules").join("lib.js"),
            "module.exports = {}",
        )
        .unwrap();
        std::fs::write(project_dir.path().join("app.js"), "console.log('hi')").unwrap();

        let scope = ProjectDiscovery::detect_project(project_dir.path()).unwrap();
        let (_dir, mut indexer) = make_indexer().await;
        let (added, skipped) = indexer.index_project(&scope).await.unwrap();
        assert!(added >= 1);
        assert!(skipped >= 1);
    }

    #[tokio::test]
    async fn test_index_knowledge_source() {
        let source_dir = TempDir::new().unwrap();
        std::fs::write(
            source_dir.path().join("adr-001.md"),
            "# ADR-001: Use OAuth2\n\nWe chose OAuth2 for auth.",
        )
        .unwrap();

        let scope =
            ProjectDiscovery::knowledge_source_scope(source_dir.path(), "Architecture Decisions");
        let (_dir, mut indexer) = make_indexer().await;
        let (added, _) = indexer
            .index_knowledge_source(&scope, source_dir.path())
            .await
            .unwrap();
        assert!(added >= 1);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn index_all_skips_symlinked_knowledge_source_root() {
        let source_dir = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();
        std::fs::write(outside.path().join("leaked.md"), "# Outside").unwrap();
        let link = source_dir.path().join("linked-source");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();

        let (_dir, mut indexer) = make_indexer().await;
        indexer.config.sources.push(KnowledgeSource {
            path: link.to_string_lossy().to_string(),
            format: "markdown".to_string(),
            label: "Linked".to_string(),
        });

        let result = indexer.index_all().await.unwrap();

        assert_eq!(result.projects_indexed, 0);
        assert_eq!(result.nodes_added, 0);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn index_knowledge_source_rejects_symlinked_root() {
        let source_dir = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();
        std::fs::write(outside.path().join("leaked.md"), "# Outside").unwrap();
        let link = source_dir.path().join("linked-source");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();

        let scope = ProjectDiscovery::knowledge_source_scope(&link, "Linked");
        let (_dir, mut indexer) = make_indexer().await;

        let (added, skipped) = indexer.index_knowledge_source(&scope, &link).await.unwrap();

        assert_eq!(added, 0);
        assert_eq!(skipped, 1);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn index_project_skips_symlinked_source_dirs() {
        let project_dir = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();
        std::fs::write(project_dir.path().join("main.rs"), "fn main() {}").unwrap();
        std::fs::write(outside.path().join("leaked.rs"), "pub fn leaked() {}").unwrap();
        std::os::unix::fs::symlink(outside.path(), project_dir.path().join("linked")).unwrap();

        let scope = ProjectDiscovery::detect_project(project_dir.path()).unwrap();
        let (_dir, mut indexer) = make_indexer().await;

        let (added, skipped) = indexer.index_project(&scope).await.unwrap();

        assert_eq!(added, 1);
        assert_eq!(skipped, 1);
    }

    #[test]
    fn test_is_source_file() {
        assert!(GlobalIndexer::is_source_file(Path::new("main.rs")));
        assert!(GlobalIndexer::is_source_file(Path::new("app.py")));
        assert!(GlobalIndexer::is_source_file(Path::new("config.toml")));
        assert!(!GlobalIndexer::is_source_file(Path::new("image.png")));
        assert!(!GlobalIndexer::is_source_file(Path::new("binary.exe")));
    }
}
