//! Context Store
//!
//! 컨텍스트 항목 저장소와 검색

use super::layers::{ContextItem, ContextLayer, ContextQuery, ContextResult};
#[cfg(not(test))]
use crate::gido_paths;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

/// 컨텍스트 저장소
pub struct ContextStore {
    items: Arc<RwLock<Vec<ContextItem>>>,
    storage_path: PathBuf,
}

impl ContextStore {
    /// 새 저장소 생성
    pub fn new() -> Result<Self, String> {
        #[cfg(test)]
        let storage_path = {
            use std::time::{SystemTime, UNIX_EPOCH};
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|e| format!("Failed to get system time: {}", e))?
                .as_nanos();
            PathBuf::from(format!(
                "/tmp/gido_context_test_{}_{}.jsonl",
                std::process::id(),
                nanos
            ))
        };

        #[cfg(not(test))]
        let storage_path = {
            let muse_dir = gido_paths::muse_dir();
            muse_dir.join("context.jsonl")
        };

        // 저장소 로드
        let items = if storage_path.exists() {
            Self::load_from_disk(&storage_path)?
        } else {
            Vec::new()
        };

        Ok(Self {
            items: Arc::new(RwLock::new(items)),
            storage_path,
        })
    }

    /// 디스크에서 로드
    fn load_from_disk(path: &PathBuf) -> Result<Vec<ContextItem>, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read context storage: {}", e))?;

        let mut items = Vec::new();
        for line in content.lines() {
            if line.is_empty() {
                continue;
            }
            match serde_json::from_str::<ContextItem>(line) {
                Ok(item) => items.push(item),
                Err(e) => {
                    eprintln!("Failed to parse context item: {}", e);
                }
            }
        }

        Ok(items)
    }

    /// 디스크에 저장
    fn save_to_disk(&self) -> Result<(), String> {
        let items = self
            .items
            .read()
            .map_err(|e| format!("Failed to lock items: {}", e))?;

        let mut content = String::new();
        for item in items.iter() {
            match serde_json::to_string(item) {
                Ok(json) => content.push_str(&json),
                Err(e) => {
                    eprintln!("Failed to serialize context item: {}", e);
                }
            }
            content.push('\n');
        }

        // 부모 디렉토리 생성
        if let Some(parent) = self.storage_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create context dir: {}", e))?;
        }

        fs::write(&self.storage_path, content)
            .map_err(|e| format!("Failed to write context storage: {}", e))?;

        Ok(())
    }

    /// 항목 추가
    pub fn add(&self, item: ContextItem) -> Result<(), String> {
        let mut items = self
            .items
            .write()
            .map_err(|e| format!("Failed to lock items: {}", e))?;

        // 중복 체크
        if items.iter().any(|i| i.id == item.id) {
            return Err(format!("Context item with id {} already exists", item.id));
        }

        items.push(item);
        drop(items);

        self.save_to_disk()
    }

    /// 항목 업데이트
    pub fn update(&self, id: &str, mut item: ContextItem) -> Result<(), String> {
        let mut items = self
            .items
            .write()
            .map_err(|e| format!("Failed to lock items: {}", e))?;

        let pos = items
            .iter()
            .position(|i| i.id == id)
            .ok_or_else(|| format!("Context item with id {} not found", id))?;

        item.updated_at = chrono::Utc::now();
        items[pos] = item;
        drop(items);

        self.save_to_disk()
    }

    /// 항목 삭제
    pub fn remove(&self, id: &str) -> Result<(), String> {
        let mut items = self
            .items
            .write()
            .map_err(|e| format!("Failed to lock items: {}", e))?;

        let pos = items
            .iter()
            .position(|i| i.id == id)
            .ok_or_else(|| format!("Context item with id {} not found", id))?;

        items.remove(pos);
        drop(items);

        self.save_to_disk()
    }

    /// ID로 조회
    pub fn get(&self, id: &str) -> Option<ContextItem> {
        if let Ok(items) = self.items.read() {
            items.iter().find(|i| i.id == id).cloned()
        } else {
            None
        }
    }

    /// 레이어로 조회
    pub fn get_by_layer(&self, layer: ContextLayer) -> Vec<ContextItem> {
        if let Ok(items) = self.items.read() {
            items.iter().filter(|i| i.layer == layer).cloned().collect()
        } else {
            Vec::new()
        }
    }

    /// 모든 항목 조회
    pub fn list(&self) -> Vec<ContextItem> {
        if let Ok(items) = self.items.read() {
            items.clone()
        } else {
            Vec::new()
        }
    }

    /// 항목 수
    pub fn count(&self) -> usize {
        if let Ok(items) = self.items.read() {
            items.len()
        } else {
            0
        }
    }

    /// 컨텍스트 검색
    pub fn search(&self, query: &ContextQuery) -> ContextResult {
        let items = if let Ok(read_guard) = self.items.read() {
            read_guard.clone()
        } else {
            Vec::new()
        };

        // 1. 레이어 필터링
        let filtered: Vec<&ContextItem> = if query.layers.is_empty() {
            items.iter().collect()
        } else {
            items
                .iter()
                .filter(|i| query.layers.contains(&i.layer))
                .collect()
        };

        // 2. 신뢰도 필터링
        let filtered: Vec<&ContextItem> = filtered
            .into_iter()
            .filter(|i| i.metadata.confidence >= query.min_confidence)
            .collect();

        // 3. 관련성 점수 계산 및 정렬
        let mut scored: Vec<(f64, &ContextItem)> = filtered
            .iter()
            .map(|item| {
                let score = item.relevance_score(&query.query);
                // 레이어 우선순위 가중치
                let layer_weight = 1.0 + (6.0 - item.layer.priority() as f64) * 0.1;
                (score * layer_weight, *item)
            })
            .collect();

        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        // 4. 토큰 제한 적용
        let mut total_tokens = 0;
        let mut result_items = Vec::new();
        let mut truncated = false;

        for (_, item) in scored {
            let item_tokens = item.token_estimate();

            if total_tokens + item_tokens <= query.max_tokens {
                total_tokens += item_tokens;
                result_items.push(item.clone());

                if result_items.len() >= query.max_results {
                    break;
                }
            } else {
                truncated = true;
                break;
            }
        }

        // 사용된 레이어 추적
        let layers_used: Vec<ContextLayer> = result_items
            .iter()
            .map(|i| i.layer)
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();

        ContextResult {
            items: result_items,
            total_tokens,
            layers_used,
            truncated,
        }
    }

    /// 저장소 경로 반환
    pub fn storage_path(&self) -> &PathBuf {
        &self.storage_path
    }

    /// 비우기
    pub fn clear(&self) -> Result<(), String> {
        let mut items = self
            .items
            .write()
            .map_err(|e| format!("Failed to lock items: {}", e))?;

        items.clear();
        drop(items);

        self.save_to_disk()
    }
}

