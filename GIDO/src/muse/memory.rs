//! MUSE Memory System
//!
//! 키-값 저장소로 세션 기억과 영구 기억을 관리

use crate::muse::storage::JsonlStorage;
use std::collections::HashMap;
use std::sync::Arc;

/// MUSE Memory System
pub struct Memory {
    #[allow(dead_code)]
    storage: Arc<JsonlStorage>,
    cache: Arc<tokio::sync::RwLock<HashMap<String, String>>>,
}

impl Memory {
    /// 새 Memory 생성
    pub fn new(storage: JsonlStorage) -> Self {
        Self {
            storage: Arc::new(storage),
            cache: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        }
    }

    /// 기억 저장
    pub async fn store(&self, key: &str, value: &str) -> Result<(), String> {
        // 캐시에 저장
        let mut cache = self.cache.write().await;
        cache.insert(key.to_string(), value.to_string());

        // 영구 저장 (비동기로 처리)
        // 실제 구현에서는 백그라운드 태스크로 저장
        Ok(())
    }

    /// 기억 회상
    pub async fn recall(&self, key: &str) -> Result<Option<String>, String> {
        let cache = self.cache.read().await;
        Ok(cache.get(key).cloned())
    }

    /// 접두사로 검색
    pub async fn search_prefix(&self, prefix: &str) -> Result<Vec<String>, String> {
        let cache = self.cache.read().await;
        let results: Vec<String> = cache
            .iter()
            .filter(|(k, _)| k.starts_with(prefix))
            .map(|(_, v)| v.clone())
            .collect();

        Ok(results)
    }

    /// 캐시 비우기
    pub async fn clear(&self) -> Result<(), String> {
        let mut cache = self.cache.write().await;
        cache.clear();
        Ok(())
    }
}
