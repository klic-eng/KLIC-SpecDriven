//! Sponte memvid-backed beliefs store
//!
//! Wraps `memvid_core::Memvid` in a `std::sync::Mutex` for sync access.
//! Each Memory section is stored as a single frame with a known URI.
//! Uses `update_frame`/`delete_frame` for mutations (Branch A).

use crate::muse::scopes::ScopeRegistry;
use crate::sponte::mem::{BeliefUpdate, Memory};
use memvid_core::{Memvid, PutOptions, SearchHit, SearchRequest};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

/// URI constants for each Memory section
///
/// Intentional exception: these literals are fixed persisted section keys, not general-purpose
/// storage-scope constants. The namespace prefix itself is standardized via `ScopeRegistry::SPONTE_SCOPE`.
const URI_CONFIRMED: &str = "gido://sponte/confirmed/latest";
const URI_ACTIVE: &str = "gido://sponte/active/latest";
const URI_REJECTED: &str = "gido://sponte/rejected/latest";
const URI_BAD: &str = "gido://sponte/bad/latest";
const URI_USEFUL: &str = "gido://sponte/useful/latest";
const URI_QUESTIONS: &str = "gido://sponte/question/latest";
const URI_STRATEGY: &str = "gido://sponte/strategy/latest";

/// All section URIs in order matching Memory fields
#[allow(dead_code)]
const SECTION_URIS: &[&str] = &[
    URI_CONFIRMED,
    URI_ACTIVE,
    URI_REJECTED,
    URI_BAD,
    URI_USEFUL,
    URI_QUESTIONS,
    URI_STRATEGY,
];

const LOCK_RETRY_ATTEMPTS: u64 = 48;
const LOCK_RETRY_BASE_DELAY_MS: u64 = 25;
const LOCK_RETRY_MAX_DELAY_MS: u64 = 250;

static TANTIVY_WRITER_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

/// Sponte beliefs store — sync wrapper around `Memvid`
pub struct SponteStore {
    inner: std::sync::Mutex<Memvid>,
    path: PathBuf,
}

fn retry_lock_busy_operation<T, F>(mut op: F) -> Result<T, String>
where
    F: FnMut() -> Result<T, String>,
{
    let mut last_error = None;
    for attempt in 0..LOCK_RETRY_ATTEMPTS {
        match op() {
            Ok(value) => return Ok(value),
            Err(msg) => {
                if !is_lock_busy_error(&msg) {
                    return Err(msg);
                }
                last_error = Some(msg);
                if attempt + 1 < LOCK_RETRY_ATTEMPTS {
                    std::thread::sleep(lock_retry_delay(attempt));
                }
            }
        }
    }

    Err(last_error.unwrap_or_else(|| "Lock-busy operation failed".to_string()))
}

fn is_lock_busy_error(message: &str) -> bool {
    message.contains("LockBusy")
        || message.contains("Failed to acquire Lockfile")
        || message.contains("Failed to acquire index lock")
        || message.contains("index writer unavailable")
}

fn lock_retry_delay(attempt: u64) -> std::time::Duration {
    std::time::Duration::from_millis(
        (LOCK_RETRY_BASE_DELAY_MS * (attempt + 1)).min(LOCK_RETRY_MAX_DELAY_MS),
    )
}

fn with_tantivy_writer_lock<T, F>(op: F) -> Result<T, String>
where
    F: FnOnce() -> Result<T, String>,
{
    let lock = TANTIVY_WRITER_LOCK.get_or_init(|| Mutex::new(()));
    let _guard = lock.lock().map_err(|e| e.to_string())?;
    op()
}

impl SponteStore {
    /// Create a new `.sponte` file
    pub fn create(path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mem = with_tantivy_writer_lock(|| {
            retry_lock_busy_operation(|| Memvid::create(&path).map_err(|e| e.to_string()))
        })?;
        Ok(Self {
            inner: std::sync::Mutex::new(mem),
            path,
        })
    }

