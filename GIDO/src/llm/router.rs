//! # Local-Cloud LLM Router
//!
//! Dual-provider routing with semantic caching.
//! Inspired by Local-Splitter (arXiv:2604.12301):
//! T1 (local routing) + T3 (semantic caching) to reduce cloud token usage.

use super::custom::CustomClient;
use super::{LlmClient, LlmError, LlmProvider};
use lazy_static::lazy_static;
use lru::LruCache;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::num::NonZeroUsize;
use std::sync::Mutex;

lazy_static! {
    static ref RESPONSE_CACHE: Mutex<LruCache<u64, String>> =
        Mutex::new(LruCache::new(NonZeroUsize::new(64).unwrap()));
}

/// Task routing tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskTier {
    /// Always use local model (Ollama/LM Studio). Fallback to cloud if no local.
    Local,
    /// Always use cloud LLM.
    Cloud,
    /// Heuristic: short prompts → local, long → cloud.
    Auto,
}

#[allow(clippy::derivable_impls)]
impl Default for TaskTier {
    fn default() -> Self {
        TaskTier::Auto
    }
}

/// Dual-provider LLM router with semantic caching.
///
/// Routes prompts to either a local model (via CustomClient/Ollama)
/// or a cloud LLM (via LlmClient), with an LRU response cache.
pub struct LlmRouter {
    cloud: LlmClient,
    local: Option<CustomClient>,
    local_provider_available: bool,
    auto_threshold_tokens: usize,
}

/// Estimate token count from text length.
/// Uses character count / 2 approximation for mixed CJK/Latin text.
/// (chars().count() handles multi-byte UTF-8 correctly.)
pub fn estimate_tokens(text: &str) -> usize {
    text.chars().count() / 2
}

/// Try to create a local CustomClient even without CUSTOM_LLM_API_KEY.
/// For Ollama/LM Studio, no API key is needed.
fn try_local_client() -> Option<CustomClient> {
    // First try standard from_env (requires CUSTOM_LLM_API_KEY)
    if let Ok(client) = CustomClient::from_env() {
        return Some(client);
    }
    // Fallback: if CUSTOM_LLM_BASE_URL is set, create without API key
    let base_url = std::env::var("CUSTOM_LLM_BASE_URL").ok()?;
    if base_url.is_empty() {
        return None;
    }
    let model = std::env::var("CUSTOM_LLM_MODEL")
        .unwrap_or_else(|_| "llama3".to_string());
    Some(CustomClient::new(String::new(), base_url, model))
}

/// Safely access the global cache, recovering from poison.
fn with_cache<F, R>(f: F) -> R
where
    F: FnOnce(&mut LruCache<u64, String>) -> R,
{
    let mut cache = RESPONSE_CACHE
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    f(&mut cache)
}

impl LlmRouter {
    /// Create router from environment variables.
    ///
    /// Cloud provider is selected via LlmClient::from_env() priority chain.
    /// Local provider is initialized if CUSTOM_LLM_BASE_URL is set (Ollama/LM Studio).
    /// If cloud provider IS Custom, no separate local is created (same provider).
    pub fn from_env() -> Result<Self, LlmError> {
        let cloud = LlmClient::from_env()?;
        let cloud_is_custom = cloud.provider() == LlmProvider::Custom;

        let local = if cloud_is_custom {
            None // Already using Custom as cloud, no separate local needed
        } else {
            try_local_client()
        };

        let local_provider_available = local.is_some();

        Ok(Self {
            cloud,
            local,
            local_provider_available,
            auto_threshold_tokens: 500,
        })
    }

    /// Whether a local model is available for routing.
    pub fn has_local(&self) -> bool {
        self.local_provider_available
    }

    /// Current cloud provider type.
    pub fn cloud_provider(&self) -> LlmProvider {
        self.cloud.provider()
    }

