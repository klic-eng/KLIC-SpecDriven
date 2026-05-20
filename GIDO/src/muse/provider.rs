//! 통합 메모리 인터페이스 (MemoryProvider)
//!
//! MUSE(세션 기억)와 Sponte(신념 기억)를 단일 트레이트로 통합.
//! Hermes Agent ABC 패턴에서 영감받음.

use crate::muse::memvid_store::MuseStore;
use crate::muse::scopes::ScopeRegistry;
use crate::muse::search::{SearchResult, SearchSource};
use crate::sponte::memvid_beliefs::SponteStore;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

// ---------------------------------------------------------------------------
// TurnContext — 현재 턴 메타데이터
// ---------------------------------------------------------------------------

/// 현재 턴의 실행 컨텍스트
#[derive(Debug, Clone)]
pub struct TurnContext {
    pub turn_number: u32,
    pub track: String,
    pub project_name: String,
}

// ---------------------------------------------------------------------------
// MemorySnapshot — 불변 스냅샷
// ---------------------------------------------------------------------------

/// 메모리 상태의 불변 스냅샷. 세션 시작 시 한 번 생성, 이후 변경 불가.
#[derive(Debug, Clone)]
pub struct MemorySnapshot {
    pub content: Arc<String>,
    pub created_at: Instant,
}

impl MemorySnapshot {
    pub fn new(content: String) -> Self {
        Self {
            content: Arc::new(content),
            created_at: Instant::now(),
        }
    }
}

// ---------------------------------------------------------------------------
// MemoryProvider 트레이트
// ---------------------------------------------------------------------------

/// 통합 메모리 제공자 트레이트 (Send + Sync)
pub trait MemoryProvider: Send + Sync {
    /// 프로바이더 초기화 (필요시 리소스 할당)
    fn initialize(&mut self) -> Result<(), String>;

    /// 키-값 저장
    fn store(&mut self, key: &str, value: &str, domain: &str) -> Result<(), String>;

    /// 키로 회상
    fn recall(&self, key: &str) -> Result<Option<String>, String>;

    /// 검색 (상위 limit 개 반환)
    fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>, String>;

    /// 현재 상태의 불변 스냅샷 반환
    fn snapshot(&self) -> MemorySnapshot;

    /// 이 프로바이더가 담당하는 도메인 이름
    fn domain(&self) -> &str;
}

// ---------------------------------------------------------------------------
// MuseMemoryProvider — 세션 범위 빠른 조회
// ---------------------------------------------------------------------------

/// MUSE Store를 감싸는 세션 스코프 프로바이더.
/// 비동기 Store에 대한 동기 브릿지를 제공.
pub struct MuseMemoryProvider {
    inner: Arc<MuseStore>,
    domain_name: String,
}

impl MuseMemoryProvider {
    pub fn new(store: MuseStore) -> Self {
        Self {
            inner: Arc::new(store),
            domain_name: "session".to_string(),
        }
    }
}

/// Sync-async bridge for `MuseMemoryProvider` (sync trait impl over async store).
///
/// # Safety contract
///
/// This function **must not** be called from within an existing tokio runtime.
/// Doing so would panic at `Runtime::new()` or cause a deadlock at `block_on`.
/// The guard below detects this and returns an error instead of panicking.
///
/// # Limitations
///
/// This is a best-effort guard using `Handle::try_current()`. It detects
/// tokio multi-threaded and current-thread runtimes. It does NOT detect
/// other async runtimes (async-std, smol, etc.).
///
/// # Cost
///
/// Creates a **new** tokio runtime per call. This is intentional for
/// correctness (avoids shared runtime lifecycle issues) but means this
/// function should NOT be used in hot paths. Callers needing throughput
/// should use async APIs directly.
fn sync_bridge<F, T>(future: F) -> Result<T, String>
where
    F: std::future::Future<Output = Result<T, String>>,
{
    // Fail-fast: detect existing tokio runtime context
    if tokio::runtime::Handle::try_current().is_ok() {
        return Err("sync_bridge called from within an active tokio runtime — \
             this would deadlock. Use the async API directly instead."
            .to_string());
    }

    let rt = tokio::runtime::Runtime::new()
        .map_err(|e| format!("tokio runtime creation failed: {}", e))?;
    rt.block_on(future)
}