    /// Open an existing `.sponte` file for read/write
    pub fn open(path: PathBuf) -> Result<Self, String> {
        let mem = with_tantivy_writer_lock(|| {
            retry_lock_busy_operation(|| Memvid::open(&path).map_err(|e| e.to_string()))
        })?;
        Ok(Self {
            inner: std::sync::Mutex::new(mem),
            path,
        })
    }

    /// Open existing or create if absent
    pub fn open_or_create(path: PathBuf) -> Result<Self, String> {
        if path.exists() {
            Self::open(path)
        } else {
            Self::create(path)
        }
    }

    /// Load all beliefs into a Memory struct
    pub fn load(&self) -> Result<Memory, String> {
        let mut mem = self.inner.lock().map_err(|e| e.to_string())?;

        let confirmed = read_section(&mut mem, URI_CONFIRMED)?;
        let active = read_section(&mut mem, URI_ACTIVE)?;
        let rejected = read_section(&mut mem, URI_REJECTED)?;
        let bad = read_section(&mut mem, URI_BAD)?;
        let useful = read_section(&mut mem, URI_USEFUL)?;
        let questions = read_section(&mut mem, URI_QUESTIONS)?;
        let strategy = read_section(&mut mem, URI_STRATEGY)?;

        Ok(Memory {
            confirmed_facts: confirmed,
            active_hypotheses: active,
            rejected_hypotheses: rejected,
            bad_patterns: bad,
            useful_patterns: useful,
            open_questions: questions,
            strategy_skills: strategy,
        })
    }

    /// Save a Memory struct, replacing all sections
    pub fn save(&self, memory: &Memory) -> Result<(), String> {
        with_tantivy_writer_lock(|| {
            let mut mem = self.inner.lock().map_err(|e| e.to_string())?;

            let sections: Vec<(&str, &[String])> = vec![
                (URI_CONFIRMED, &memory.confirmed_facts),
                (URI_ACTIVE, &memory.active_hypotheses),
                (URI_REJECTED, &memory.rejected_hypotheses),
                (URI_BAD, &memory.bad_patterns),
                (URI_USEFUL, &memory.useful_patterns),
                (URI_QUESTIONS, &memory.open_questions),
                (URI_STRATEGY, &memory.strategy_skills),
            ];

            for (uri, items) in &sections {
                let content = items.join("\n");
                retry_lock_busy_operation(|| upsert_frame(&mut mem, uri, uri, content.as_bytes()))?;
            }

            retry_lock_busy_operation(|| mem.commit().map_err(|e| e.to_string()))
        })
    }

    /// Apply a single belief update (incremental)
    pub fn apply_update(&self, update: BeliefUpdate, _round: u32) -> Result<(), String> {
        let mut memory = self.load()?;
        memory.apply_update(update);
        self.save(&memory)
    }

    /// Compact the store by removing deleted/tombstoned frames.
    ///
    /// **Note:** Internally calls `commit()` before vacuuming, so any uncommitted
    /// pending writes are flushed as a side effect.
    pub fn compact(&self) -> Result<(), String> {
        with_tantivy_writer_lock(|| {
            let mut mem = self.inner.lock().map_err(|e| e.to_string())?;
            retry_lock_busy_operation(|| mem.vacuum().map_err(|e| e.to_string()))
        })
    }

    /// Export beliefs as Markdown (for mem.md read-only view)
    pub fn export_markdown(&self) -> Result<String, String> {
        let memory = self.load()?;
        Ok(memory.to_markdown())
    }

    /// Import from existing Markdown content (migration)
    pub fn import_markdown(&self, md_content: &str) -> Result<usize, String> {
        let memory = Memory::parse(md_content)?;
        let total = memory.confirmed_facts.len()
            + memory.active_hypotheses.len()
            + memory.rejected_hypotheses.len()
            + memory.bad_patterns.len()
            + memory.useful_patterns.len()
            + memory.open_questions.len()
            + memory.strategy_skills.len();
        if total > 0 {
            self.save(&memory)?;
        }
        Ok(total)
    }

