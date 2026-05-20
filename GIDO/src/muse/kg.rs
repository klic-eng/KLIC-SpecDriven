//! Lightweight Knowledge Graph — memvid-backed triple store
//!
//! Stores spec↔code↔belief relations as RDF-style triples under `gido://kg/{uuid}`.
//! Deliberately Create/Read only — no delete or update semantics.

use crate::muse::scopes::ScopeRegistry;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

// === Triple Model ===

/// A single knowledge-graph triple.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct KgTriple {
    /// Unique record ID (UUID)
    pub id: String,
    /// Subject entity URI (e.g. `gido://spec/user-auth`)
    pub subject: String,
    /// Predicate / relation type (e.g. `implements`, `depends_on`)
    pub predicate: String,
    /// Object entity URI (e.g. `gido://code/src/auth/mod.rs`)
    pub object: String,
}

impl KgTriple {
    /// Create a new triple with an auto-generated UUID.
    pub fn new(
        subject: impl Into<String>,
        predicate: impl Into<String>,
        object: impl Into<String>,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            subject: subject.into(),
            predicate: predicate.into(),
            object: object.into(),
        }
    }

    /// Create with explicit ID (for deserialization / testing).
    pub fn with_id(
        id: impl Into<String>,
        subject: impl Into<String>,
        predicate: impl Into<String>,
        object: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            subject: subject.into(),
            predicate: predicate.into(),
            object: object.into(),
        }
    }
}

// === In-memory Indexes ===

/// Composite key for dedup: (subject, predicate, object) as a single string.
fn dedup_key(t: &KgTriple) -> String {
    format!("{}\0{}\0{}", t.subject, t.predicate, t.object)
}

/// Triple indexes rebuilt on load.
struct KgIndex {
    /// subject -> set of triple IDs
    by_subject: HashMap<String, HashSet<String>>,
    /// object -> set of triple IDs
    by_object: HashMap<String, HashSet<String>>,
    /// (subject, predicate, object) -> triple ID  (for dedup)
    dedup: HashMap<String, String>,
}

impl KgIndex {
    fn new() -> Self {
        Self {
            by_subject: HashMap::new(),
            by_object: HashMap::new(),
            dedup: HashMap::new(),
        }
    }

    fn insert(&mut self, triple: &KgTriple) {
        self.by_subject
            .entry(triple.subject.clone())
            .or_default()
            .insert(triple.id.clone());

        self.by_object
            .entry(triple.object.clone())
            .or_default()
            .insert(triple.id.clone());

        self.dedup.insert(dedup_key(triple), triple.id.clone());
    }

    fn is_duplicate(&self, triple: &KgTriple) -> bool {
        self.dedup.contains_key(&dedup_key(triple))
    }
}

// === Entity URI Builders ===

/// Builders for KG entity URIs — separate from storage scope constants.
///
/// Storage scope: `ScopeRegistry::KG` = `gido://kg/`
/// Entity URIs below identify the *nodes* in the graph, not storage locations.
pub struct KgUriBuilder;

impl KgUriBuilder {
    /// Spec entity URI: `gido://spec/{spec_id}`
    pub fn spec(spec_id: &str) -> String {
        format!("gido://spec/{}", spec_id)
    }

    /// Code entity URI: `gido://code/{repo_relative_path}`
    ///
    /// Path must be repo-relative (no leading `/`, no `..` escape).
    pub fn code(repo_relative_path: &str) -> Result<String, String> {
        let normalized = normalize_repo_path(repo_relative_path)?;
        Ok(format!("gido://code/{}", normalized))
    }

    /// Sponte entity URI: `gido://sponte/{section}/{key}`
    pub fn sponte(section: &str, key: &str) -> String {
        format!("gido://sponte/{}/{}", section, key)
    }
}

/// Normalize a repo-relative path: no leading `/`, no `..` escape.
fn normalize_repo_path(path: &str) -> Result<String, String> {
    // Strip leading slashes
    let stripped = path.trim_start_matches('/');

    // Split into components and resolve `.` / `..`
    let mut parts = Vec::new();
    for component in stripped.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err(format!("Path escapes repository root: {}", path));
                }
            }
            _ => parts.push(component),
        }
    }

    if parts.is_empty() {
        return Err(format!("Path is empty after normalization: {}", path));
    }

    Ok(parts.join("/"))
}

