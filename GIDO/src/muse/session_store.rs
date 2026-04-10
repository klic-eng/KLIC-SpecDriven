//! Session Store — key-value cache backed by MUSE memvid
//!
//! 세션 범위의 키-값 저장소. 인메모리 캐시 + memvid 영속화.

use crate::muse::memvid_store::MuseStore;
use crate::muse::scopes::ScopeRegistry;
use std::collections::HashMap;
use std::sync::Arc;

/// Session-scoped key-value store with memvid persistence.
pub struct SessionStore {
    #[allow(dead_code)]
    store: Arc<MuseStore>,
    cache: Arc<tokio::sync::RwLock<HashMap<String, String>>>,
}

impl SessionStore {
    /// Create a new SessionStore
    pub fn new(store: MuseStore) -> Self {
        Self {
            store: Arc::new(store),
            cache: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        }
    }

    /// Store a key-value pair
    pub async fn store(&self, key: &str, value: &str) -> Result<(), String> {
        // Cache first
        let mut cache = self.cache.write().await;
        cache.insert(key.to_string(), value.to_string());
        drop(cache);

        // Persist to memvid
        let uri = format!("{}{}", ScopeRegistry::MUSE_SESSION, key);
        self.store
            .put_and_commit(&uri, key, value.as_bytes(), vec![])
            .await?;
        Ok(())
    }

    /// Recall a value by key
    pub async fn recall(&self, key: &str) -> Result<Option<String>, String> {
        // Check cache first
        {
            let cache = self.cache.read().await;
            if let Some(val) = cache.get(key) {
                return Ok(Some(val.clone()));
            }
        }

        // Fall through to memvid
        let uri = format!("{}{}", ScopeRegistry::MUSE_SESSION, key);
        match self.store.get_frame_by_uri(&uri).await {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes).to_string();
                let mut cache = self.cache.write().await;
                cache.insert(key.to_string(), text.clone());
                Ok(Some(text))
            }
            Err(_) => Ok(None),
        }
    }

    /// Search keys by prefix
    pub async fn search_prefix(&self, prefix: &str) -> Result<Vec<String>, String> {
        let cache = self.cache.read().await;
        let results: Vec<String> = cache
            .iter()
            .filter(|(k, _)| k.starts_with(prefix))
            .map(|(_, v)| v.clone())
            .collect();

        Ok(results)
    }

    /// Clear the in-memory cache
    pub async fn clear(&self) -> Result<(), String> {
        let mut cache = self.cache.write().await;
        cache.clear();
        Ok(())
    }
}