    /// Search beliefs using full-text search.
    ///
    /// **Note:** Requires at least one `save()` (which calls `commit()`) to have been
    /// performed on this store, so that the Tantivy lex index is initialized.
    /// Calling `search()` on a freshly `open()`ed store with no prior commits
    /// will return `Err("LexNotEnabled")`.
    pub fn search(&self, query: &str, top_k: usize) -> Result<Vec<SearchHit>, String> {
        let mut mem = self.inner.lock().map_err(|e| e.to_string())?;
        let request = SearchRequest {
            query: query.to_string(),
            top_k,
            snippet_chars: 200,
            uri: None,
            scope: Some(ScopeRegistry::SPONTE_SCOPE.to_string()),
            cursor: None,
            temporal: None,
            as_of_frame: None,
            as_of_ts: None,
            no_sketch: true,
            acl_context: None,
            acl_enforcement_mode: memvid_core::AclEnforcementMode::default(),
        };
        let resp = mem.search(request).map_err(|e| e.to_string())?;
        Ok(resp.hits)
    }

    /// Get total frame count
    pub fn frame_count(&self) -> Result<usize, String> {
        let mem = self.inner.lock().map_err(|e| e.to_string())?;
        let stats = mem.stats().map_err(|e| e.to_string())?;
        Ok(stats.frame_count as usize)
    }

    /// Path to the backing file
    pub fn path(&self) -> &PathBuf {
        &self.path
    }
}

/// Read a section from memvid by URI, returning lines as a Vec<String>
fn read_section(mem: &mut Memvid, uri: &str) -> Result<Vec<String>, String> {
    let frame = match mem.frame_by_uri(uri) {
        Ok(f) => f,
        Err(_) => return Ok(Vec::new()), // Frame doesn't exist yet
    };
    let payload = mem
        .frame_canonical_payload(frame.id)
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&payload);
    Ok(text
        .lines()
        .map(|l| l.to_string())
        .filter(|l| !l.is_empty())
        .collect())
}