// === KG Store ===

/// Lightweight knowledge-graph store backed by memvid.
///
/// Loads all triples into memory on first access, rebuilds indexes,
/// and appends new triples via `add()`.
pub struct KgStore {
    store: Arc<super::memvid_store::MuseStore>,
    triples: Vec<KgTriple>,
    index: KgIndex,
    loaded: bool,
}

impl KgStore {
    /// Create using the project's shared MuseStore.
    pub async fn new() -> Result<Self, String> {
        let store = super::shared_store::shared_muse_store()?;
        let mut kg = Self {
            store,
            triples: Vec::new(),
            index: KgIndex::new(),
            loaded: false,
        };
        kg.load().await?;
        Ok(kg)
    }

    /// Create with an explicit MuseStore (for testing).
    pub async fn from_store(store: Arc<super::memvid_store::MuseStore>) -> Result<Self, String> {
        let mut kg = Self {
            store,
            triples: Vec::new(),
            index: KgIndex::new(),
            loaded: false,
        };
        kg.load().await?;
        Ok(kg)
    }

    /// Load all triples from memvid and rebuild indexes.
    async fn load(&mut self) -> Result<(), String> {
        let entries = self.store.get_json_by_scope(ScopeRegistry::KG).await?;

        self.triples.clear();
        self.index = KgIndex::new();

        for value in entries {
            if let Ok(triple) = serde_json::from_value::<KgTriple>(value) {
                self.index.insert(&triple);
                self.triples.push(triple);
            }
        }

        self.loaded = true;
        Ok(())
    }

    /// Add a triple. Ignored if an identical (subject, predicate, object) already exists.
    /// Returns `true` if the triple was actually added, `false` if it was a duplicate.
    pub async fn add(&mut self, triple: KgTriple) -> Result<bool, String> {
        if self.index.is_duplicate(&triple) {
            return Ok(false);
        }

        let uri = format!("{}{}", ScopeRegistry::KG, triple.id);
        let json = serde_json::to_string(&triple)
            .map_err(|e| format!("Failed to serialize triple: {}", e))?;

        self.store
            .put_and_commit(&uri, &triple.id, json.as_bytes(), vec![])
            .await?;

        self.index.insert(&triple);
        self.triples.push(triple);

        Ok(true)
    }

    /// Query triples by subject, optionally filtered by predicate.
    pub fn query(&self, subject: &str, predicate: Option<&str>) -> Vec<&KgTriple> {
        let ids = self.index.by_subject.get(subject);

        match ids {
            Some(ids) => self
                .triples
                .iter()
                .filter(|t| ids.contains(&t.id) && predicate.is_none_or(|p| p == t.predicate))
                .collect(),
            None => Vec::new(),
        }
    }

    /// Query triples by object, optionally filtered by predicate.
    pub fn query_by_object(&self, object: &str, predicate: Option<&str>) -> Vec<&KgTriple> {
        let ids = self.index.by_object.get(object);

        match ids {
            Some(ids) => self
                .triples
                .iter()
                .filter(|t| ids.contains(&t.id) && predicate.is_none_or(|p| p == t.predicate))
                .collect(),
            None => Vec::new(),
        }
    }

    /// Total triple count.
    pub fn len(&self) -> usize {
        self.triples.len()
    }

    /// Whether store is empty.
    pub fn is_empty(&self) -> bool {
        self.triples.is_empty()
    }

    /// Get all triples.
    pub fn all(&self) -> &[KgTriple] {
        &self.triples
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    async fn test_store() -> (TempDir, KgStore) {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("test_kg.muse");
        let muse = Arc::new(super::super::memvid_store::MuseStore::create(path).unwrap());
        let store = KgStore::from_store(muse).await.unwrap();
        (dir, store)
    }

    #[tokio::test]
    async fn test_triple_creation() {
        let t = KgTriple::new("gido://spec/auth", "implements", "gido://code/src/auth.rs");
        assert!(!t.id.is_empty());
        assert_eq!(t.subject, "gido://spec/auth");
        assert_eq!(t.predicate, "implements");
        assert_eq!(t.object, "gido://code/src/auth.rs");
    }

    #[tokio::test]
    async fn test_kg_store_add_and_query() {
        let (_dir, mut store) = test_store().await;
        assert!(store.is_empty());

        let t = KgTriple::new("gido://spec/auth", "implements", "gido://code/src/auth.rs");
        let added = store.add(t).await.unwrap();
        assert!(added);
        assert_eq!(store.len(), 1);

        let results = store.query("gido://spec/auth", None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].predicate, "implements");
    }

