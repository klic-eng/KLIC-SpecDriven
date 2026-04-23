//! API Cache Layer
//!
//! HTTP 응답 캐싱을 위한 메모리 내 캐시 구현

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::RwLock as TokioRwLock;

/// 캐시 항목
#[derive(Debug, Clone)]
struct CacheEntry<T> {
    data: T,
    created_at: Instant,
    ttl: Duration,
}

impl<T> CacheEntry<T> {
    fn new(data: T, ttl: Duration) -> Self {
        Self {
            data,
            created_at: Instant::now(),
            ttl,
        }
    }

    fn is_expired(&self) -> bool {
        self.created_at.elapsed() > self.ttl
    }
}

/// 인메모리 캐시
pub struct MemoryCache<T>
where
    T: Clone + Send + Sync + 'static,
{
    entries: Arc<TokioRwLock<HashMap<String, CacheEntry<T>>>>,
    default_ttl: Duration,
}

impl<T> MemoryCache<T>
where
    T: Clone + Send + Sync + 'static,
{
    pub fn new(default_ttl: Duration) -> Self {
        Self {
            entries: Arc::new(TokioRwLock::new(HashMap::new())),
            default_ttl,
        }
    }

    pub async fn get(&self, key: &str) -> Option<T> {
        let entries = self.entries.read().await;
        entries.get(key).and_then(|entry| {
            if entry.is_expired() {
                None
            } else {
                Some(entry.data.clone())
            }
        })
    }

    pub async fn set(&self, key: String, data: T, ttl: Option<Duration>) {
        let mut entries = self.entries.write().await;
        let ttl = ttl.unwrap_or(self.default_ttl);
        entries.insert(key, CacheEntry::new(data, ttl));
    }

    pub async fn invalidate(&self, key: &str) {
        let mut entries = self.entries.write().await;
        entries.remove(key);
    }

    pub async fn clear(&self) {
        let mut entries = self.entries.write().await;
        entries.clear();
    }

    /// 만료된 항목 정리
    pub async fn purge_expired(&self) {
        let mut entries = self.entries.write().await;
        entries.retain(|_, entry| !entry.is_expired());
    }
}

/// 서비스별 캐시
pub struct ApiCache {
    /// Service Status 캐시 (30초)
    pub service_status: MemoryCache<String>,

    /// Specs 목록 캐시 (60초)
    pub specs_list: MemoryCache<String>,

    /// 스펙 상세 캐시 (120초)
    pub spec_detail: MemoryCache<String>,

    /// 품질 분석 캐시 (300초 - 5분)
    pub quality_analysis: MemoryCache<String>,

    /// 품질 코드 스캔 캐시 (300초 - 5분)
    pub quality_code: MemoryCache<String>,

    /// 품질 트렌드 캼시 (600초 - 10분)
    pub quality_trends: MemoryCache<String>,

    /// 품질 게이트 캐시 (30초)
    pub quality_gate: MemoryCache<String>,

    /// 준수율 캐시 (120초)
    pub compliance: MemoryCache<String>,
}

impl ApiCache {
    pub fn new() -> Self {
        Self {
            service_status: MemoryCache::new(Duration::from_secs(30)),
            specs_list: MemoryCache::new(Duration::from_secs(60)),
            spec_detail: MemoryCache::new(Duration::from_secs(120)),
            quality_analysis: MemoryCache::new(Duration::from_secs(300)),
            quality_code: MemoryCache::new(Duration::from_secs(300)),
            quality_trends: MemoryCache::new(Duration::from_secs(600)),
            quality_gate: MemoryCache::new(Duration::from_secs(30)),
            compliance: MemoryCache::new(Duration::from_secs(120)),
        }
    }

    /// 전체 캐시 정리
    pub async fn purge_all(&self) {
        self.service_status.purge_expired().await;
        self.specs_list.purge_expired().await;
        self.spec_detail.purge_expired().await;
        self.quality_analysis.purge_expired().await;
        self.quality_code.purge_expired().await;
        self.quality_trends.purge_expired().await;
        self.compliance.purge_expired().await;
    }
}

impl Default for ApiCache {
    fn default() -> Self {
        Self::new()
    }
}

/// 캐시 미들웨어 추출기
pub async fn extract_cache_key(
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> String {
    // 쿼리 파라미터를 정렬된 문자열로 변환
    let mut pairs: Vec<String> = params.iter().map(|(k, v)| format!("{}={}", k, v)).collect();
    pairs.sort();
    pairs.join("&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_memory_cache() {
        let cache = MemoryCache::<String>::new(Duration::from_secs(1));

        // Set and get immediately
        cache
            .set("key1".to_string(), "value1".to_string(), None)
            .await;
        assert_eq!(cache.get("key1").await, Some("value1".to_string()));

        // Wait for expiration
        tokio::time::sleep(Duration::from_secs(2)).await;
        assert_eq!(cache.get("key1").await, None);
    }

    #[tokio::test]
    async fn test_cache_invalidation() {
        let cache = MemoryCache::<String>::new(Duration::from_secs(60));

        cache
            .set("key1".to_string(), "value1".to_string(), None)
            .await;
        assert_eq!(cache.get("key1").await, Some("value1".to_string()));

        cache.invalidate("key1").await;
        assert_eq!(cache.get("key1").await, None);
    }
}