impl Default for ContextStore {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| Self {
            items: Arc::new(RwLock::new(Vec::new())),
            storage_path: PathBuf::from("/tmp/gido_context.jsonl"),
        })
    }
}

/// 컨텍스트 검색 트레이트
pub trait ContextSearch {
    /// 컨텍스트 검색
    fn search_context(&self, query: &ContextQuery) -> ContextResult;
}

impl ContextSearch for ContextStore {
    fn search_context(&self, query: &ContextQuery) -> ContextResult {
        self.search(query)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_store_creation() {
        let store = ContextStore::new().unwrap();
        assert_eq!(store.count(), 0);
    }

    #[test]
    fn test_context_store_add() {
        let store = ContextStore::new().unwrap();

        let item = ContextItem::new(
            "test-001".to_string(),
            ContextLayer::ProjectRules,
            "Test content".to_string(),
            PathBuf::from("/test"),
        );

        store.add(item).unwrap();
        assert_eq!(store.count(), 1);
    }

    #[test]
    fn test_context_store_get() {
        let store = ContextStore::new().unwrap();

        let item = ContextItem::new(
            "test-get".to_string(),
            ContextLayer::ProjectRules,
            "Content".to_string(),
            PathBuf::new(),
        );

        store.add(item).unwrap();

        let retrieved = store.get("test-get");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().id, "test-get");
    }

    #[test]
    fn test_context_store_remove() {
        let store = ContextStore::new().unwrap();

        let item = ContextItem::new(
            "test-remove".to_string(),
            ContextLayer::ProjectRules,
            "Content".to_string(),
            PathBuf::new(),
        );

        store.add(item.clone()).unwrap();
        assert_eq!(store.count(), 1);

        store.remove("test-remove").unwrap();
        assert_eq!(store.count(), 0);
    }

    #[test]
    fn test_context_store_search() {
        let store = ContextStore::new().unwrap();

        store
            .add(ContextItem::new(
                "rust-001".to_string(),
                ContextLayer::CodePatterns,
                "Rust programming patterns".to_string(),
                PathBuf::from("/rust"),
            ))
            .unwrap();

        store
            .add(ContextItem::new(
                "rules-001".to_string(),
                ContextLayer::ProjectRules,
                "CLAUDE.md rules".to_string(),
                PathBuf::from("/rules"),
            ))
            .unwrap();

        let query = ContextQuery::new("Rust").with_layers(vec![ContextLayer::CodePatterns]);

        let result = store.search(&query);
        assert_eq!(result.len(), 1);
        assert_eq!(result.items[0].id, "rust-001");
    }

    #[test]
    fn test_context_store_clear() {
        let store = ContextStore::new().unwrap();

        store
            .add(ContextItem::new(
                "test".to_string(),
                ContextLayer::FileStructure,
                "Content".to_string(),
                PathBuf::new(),
            ))
            .unwrap();

        store.clear().unwrap();
        assert_eq!(store.count(), 0);
    }
}
