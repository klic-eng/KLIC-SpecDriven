//! Hook Registry
//!
//! 등록된 훅을 중앙 관리하고 조회하는 레지스트리

use crate::hooks::types::Hook;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// 훅 레지스트리
pub struct HookRegistry {
    hooks: Arc<RwLock<HashMap<String, Hook>>>,
}

impl HookRegistry {
    /// 새 레지스트리 생성
    pub fn new() -> Self {
        Self {
            hooks: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 훅 등록
    pub async fn register(&self, hook: Hook) -> Result<(), String> {
        let mut hooks = self.hooks.write().await;
        if hooks.contains_key(&hook.id) {
            return Err(format!("Hook {} already exists", hook.id));
        }
        hooks.insert(hook.id.clone(), hook);
        Ok(())
    }

    /// 훅 조회
    pub async fn get(&self, id: &str) -> Result<Hook, String> {
        let hooks = self.hooks.read().await;
        hooks.get(id)
            .cloned()
            .ok_or_else(|| format!("Hook {} not found", id))
    }

    /// 전체 훅 목록
    pub async fn list(&self) -> Vec<Hook> {
        let hooks = self.hooks.read().await;
        hooks.values().cloned().collect()
    }

    /// 훅 개수 반환 (async)
    pub async fn count_async(&self) -> usize {
        let hooks = self.hooks.read().await;
        hooks.len()
    }
}

impl Default for HookRegistry {
    fn default() -> Self {
        Self::new()
    }
}
