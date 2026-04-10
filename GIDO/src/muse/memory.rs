//! MUSE Memory System
//!
//! 키-값 저장소로 세션 기억과 영구 기억을 관리

use crate::muse::memvid_store::MuseStore;
use crate::muse::scopes::ScopeRegistry;
use std::collections::HashMap;
use std::sync::Arc;

/// MUSE Memory System
pub struct Memory {
    #[allow(dead_code)]
    store: Arc<MuseStore>,
    cache: Arc<tokio::sync::RwLock<HashMap<String, String>>>,
}

impl Memory {
    /// 새 Memory 생성
    pub fn new(store: MuseStore) -> Self {
        Self {
            store: Arc::new(store),
            cache: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        }
    }

    /// 기억 저장
    pub async fn store(&self, key: &str, value: &str) -> Result<(), String> {
        // 캐시에 저장
        let mut cache = self.cache.write().await;
        cache.insert(key.to_string(), value.to_string());
        drop(cache);

        // 영구 저장 (memvid)
        let uri = format!("{}{}", ScopeRegistry::MUSE_SESSION, key);
        self.store
            .put_and_commit(&uri, key, value.as_bytes(), vec![])
            .await?;
        Ok(())
    }

    /// 기억 회상
    pub async fn recall(&self, key: &str) -> Result<Option<String>, String> {
        // 캐시 먼저 확인
        {
            let cache = self.cache.read().await;
            if let Some(val) = cache.get(key) {
                return Ok(Some(val.clone()));
            }
        }

        // 캐시에 없으면 memvid에서 조회
        let uri = format!("{}{}", ScopeRegistry::MUSE_SESSION, key);
        match self.store.get_frame_by_uri(&uri).await {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes).to_string();
                // 캐시에도 저장
                let mut cache = self.cache.write().await;
                cache.insert(key.to_string(), text.clone());
                Ok(Some(text))
            }
            Err(_) => Ok(None),
        }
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