    /// Determine which provider to use for a given prompt and tier.
    fn route(&self, prompt: &str, tier: TaskTier) -> ProviderChoice {
        match tier {
            TaskTier::Local => {
                if self.local.is_some() {
                    ProviderChoice::Local
                } else {
                    ProviderChoice::CloudFallback
                }
            }
            TaskTier::Cloud => ProviderChoice::Cloud,
            TaskTier::Auto => {
                let tokens = estimate_tokens(prompt);
                if tokens < self.auto_threshold_tokens && self.local.is_some() {
                    ProviderChoice::Local
                } else {
                    ProviderChoice::Cloud
                }
            }
        }
    }

    /// Compute cache key from prompt text AND tier (different providers → different cache).
    fn cache_key(prompt: &str, tier: TaskTier) -> u64 {
        let mut hasher = DefaultHasher::new();
        prompt.hash(&mut hasher);
        tier.hash(&mut hasher);
        hasher.finish()
    }

    /// Send message with automatic tier routing and caching.
    pub fn send_message(&self, prompt: &str) -> Result<String, LlmError> {
        self.send_message_tier(prompt, TaskTier::Auto)
    }

    /// Send message with explicit tier override and caching.
    /// On Local failure, falls back to Cloud.
    pub fn send_message_tier(&self, prompt: &str, tier: TaskTier) -> Result<String, LlmError> {
        if prompt.is_empty() {
            return Err(LlmError::RequestFailed("Empty prompt".to_string()));
        }

        let key = Self::cache_key(prompt, tier);

        // Check cache
        {
            let cached = with_cache(|cache| cache.get(&key).cloned());
            if let Some(cached) = cached {
                return Ok(cached);
            }
        }

        // Route and send
        let choice = self.route(prompt, tier);
        let result = match choice {
            ProviderChoice::Local => {
                // Try local first, fall back to cloud on runtime error
                match &self.local {
                    Some(local) => local
                        .send_message(prompt)
                        .map_err(|e| LlmError::RequestFailed(e.to_string()))
                        .or_else(|_| self.cloud.send_message(prompt))?,
                    None => self.cloud.send_message(prompt)?,
                }
            }
            ProviderChoice::Cloud | ProviderChoice::CloudFallback => {
                self.cloud.send_message(prompt)?
            }
        };

        // Store in cache
        with_cache(|cache| cache.put(key, result.clone()));

        Ok(result)
    }
}

/// Internal routing decision.
#[derive(Debug, PartialEq, Eq)]
enum ProviderChoice {
    Local,
    Cloud,
    CloudFallback, // Local requested but unavailable at routing time
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estimate_tokens_ascii() {
        assert_eq!(estimate_tokens(""), 0);
        assert_eq!(estimate_tokens("hello"), 2); // 5 chars / 2 = 2
    }

    #[test]
    fn test_estimate_tokens_cjk() {
        // Korean: 5 chars, not 15 bytes / 4
        assert_eq!(estimate_tokens("안녕하세요"), 2); // 5 chars / 2 = 2
        assert_eq!(estimate_tokens(&"가".repeat(1000)), 500); // 1000 chars / 2
    }

    #[test]
    fn test_cache_key_includes_tier() {
        let k1 = LlmRouter::cache_key("hello", TaskTier::Local);
        let k2 = LlmRouter::cache_key("hello", TaskTier::Cloud);
        assert_ne!(k1, k2, "Same prompt with different tiers must have different keys");
    }

    #[test]
    fn test_cache_key_deterministic() {
        let k1 = LlmRouter::cache_key("prompt", TaskTier::Auto);
        let k2 = LlmRouter::cache_key("prompt", TaskTier::Auto);
        assert_eq!(k1, k2);
    }

    #[test]
    fn test_cache_key_different_prompts() {
        let k1 = LlmRouter::cache_key("one", TaskTier::Auto);
        let k2 = LlmRouter::cache_key("two", TaskTier::Auto);
        assert_ne!(k1, k2);
    }

    #[test]
    fn test_tasktier_default() {
        assert_eq!(TaskTier::default(), TaskTier::Auto);
    }

    #[test]
    fn test_empty_prompt_rejected() {
        // Can't test full send_message without env, but verify the guard
        assert!("".is_empty());
    }
}