/// Insert or update a frame at the given URI
fn upsert_frame(mem: &mut Memvid, uri: &str, title: &str, content: &[u8]) -> Result<(), String> {
    // Try to find existing frame
    if let Ok(existing) = mem.frame_by_uri(uri) {
        // Update existing frame
        let opts = PutOptions::builder()
            .uri(uri)
            .title(title)
            .search_text(String::from_utf8_lossy(content).into_owned())
            .build();
        mem.update_frame(existing.id, Some(content.to_vec()), opts, None)
            .map_err(|e| e.to_string())?;
    } else {
        // Insert new frame
        let opts = PutOptions::builder()
            .uri(uri)
            .title(title)
            .search_text(String::from_utf8_lossy(content).into_owned())
            .build();
        mem.put_bytes_with_options(content, opts)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use tempfile::TempDir;

    fn tmp_store() -> (TempDir, SponteStore) {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("test.sponte");
        let store = SponteStore::create(path).unwrap();
        (dir, store)
    }

    #[test]
    fn retry_lock_busy_operation_survives_full_test_tantivy_writer_contention() {
        let attempts = Cell::new(0_u64);

        let result = retry_lock_busy_operation(|| {
            let next = attempts.get() + 1;
            attempts.set(next);
            if next < 48 {
                Err("Tantivy error: tantivy index writer unavailable".to_string())
            } else {
                Ok("ok")
            }
        });

        assert_eq!(result.unwrap(), "ok");
        assert_eq!(attempts.get(), 48);
    }

    #[test]
    fn test_save_and_load() {
        let (_dir, store) = tmp_store();
        let mut memory = Memory::default();
        memory.confirmed_facts.push("[R1] Test fact".to_string());
        memory
            .active_hypotheses
            .push("[proposed] Test hypothesis".to_string());
        memory.bad_patterns.push("[R1] Bad pattern".to_string());

        store.save(&memory).unwrap();
        let loaded = store.load().unwrap();

        assert_eq!(loaded.confirmed_facts, memory.confirmed_facts);
        assert_eq!(loaded.active_hypotheses, memory.active_hypotheses);
        assert_eq!(loaded.bad_patterns, memory.bad_patterns);
        assert!(loaded.rejected_hypotheses.is_empty());
    }

    #[test]
    fn test_export_markdown() {
        let (_dir, store) = tmp_store();
        let mut memory = Memory::default();
        memory.confirmed_facts.push("[R1] Fact one".to_string());
        memory
            .useful_patterns
            .push("Reuse this pattern".to_string());
        store.save(&memory).unwrap();

        let md = store.export_markdown().unwrap();
        assert!(md.contains("## Confirmed Facts"));
        assert!(md.contains("- [R1] Fact one"));
        assert!(md.contains("## Useful Patterns"));
    }

    #[test]
    fn test_import_markdown() {
        let (_dir, store) = tmp_store();
        let md = "# Sponte Memory\n\n## Confirmed Facts\n- [R1] Imported fact\n\n## Active Hypotheses\n- [proposed] New idea\n";
        let count = store.import_markdown(md).unwrap();
        assert_eq!(count, 2);

        let loaded = store.load().unwrap();
        assert_eq!(loaded.confirmed_facts.len(), 1);
        assert_eq!(loaded.active_hypotheses.len(), 1);
    }

    #[test]
    fn test_apply_update() {
        let (_dir, store) = tmp_store();
        let mut memory = Memory::default();
        memory
            .active_hypotheses
            .push("[proposed] Test idea".to_string());
        store.save(&memory).unwrap();

        let update = BeliefUpdate::Keep {
            round: 1,
            description: "Test idea".to_string(),
            from_active: Some("[proposed] Test idea".to_string()),
        };
        store.apply_update(update, 1).unwrap();

        let loaded = store.load().unwrap();
        assert!(loaded
            .confirmed_facts
            .iter()
            .any(|f| f.contains("Test idea")));
        assert!(loaded.active_hypotheses.is_empty());
    }

    #[test]
    fn test_open_or_create() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("auto.sponte");
        assert!(!path.exists());

        let store = SponteStore::open_or_create(path.clone()).unwrap();
        let mut memory = Memory::default();
        memory.confirmed_facts.push("[R1] Persist".to_string());
        store.save(&memory).unwrap();
        drop(store);

        let store2 = SponteStore::open_or_create(path).unwrap();
        let loaded = store2.load().unwrap();
        assert_eq!(loaded.confirmed_facts.len(), 1);
    }

    #[test]
    fn test_search() {
        let (_dir, store) = tmp_store();
        let mut memory = Memory::default();
        memory
            .confirmed_facts
            .push("[R1] The quick brown fox jumps high".to_string());
        store.save(&memory).unwrap();

        let results = store.search("quick brown fox", 5).unwrap();
        assert!(!results.is_empty());
    }

    #[test]
    fn test_sponte_uris_use_sponte_namespace() {
        assert_eq!(URI_CONFIRMED, "gido://sponte/confirmed/latest");
        assert_eq!(URI_ACTIVE, "gido://sponte/active/latest");
        assert_eq!(URI_REJECTED, "gido://sponte/rejected/latest");
        assert_eq!(URI_BAD, "gido://sponte/bad/latest");
        assert_eq!(URI_USEFUL, "gido://sponte/useful/latest");
        assert_eq!(URI_QUESTIONS, "gido://sponte/question/latest");
        assert_eq!(URI_STRATEGY, "gido://sponte/strategy/latest");
    }
}