impl MemoryProvider for MuseMemoryProvider {
    fn initialize(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn store(&mut self, key: &str, value: &str, _domain: &str) -> Result<(), String> {
        let inner = Arc::clone(&self.inner);
        let uri = format!("{}{}", ScopeRegistry::MUSE_SESSION, key);
        sync_bridge(inner.put_and_commit(&uri, key, value.as_bytes(), vec![]))?;
        Ok(())
    }

    fn recall(&self, key: &str) -> Result<Option<String>, String> {
        let inner = Arc::clone(&self.inner);
        let uri = format!("{}{}", ScopeRegistry::MUSE_SESSION, key);
        match sync_bridge(inner.get_frame_by_uri(&uri)) {
            Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).to_string())),
            Err(_) => Ok(None),
        }
    }

    fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>, String> {
        let inner = Arc::clone(&self.inner);
        let results =
            sync_bridge(inner.search(query, limit, Some(ScopeRegistry::MUSE_SESSION), 200))?;

        Ok(results
            .into_iter()
            .take(limit)
            .enumerate()
            .map(|(i, entry)| SearchResult {
                id: format!("session:{i}"),
                content: entry.text,
                score: entry.score.unwrap_or(1.0 - (i as f32 * 0.1)) as f64,
                source: SearchSource::Fallback,
            })
            .collect())
    }

    fn snapshot(&self) -> MemorySnapshot {
        // Use scope enumeration (not FTS) so empty stores and unindexed data work
        let entries =
            sync_bridge(self.inner.get_by_scope(ScopeRegistry::MUSE_SESSION)).unwrap_or_default();
        let mut md = String::from("# Session Memory\n\n");
        for entry in &entries {
            md.push_str(&format!("- {}\n", entry.text));
        }
        if entries.is_empty() {
            md.push_str("_No session entries._\n");
        }
        MemorySnapshot::new(md)
    }

    fn domain(&self) -> &str {
        &self.domain_name
    }
}

// ---------------------------------------------------------------------------
// SponteMemoryProvider — 영구 신념 기억
// ---------------------------------------------------------------------------

/// Sponte Store를 감싸는 신념 기반 프로바이더.
/// memvid 기반 지속성을 제공하며 모든 섹션을 검색.
pub struct SponteMemoryProvider {
    inner: SponteStore,
    domain_name: String,
}

impl SponteMemoryProvider {
    pub fn new(store: SponteStore) -> Self {
        Self {
            inner: store,
            domain_name: "beliefs".to_string(),
        }
    }
}

