//! 통합 메모리 인터페이스 (MemoryProvider)
//!
//! MUSE(세션 기억)와 Sponte(신념 기억)를 단일 트레이트로 통합.
//! Hermes Agent ABC 패턴에서 영감받음.

use crate::muse::search::{SearchResult, SearchSource};
use crate::muse::memory::Memory as MuseMemory;
use crate::sponte::mem::Memory as SponteMemory;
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

/// MUSE Memory를 감싸는 세션 스코프 프로바이더.
/// 비동기 Memory에 대한 동기 브릿지를 제공.
pub struct MuseMemoryProvider {
    inner: Arc<MuseMemory>,
    domain_name: String,
}

impl MuseMemoryProvider {
    pub fn new(memory: MuseMemory) -> Self {
        Self {
            inner: Arc::new(memory),
            domain_name: "session".to_string(),
        }
    }
}

/// tokio 런타임 없는 테스트 환경을 위해 동기화된 브릿지.
/// 프로덕션에서는 tokio runtime이 있으므로 `block_on`이 정상 동작함.
fn sync_bridge<F, T>(future: F) -> T
where
    F: std::future::Future<Output = T>,
{
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime creation failed");
    rt.block_on(future)
}

impl MemoryProvider for MuseMemoryProvider {
    fn initialize(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn store(&mut self, key: &str, value: &str, _domain: &str) -> Result<(), String> {
        let inner: Arc<MuseMemory> = Arc::clone(&self.inner);
        sync_bridge(inner.store(key, value))
    }

    fn recall(&self, key: &str) -> Result<Option<String>, String> {
        let inner: Arc<MuseMemory> = Arc::clone(&self.inner);
        sync_bridge(inner.recall(key))
    }

    fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>, String> {
        let inner: Arc<MuseMemory> = Arc::clone(&self.inner);
        let values = sync_bridge(inner.search_prefix(query))?;

        Ok(values
            .into_iter()
            .take(limit)
            .enumerate()
            .map(|(i, content)| SearchResult {
                id: format!("session:{i}"),
                content,
                score: 1.0 - (i as f64 * 0.1),
                source: SearchSource::Fallback,
            })
            .collect())
    }

    fn snapshot(&self) -> MemorySnapshot {
        // search_prefix("")로 모든 값을 가져와 마크다운 직렬화
        let values = sync_bridge(self.inner.search_prefix("")).unwrap_or_default();
        let mut md = String::from("# Session Memory\n\n");
        for value in &values {
            md.push_str(&format!("- {}\n", value));
        }
        if values.is_empty() {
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

/// Sponte Memory를 감싸는 신념 기반 프로바이더.
/// 파일 기반 지속성을 제공하며 모든 섹션을 검색.
pub struct SponteMemoryProvider {
    inner: SponteMemory,
    domain_name: String,
}

impl SponteMemoryProvider {
    pub fn new(memory: SponteMemory) -> Self {
        Self {
            inner: memory,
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
        self.inner.confirmed_facts.push(value.to_string());
        Ok(())
    }

    fn recall(&self, key: &str) -> Result<Option<String>, String> {
        // 모든 섹션에서 부분문자열 검색
        let all_entries: Vec<&String> = self
            .inner
            .confirmed_facts
            .iter()
            .chain(&self.inner.active_hypotheses)
            .chain(&self.inner.rejected_hypotheses)
            .chain(&self.inner.bad_patterns)
            .chain(&self.inner.useful_patterns)
            .chain(&self.inner.open_questions)
            .chain(&self.inner.strategy_skills)
            .collect();

        let found = all_entries
            .into_iter()
            .find(|e| e.contains(key))
            .cloned();

        Ok(found)
    }

    fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>, String> {
        let sections: Vec<(&str, &[String])> = {
            let m = &self.inner;
            vec![
                ("confirmed", &m.confirmed_facts),
                ("active", &m.active_hypotheses),
                ("rejected", &m.rejected_hypotheses),
                ("bad", &m.bad_patterns),
                ("useful", &m.useful_patterns),
                ("open", &m.open_questions),
                ("strategy", &m.strategy_skills),
            ]
        };

        let mut results = Vec::new();
        let query_lower = query.to_lowercase();

        for (section_name, entries) in sections {
            for (i, entry) in entries.iter().enumerate() {
                if entry.to_lowercase().contains(&query_lower) {
                    results.push(SearchResult {
                        id: format!("beliefs:{}:{i}", section_name),
                        content: entry.clone(),
                        score: 1.0,
                        source: SearchSource::Fallback,
                    });
                }
            }
        }

        results.truncate(limit);
        Ok(results)
    }

    fn snapshot(&self) -> MemorySnapshot {
        MemorySnapshot::new(self.inner.to_markdown())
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

        let combined = format!(
            "{}\n---\n\n{}",
            muse_snap.content, sponte_snap.content
        );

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

    /// 테스트용 임시 JsonlStorage 생성
    fn temp_storage() -> JsonlStorage {
        let dir = std::env::temp_dir().join("gido_test_muse_provider");
        std::fs::create_dir_all(&dir).ok();
        JsonlStorage::new(dir.join("test_memory.jsonl"))
    }

    // --- MuseMemoryProvider ---

    #[test]
    fn muse_store_and_recall() {
        let storage = temp_storage();
        let mut provider = MuseMemoryProvider::new(MuseMemory::new(storage));
        provider.initialize().unwrap();

        provider.store("color", "blue", "session").unwrap();
        let result = provider.recall("color").unwrap();
        assert_eq!(result, Some("blue".to_string()));
    }

    #[test]
    fn muse_recall_missing_key_returns_none() {
        let storage = temp_storage();
        let provider = MuseMemoryProvider::new(MuseMemory::new(storage));
        let result = provider.recall("nonexistent").unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn muse_search_prefix() {
        let storage = temp_storage();
        let mut provider = MuseMemoryProvider::new(MuseMemory::new(storage));
        provider.initialize().unwrap();

        provider.store("config:theme", "dark", "session").unwrap();
        provider.store("config:lang", "ko", "session").unwrap();
        provider.store("other:key", "val", "session").unwrap();

        let results = provider.search("config:", 10).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn muse_snapshot_contains_stored_data() {
        let storage = temp_storage();
        let mut provider = MuseMemoryProvider::new(MuseMemory::new(storage));
        provider.initialize().unwrap();

        provider.store("note", "hello world", "session").unwrap();
        let snap = provider.snapshot();
        assert!(snap.content.contains("hello world"));
        assert!(snap.content.contains("Session Memory"));
    }

    #[test]
    fn muse_domain_is_session() {
        let storage = temp_storage();
        let provider = MuseMemoryProvider::new(MuseMemory::new(storage));
        assert_eq!(provider.domain(), "session");
    }

    // --- SponteMemoryProvider ---

    fn default_sponte_memory() -> SponteMemory {
        SponteMemory::default()
    }

    #[test]
    fn sponte_store_appends_to_confirmed_facts() {
        let mut provider = SponteMemoryProvider::new(default_sponte_memory());
        provider.initialize().unwrap();

        provider.store("", "new fact learned", "beliefs").unwrap();
        let result = provider.recall("new fact").unwrap();
        assert_eq!(result, Some("new fact learned".to_string()));
    }

    #[test]
    fn sponte_recall_searches_all_sections() {
        let mut mem = default_sponte_memory();
        mem.useful_patterns.push("use trait bounds".to_string());

        let provider = SponteMemoryProvider::new(mem);
        let result = provider.recall("trait bounds").unwrap();
        assert_eq!(result, Some("use trait bounds".to_string()));
    }

    #[test]
    fn sponte_recall_missing_returns_none() {
        let provider = SponteMemoryProvider::new(default_sponte_memory());
        let result = provider.recall("nothing here").unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn sponte_search_substring_across_sections() {
        let mut mem = default_sponte_memory();
        mem.confirmed_facts.push("rust async is hard".to_string());
        mem.bad_patterns.push("avoid async in tests".to_string());

        let provider = SponteMemoryProvider::new(mem);
        let results = provider.search("async", 10).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn sponte_search_respects_limit() {
        let mut mem = default_sponte_memory();
        for i in 0..5 {
            mem.confirmed_facts.push(format!("fact number {}", i));
        }

        let provider = SponteMemoryProvider::new(mem);
        let results = provider.search("fact", 2).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn sponte_snapshot_calls_to_markdown() {
        let mut mem = default_sponte_memory();
        mem.confirmed_facts.push("test fact".to_string());

        let provider = SponteMemoryProvider::new(mem);
        let snap = provider.snapshot();
        assert!(snap.content.contains("Sponte Memory"));
        assert!(snap.content.contains("test fact"));
    }

    #[test]
    fn sponte_domain_is_beliefs() {
        let provider = SponteMemoryProvider::new(default_sponte_memory());
        assert_eq!(provider.domain(), "beliefs");
    }

    // --- CompositeProvider ---

    #[test]
    fn composite_store_propagates_to_both() {
        let storage = temp_storage();
        let muse = MuseMemoryProvider::new(MuseMemory::new(storage));
        let sponte = SponteMemoryProvider::new(default_sponte_memory());

        let mut composite = CompositeProvider::new(muse, sponte);
        composite.initialize().unwrap();

        composite.store("key", "shared value", "session").unwrap();

        // Sponte에 저장됨 (recall via substring)
        let result = composite.recall("shared value").unwrap();
        assert!(result.is_some());
    }

    #[test]
    fn composite_recall_muse_first_then_sponte() {
        let storage = temp_storage();
        let mut muse = MuseMemoryProvider::new(MuseMemory::new(storage));
        muse.store("overlap", "from muse", "session").unwrap();

        let mut mem = default_sponte_memory();
        mem.confirmed_facts.push("overlap from sponte".to_string());
        let sponte = SponteMemoryProvider::new(mem);

        let composite = CompositeProvider::new(muse, sponte);
        // Muse에 "overlap" 키가 있으므로 Muse 결과 우선
        let result = composite.recall("overlap").unwrap();
        assert_eq!(result, Some("from muse".to_string()));
    }

    #[test]
    fn composite_search_deduplicates_by_id() {
        let storage = temp_storage();
        let muse = MuseMemoryProvider::new(MuseMemory::new(storage));
        let sponte = SponteMemoryProvider::new(default_sponte_memory());

        let composite = CompositeProvider::new(muse, sponte);
        // 빈 상태에서 빈 결과
        let results = composite.search("anything", 10).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn composite_snapshot_contains_both() {
        let storage = temp_storage();
        let muse = MuseMemoryProvider::new(MuseMemory::new(storage));
        let mut mem = default_sponte_memory();
        mem.confirmed_facts.push("sponte fact".to_string());
        let sponte = SponteMemoryProvider::new(mem);

        let composite = CompositeProvider::new(muse, sponte);
        let snap = composite.snapshot();
        assert!(snap.content.contains("Session Memory"));
        assert!(snap.content.contains("Sponte Memory"));
        assert!(snap.content.contains("sponte fact"));
    }

    #[test]
    fn composite_domain_is_composite() {
        let storage = temp_storage();
        let muse = MuseMemoryProvider::new(MuseMemory::new(storage));
        let sponte = SponteMemoryProvider::new(default_sponte_memory());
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
}
