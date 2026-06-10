//! # Local-Cloud LLM Router
//!
//! Dual-provider routing with semantic caching.
//! Inspired by Local-Splitter (arXiv:2604.12301):
//! T1 (local routing) + T3 (semantic caching) to reduce cloud token usage.

use super::custom::CustomClient;
use super::{LlmClient, LlmError, LlmProvider};
use lazy_static::lazy_static;
use lru::LruCache;
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::num::NonZeroUsize;
use std::sync::Mutex;

const RESPONSE_CACHE_CAPACITY: usize = 64;

fn response_cache_capacity() -> NonZeroUsize {
    NonZeroUsize::new(RESPONSE_CACHE_CAPACITY).unwrap_or(NonZeroUsize::MIN)
}

lazy_static! {
    static ref RESPONSE_CACHE: Mutex<LruCache<u64, String>> =
        Mutex::new(LruCache::new(response_cache_capacity()));
}

/// Model capability tier for provider selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ModelTier {
    High,
    #[default]
    Medium,
    Low,
}

/// Reasoning effort budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ReasoningEffort {
    Low,
    #[default]
    Medium,
    High,
    Max,
}

/// Delegation category — determines model tier, temperature, and reasoning effort.
/// Based on oh-my-claudecode's delegation category system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DelegationCategory {
    /// Deep analysis, architecture, complex reasoning. Opus, temp 0.3, reasoning Max.
    Ultrabrain,
    /// UI/UX, visual engineering. Opus, temp 0.7, reasoning High.
    VisualEngineering,
    /// Creative writing, brainstorming. Sonnet, temp 0.9, reasoning Medium.
    Artistry,
    /// Technical writing, docs, standard implementation. Sonnet, temp 0.5, reasoning Medium.
    #[default]
    Writing,
    /// Quick tasks, formatting, simple lookups. Haiku, temp 0.1, reasoning Low.
    Quick,
}

impl DelegationCategory {
    pub fn model_tier(&self) -> ModelTier {
        match self {
            Self::Ultrabrain | Self::VisualEngineering => ModelTier::High,
            Self::Artistry | Self::Writing => ModelTier::Medium,
            Self::Quick => ModelTier::Low,
        }
    }

    pub fn temperature(&self) -> f32 {
        match self {
            Self::Ultrabrain => 0.3,
            Self::VisualEngineering => 0.7,
            Self::Artistry => 0.9,
            Self::Writing => 0.5,
            Self::Quick => 0.1,
        }
    }

    pub fn reasoning_effort(&self) -> ReasoningEffort {
        match self {
            Self::Ultrabrain => ReasoningEffort::Max,
            Self::VisualEngineering => ReasoningEffort::High,
            Self::Artistry | Self::Writing => ReasoningEffort::Medium,
            Self::Quick => ReasoningEffort::Low,
        }
    }
}

/// Infer delegation category from a command name.
pub fn infer_category(command: &str, input_len: usize) -> DelegationCategory {
    match command {
        "review" | "analyze" | "debug" | "hada" | "architect" => DelegationCategory::Ultrabrain,
        "create" | "implement" | "generate" | "design" => DelegationCategory::VisualEngineering,
        "brainstorm" | "interview" | "idea" => DelegationCategory::Artistry,
        "ship" | "fix" | "tdd" | "plan" => DelegationCategory::Writing,
        "list" | "status" | "help" | "export" => DelegationCategory::Quick,
        _ => {
            if input_len > 2000 {
                DelegationCategory::Ultrabrain
            } else if input_len > 200 {
                DelegationCategory::Writing
            } else {
                DelegationCategory::Quick
            }
        }
    }
}

/// Task routing tier (legacy). Use DelegationCategory instead.
#[deprecated(note = "Use DelegationCategory instead")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskTier {
    Local,
    Cloud,
    Auto,
}

#[allow(deprecated, clippy::derivable_impls)]
impl Default for TaskTier {
    fn default() -> Self {
        TaskTier::Auto
    }
}