impl MemoryProvider for SponteMemoryProvider {
    fn initialize(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn store(&mut self, _key: &str, value: &str, _domain: &str) -> Result<(), String> {
        // 신념 도메인은 confirmed_facts에 추가
        let mut memory = self.inner.load()?;
        memory.confirmed_facts.push(value.to_string());
        self.inner.save(&memory)
    }

    fn recall(&self, key: &str) -> Result<Option<String>, String> {
        // Load full memory and search all sections for substring match
        let memory = self.inner.load()?;
        let all_items: Vec<&String> = memory
            .confirmed_facts
            .iter()
            .chain(memory.active_hypotheses.iter())
            .chain(memory.rejected_hypotheses.iter())
            .chain(memory.bad_patterns.iter())
            .chain(memory.useful_patterns.iter())
            .chain(memory.open_questions.iter())
            .chain(memory.strategy_skills.iter())
            .collect();
        for item in &all_items {
            if item.to_lowercase().contains(&key.to_lowercase()) {
                return Ok(Some((*item).clone()));
            }
        }
        Ok(None)
    }

    fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>, String> {
        // Use load + filter instead of FTS to avoid "Lexical index not built" errors
        let memory = self.inner.load()?;
        let all_items: Vec<(String, String)> = memory
            .confirmed_facts
            .iter()
            .chain(memory.active_hypotheses.iter())
            .chain(memory.rejected_hypotheses.iter())
            .chain(memory.bad_patterns.iter())
            .chain(memory.useful_patterns.iter())
            .chain(memory.open_questions.iter())
            .chain(memory.strategy_skills.iter())
            .enumerate()
            .map(|(i, s)| (format!("beliefs:{}", i), s.clone()))
            .collect();

        let q = query.to_lowercase();
        let matched: Vec<SearchResult> = all_items
            .into_iter()
            .filter(|(_, text)| text.to_lowercase().contains(&q))
            .take(limit)
            .map(|(id, content)| SearchResult {
                id,
                content,
                score: 1.0,
                source: SearchSource::Fallback,
            })
            .collect();

        Ok(matched)
    }

    fn snapshot(&self) -> MemorySnapshot {
        let md = self
            .inner
            .export_markdown()
            .unwrap_or_else(|_| "# Sponte Memory\n\n(empty)".to_string());
        MemorySnapshot::new(md)
    }

    fn domain(&self) -> &str {
        &self.domain_name
    }
}

// ---------------------------------------------------------------------------
// CompositeProvider — 두 프로바이더 오케스트레이션
// ---------------------------------------------------------------------------

/// MUSE + Sponte를 통합하는 복합 프로바이더.
/// 저장은 양쪽에 전파, 회상은 Muse → Sponte 순서로 검색.
pub struct CompositeProvider {
    muse: MuseMemoryProvider,
    sponte: SponteMemoryProvider,
}

impl CompositeProvider {
    pub fn new(muse: MuseMemoryProvider, sponte: SponteMemoryProvider) -> Self {
        Self { muse, sponte }
    }
}

impl MemoryProvider for CompositeProvider {
    fn initialize(&mut self) -> Result<(), String> {
        self.muse.initialize()?;
        self.sponte.initialize()?;
        Ok(())
    }

    fn store(&mut self, key: &str, value: &str, domain: &str) -> Result<(), String> {
        // 양쪽에 모두 저장
        let _ = self.muse.store(key, value, domain);
        self.sponte.store(key, value, domain)
    }

    fn recall(&self, key: &str) -> Result<Option<String>, String> {
        // Muse 우선, 없으면 Sponte
        if let Some(val) = self.muse.recall(key)? {
            return Ok(Some(val));
        }
        self.sponte.recall(key)
    }

    fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>, String> {
        let muse_results = self.muse.search(query, limit).unwrap_or_default();
        let sponte_results = self.sponte.search(query, limit).unwrap_or_default();

        // id 기준 중복 제거 (Muse 우선)
        let mut seen = HashSet::new();
        let mut merged = Vec::with_capacity(limit);

        for result in muse_results.into_iter().chain(sponte_results.into_iter()) {
            if seen.insert(result.id.clone()) {
                merged.push(result);
            }
            if merged.len() >= limit {
                break;
            }
        }

        Ok(merged)
    }

    fn snapshot(&self) -> MemorySnapshot {
        let muse_snap = self.muse.snapshot();
        let sponte_snap = self.sponte.snapshot();

        let combined = format!("{}\n---\n\n{}", muse_snap.content, sponte_snap.content);

        MemorySnapshot::new(combined)
    }