    #[tokio::test]
    async fn test_kg_store_duplicate_suppression() {
        let (_dir, mut store) = test_store().await;

        let t1 = KgTriple::new("s", "p", "o");
        let t2 = KgTriple::new("s", "p", "o");

        assert!(store.add(t1).await.unwrap());
        assert!(!store.add(t2).await.unwrap()); // duplicate ignored
        assert_eq!(store.len(), 1);
    }

    #[tokio::test]
    async fn test_kg_store_query_by_predicate() {
        let (_dir, mut store) = test_store().await;

        store
            .add(KgTriple::new("s1", "implements", "o1"))
            .await
            .unwrap();
        store
            .add(KgTriple::new("s1", "depends_on", "o2"))
            .await
            .unwrap();

        let results = store.query("s1", Some("implements"));
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].object, "o1");
    }

    #[tokio::test]
    async fn test_kg_store_query_by_object() {
        let (_dir, mut store) = test_store().await;

        store
            .add(KgTriple::new("s1", "implements", "o1"))
            .await
            .unwrap();
        store
            .add(KgTriple::new("s2", "references", "o1"))
            .await
            .unwrap();
        store
            .add(KgTriple::new("s3", "implements", "o2"))
            .await
            .unwrap();

        let results = store.query_by_object("o1", None);
        assert_eq!(results.len(), 2);

        let filtered = store.query_by_object("o1", Some("implements"));
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].subject, "s1");
    }

    #[tokio::test]
    async fn test_kg_store_persistence_across_reloads() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("test_kg_persist.muse");
        let muse = Arc::new(super::super::memvid_store::MuseStore::create(path).unwrap());

        {
            let mut store = KgStore::from_store(Arc::clone(&muse)).await.unwrap();
            store.add(KgTriple::new("s1", "p1", "o1")).await.unwrap();
            store.add(KgTriple::new("s2", "p2", "o2")).await.unwrap();
        }

        // Reload from same store
        let store2 = KgStore::from_store(muse).await.unwrap();
        assert_eq!(store2.len(), 2);
        assert_eq!(store2.query("s1", None).len(), 1);
        assert_eq!(store2.query_by_object("o2", None).len(), 1);
    }

    #[tokio::test]
    async fn test_kg_store_empty_query() {
        let (_dir, store) = test_store().await;
        assert!(store.query("nonexistent", None).is_empty());
        assert!(store.query_by_object("nonexistent", None).is_empty());
    }

    // === URI Builder tests ===

    #[test]
    fn test_uri_spec() {
        assert_eq!(KgUriBuilder::spec("user-auth"), "gido://spec/user-auth");
    }

    #[test]
    fn test_uri_code() {
        assert_eq!(
            KgUriBuilder::code("src/auth/mod.rs").unwrap(),
            "gido://code/src/auth/mod.rs"
        );
    }

    #[test]
    fn test_uri_code_strips_leading_slash() {
        assert_eq!(
            KgUriBuilder::code("/src/main.rs").unwrap(),
            "gido://code/src/main.rs"
        );
    }

    #[test]
    fn test_uri_code_rejects_escape() {
        assert!(KgUriBuilder::code("../../etc/passwd").is_err());
    }

    #[test]
    fn test_uri_code_normalizes_dots() {
        assert_eq!(
            KgUriBuilder::code("src/../lib/mod.rs").unwrap(),
            "gido://code/lib/mod.rs"
        );
    }

    #[test]
    fn test_uri_sponte() {
        assert_eq!(
            KgUriBuilder::sponte("beliefs", "h1"),
            "gido://sponte/beliefs/h1"
        );
    }
}