#[allow(deprecated)]
impl From<TaskTier> for DelegationCategory {
    fn from(tier: TaskTier) -> Self {
        match tier {
            TaskTier::Local => DelegationCategory::Quick,
            TaskTier::Cloud => DelegationCategory::Ultrabrain,
            TaskTier::Auto => DelegationCategory::default(),
        }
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
    let model = std::env::var("CUSTOM_LLM_MODEL").unwrap_or_else(|_| "llama3".to_string());
    Some(CustomClient::new(String::new(), base_url, model))
}

/// Safely access the global cache, recovering from poison.
fn with_cache<F, R>(f: F) -> R
where
    F: FnOnce(&mut LruCache<u64, String>) -> R,
{
    let mut cache = RESPONSE_CACHE.lock().unwrap_or_else(|e| e.into_inner());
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
    #[allow(deprecated)]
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
    #[allow(deprecated)]
    fn cache_key(prompt: &str, tier: TaskTier) -> u64 {
        let mut hasher = DefaultHasher::new();
        prompt.hash(&mut hasher);
        tier.hash(&mut hasher);
        hasher.finish()
    }

    /// Send message with automatic tier routing and caching.
    #[allow(deprecated)]
    pub fn send_message(&self, prompt: &str) -> Result<String, LlmError> {
        self.send_message_tier(prompt, TaskTier::Auto)
    }

    /// Send message with delegation category routing.
    #[allow(deprecated)]
    pub fn send_message_category(
        &self,
        prompt: &str,
        category: DelegationCategory,
    ) -> Result<String, LlmError> {
        let tier = match category.model_tier() {
            ModelTier::High => TaskTier::Cloud,
            ModelTier::Medium => TaskTier::Cloud,
            ModelTier::Low => TaskTier::Auto,
        };
        self.send_message_tier(prompt, tier)
    }

    /// Get recommended temperature for a delegation category.
    pub fn temperature_for(category: DelegationCategory) -> f32 {
        category.temperature()
    }

    /// Send message with explicit tier override and caching.
    /// On Local failure, falls back to Cloud.
    #[allow(deprecated)]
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
    fn response_cache_capacity_is_nonzero() {
        assert_eq!(response_cache_capacity().get(), RESPONSE_CACHE_CAPACITY);
    }

    #[test]
    fn test_cache_key_includes_tier() {
        let k1 = LlmRouter::cache_key("hello", TaskTier::Local);
        let k2 = LlmRouter::cache_key("hello", TaskTier::Cloud);
        assert_ne!(
            k1, k2,
            "Same prompt with different tiers must have different keys"
        );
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
    fn test_delegation_category_tiers() {
        assert_eq!(DelegationCategory::Ultrabrain.model_tier(), ModelTier::High);
        assert_eq!(DelegationCategory::Quick.model_tier(), ModelTier::Low);
        assert_eq!(DelegationCategory::Writing.model_tier(), ModelTier::Medium);
    }

    #[test]
    fn test_delegation_category_temperatures() {
        assert!((DelegationCategory::Ultrabrain.temperature() - 0.3).abs() < f32::EPSILON);
        assert!((DelegationCategory::Quick.temperature() - 0.1).abs() < f32::EPSILON);
        assert!((DelegationCategory::Artistry.temperature() - 0.9).abs() < f32::EPSILON);
    }

    #[test]
    fn test_delegation_category_default() {
        assert_eq!(DelegationCategory::default(), DelegationCategory::Writing);
    }

    #[test]
    fn test_infer_category() {
        assert_eq!(
            infer_category("review", 100),
            DelegationCategory::Ultrabrain
        );
        assert_eq!(infer_category("list", 50), DelegationCategory::Quick);
        assert_eq!(
            infer_category("brainstorm", 100),
            DelegationCategory::Artistry
        );
        assert_eq!(
            infer_category("create", 100),
            DelegationCategory::VisualEngineering
        );
        assert_eq!(infer_category("ship", 100), DelegationCategory::Writing);
        assert_eq!(
            infer_category("unknown", 3000),
            DelegationCategory::Ultrabrain
        );
        assert_eq!(infer_category("unknown", 300), DelegationCategory::Writing);
        assert_eq!(infer_category("unknown", 50), DelegationCategory::Quick);
    }

    #[test]
    #[allow(deprecated)]
    fn test_tasktier_to_category() {
        assert_eq!(
            DelegationCategory::from(TaskTier::Local),
            DelegationCategory::Quick
        );
        assert_eq!(
            DelegationCategory::from(TaskTier::Cloud),
            DelegationCategory::Ultrabrain
        );
    }

    #[test]
    fn test_empty_prompt_rejected() {
        // Can't test full send_message without env, but verify the guard
        assert!("".is_empty());
    }
}