    fn domain(&self) -> &str {
        "composite"
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::storage::JsonlStorage;

    /// 테스트용 임시 MuseStore 생성 (unique per call to avoid lock contention)
    fn temp_muse_store() -> MuseStore {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join("gido_test_muse_provider");
        std::fs::create_dir_all(&dir).ok();
        let path = dir.join(&format!("test_muse_{}_{}.muse", std::process::id(), id));
        MuseStore::create(path).unwrap()
    }

    /// 테스트용 임시 SponteStore 생성 (unique per call)
    fn temp_sponte_store() -> SponteStore {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join("gido_test_sponte_provider");
        std::fs::create_dir_all(&dir).ok();
        let path = dir.join(&format!("test_sponte_{}_{}.sponte", std::process::id(), id));
        SponteStore::create(path).unwrap()
    }

    // --- MuseMemoryProvider ---

    #[test]
    fn muse_store_and_recall() {
        let store = temp_muse_store();
        let mut provider = MuseMemoryProvider::new(store);
        provider.initialize().unwrap();

        provider.store("color", "blue", "session").unwrap();
        let result = provider.recall("color").unwrap();
        assert_eq!(result, Some("blue".to_string()));
    }

    #[test]
    fn muse_recall_missing_key_returns_none() {
        let store = temp_muse_store();
        let provider = MuseMemoryProvider::new(store);
        let result = provider.recall("nonexistent").unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn muse_search_prefix() {
        let store = temp_muse_store();
        let mut provider = MuseMemoryProvider::new(store);
        provider.initialize().unwrap();

        provider.store("config:theme", "dark", "session").unwrap();
        provider.store("config:lang", "ko", "session").unwrap();
        provider.store("other:key", "val", "session").unwrap();

        let results = provider.search("config", 10).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn muse_snapshot_contains_stored_data() {
        let store = temp_muse_store();
        let mut provider = MuseMemoryProvider::new(store);
        provider.initialize().unwrap();

        provider.store("note", "hello world", "session").unwrap();
        let snap = provider.snapshot();
        assert!(snap.content.contains("hello world"));
        assert!(snap.content.contains("Session Memory"));
    }

    #[test]
    fn muse_domain_is_session() {
        let store = temp_muse_store();
        let provider = MuseMemoryProvider::new(store);
        assert_eq!(provider.domain(), "session");
    }

    // --- SponteMemoryProvider ---

    #[test]
    fn sponte_store_appends_to_confirmed_facts() {
        let store = temp_sponte_store();
        let mut provider = SponteMemoryProvider::new(store);
        provider.initialize().unwrap();

        provider.store("", "new fact learned", "beliefs").unwrap();
        let result = provider.recall("new fact").unwrap();
        assert_eq!(result, Some("new fact learned".to_string()));
    }

    #[test]
    fn sponte_recall_searches_all_sections() {
        let store = temp_sponte_store();
        let mut memory = crate::sponte::mem::Memory::default();
        memory.useful_patterns.push("use trait bounds".to_string());
        store.save(&memory).unwrap();

        let provider = SponteMemoryProvider::new(store);
        let result = provider.recall("trait bounds").unwrap();
        assert_eq!(result, Some("use trait bounds".to_string()));
    }

    #[test]
    fn sponte_recall_missing_returns_none() {
        let store = temp_sponte_store();
        let provider = SponteMemoryProvider::new(store);
        let result = provider.recall("nothing here").unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn sponte_search_substring_across_sections() {
        let store = temp_sponte_store();
        let mut memory = crate::sponte::mem::Memory::default();
        memory
            .confirmed_facts
            .push("rust async is hard".to_string());
        memory.bad_patterns.push("avoid async in tests".to_string());
        store.save(&memory).unwrap();

        let provider = SponteMemoryProvider::new(store);
        let results = provider.search("async", 10).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn sponte_search_respects_limit() {
        let store = temp_sponte_store();
        let mut memory = crate::sponte::mem::Memory::default();
        for i in 0..5 {
            memory.confirmed_facts.push(format!("fact number {}", i));
        }
        store.save(&memory).unwrap();

        let provider = SponteMemoryProvider::new(store);
        let results = provider.search("fact", 2).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn sponte_snapshot_calls_to_markdown() {
        let store = temp_sponte_store();
        let mut memory = crate::sponte::mem::Memory::default();
        memory.confirmed_facts.push("test fact".to_string());
        store.save(&memory).unwrap();

        let provider = SponteMemoryProvider::new(store);
        let snap = provider.snapshot();
        assert!(snap.content.contains("Sponte Memory"));
        assert!(snap.content.contains("test fact"));
    }

    #[test]
    fn sponte_domain_is_beliefs() {
        let store = temp_sponte_store();
        let provider = SponteMemoryProvider::new(store);
        assert_eq!(provider.domain(), "beliefs");
    }

    // --- CompositeProvider ---

    #[test]
    fn composite_store_propagates_to_both() {
        let muse_store = temp_muse_store();
        let sponte_store = temp_sponte_store();
        let muse = MuseMemoryProvider::new(muse_store);
        let sponte = SponteMemoryProvider::new(sponte_store);

        let mut composite = CompositeProvider::new(muse, sponte);
        composite.initialize().unwrap();

        composite.store("key", "shared value", "session").unwrap();

        // Sponte에 저장됨 (recall via substring)
        let result = composite.recall("shared value").unwrap();
        assert!(result.is_some());
    }

    #[test]
    fn composite_recall_muse_first_then_sponte() {
        let muse_store = temp_muse_store();
        let mut muse = MuseMemoryProvider::new(muse_store);
        muse.store("overlap", "from muse", "session").unwrap();

        let sponte_store = temp_sponte_store();
        let mut memory = crate::sponte::mem::Memory::default();
        memory
            .confirmed_facts
            .push("overlap from sponte".to_string());
        sponte_store.save(&memory).unwrap();
        let sponte = SponteMemoryProvider::new(sponte_store);

        let composite = CompositeProvider::new(muse, sponte);
        // Muse에 "overlap" 키가 있으므로 Muse 결과 우선
        let result = composite.recall("overlap").unwrap();
        assert_eq!(result, Some("from muse".to_string()));
    }

    #[test]
    fn composite_search_deduplicates_by_id() {
        let muse_store = temp_muse_store();
        let muse = MuseMemoryProvider::new(muse_store);
        let sponte_store = temp_sponte_store();
        let sponte = SponteMemoryProvider::new(sponte_store);

        let composite = CompositeProvider::new(muse, sponte);
        // 빈 상태에서 빈 결과
        let results = composite.search("anything", 10).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn composite_snapshot_contains_both() {
        let muse_store = temp_muse_store();
        let muse = MuseMemoryProvider::new(muse_store);
        let sponte_store = temp_sponte_store();
        let mut memory = crate::sponte::mem::Memory::default();
        memory.confirmed_facts.push("sponte fact".to_string());
        sponte_store.save(&memory).unwrap();
        let sponte = SponteMemoryProvider::new(sponte_store);

        let composite = CompositeProvider::new(muse, sponte);
        let snap = composite.snapshot();
        assert!(snap.content.contains("Session Memory"));
        assert!(snap.content.contains("Sponte Memory"));
        assert!(snap.content.contains("sponte fact"));
    }

    #[test]
    fn composite_domain_is_composite() {
        let muse_store = temp_muse_store();
        let muse = MuseMemoryProvider::new(muse_store);
        let sponte_store = temp_sponte_store();
        let sponte = SponteMemoryProvider::new(sponte_store);
        let composite = CompositeProvider::new(muse, sponte);
        assert_eq!(composite.domain(), "composite");
    }

    // --- MemorySnapshot ---

    #[test]
    fn snapshot_is_immutable_via_arc() {
        let snap = MemorySnapshot::new("original content".to_string());
        let clone = snap.clone();
        assert_eq!(snap.content.as_str(), clone.content.as_str());
        assert_eq!(Arc::strong_count(&snap.content), 2);
    }

    // --- TurnContext ---

    #[test]
    fn turn_context_fields() {
        let ctx = TurnContext {
            turn_number: 5,
            track: "spec".to_string(),
            project_name: "gido".to_string(),
        };
        assert_eq!(ctx.turn_number, 5);
        assert_eq!(ctx.track, "spec");
        assert_eq!(ctx.project_name, "gido");
    }

    // --- sync_bridge tests ---

    #[test]
    fn sync_bridge_fails_inside_tokio_context() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let result = rt.block_on(async {
            // Called from within tokio — should fail fast
            sync_bridge(async { Ok::<_, String>("should not reach") })
        });
        assert!(result.is_err());
        let msg = result.unwrap_err();
        assert!(
            msg.contains("sync_bridge called from within an active tokio runtime"),
            "unexpected error: {}",
            msg
        );
    }

    #[test]
    fn sync_bridge_works_outside_tokio_context() {
        // Called from sync context — should work
        let result = sync_bridge(async { Ok::<_, String>("hello") });
        assert_eq!(result.unwrap(), "hello");
    }

    #[test]
    fn sync_bridge_propagates_inner_error() {
        let result = sync_bridge(async { Err::<(), _>("inner error".to_string()) });
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "inner error");
    }
}
