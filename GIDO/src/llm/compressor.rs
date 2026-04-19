//! # Prompt Compressor
//!
//! Reduces prompt size by summarizing via local model before cloud LLM call.
//! Inspired by T2 (prompt compression) from Local-Splitter (arXiv:2604.12301).

use super::custom::CustomClient;

/// Minimum token threshold — prompts below this are not compressed.
const MIN_COMPRESS_THRESHOLD: usize = 2000;

/// Compress a prompt using a local model if it exceeds the token budget.
///
/// Returns the original prompt unchanged if:
/// - It fits within `max_tokens`
/// - The local model call fails (graceful degradation)
pub fn compress_if_needed(
    local: &CustomClient,
    original: &str,
    max_tokens: usize,
) -> String {
    let current_tokens = estimate_tokens(original);
    if current_tokens <= max_tokens {
        return original.to_string();
    }
    if current_tokens < MIN_COMPRESS_THRESHOLD {
        return original.to_string();
    }

    let target_tokens = max_tokens * 3 / 4; // Aim for 75% of budget
    let target_chars = target_tokens * 4;

    let compress_prompt = format!(
        "Compress the following context to approximately {} characters (roughly {} tokens). \
         Preserve all key facts, constraints, requirements, and technical details. \
         Remove boilerplate, repetitions, and verbose explanations. \
         Output ONLY the compressed text, nothing else.\n\n---\n{}",
        target_chars, target_tokens, original
    );

    match local.send_message(&compress_prompt) {
        Ok(compressed) => {
            let compressed_tokens = estimate_tokens(&compressed);
            if compressed_tokens < current_tokens {
                eprintln!(
                    "    Compressed prompt: {} → {} tokens",
                    current_tokens, compressed_tokens
                );
                compressed
            } else {
                // Compression didn't help, use original
                original.to_string()
            }
        }
        Err(_) => {
            // Graceful degradation: use original if compression fails
            original.to_string()
        }
    }
}

/// Estimate token count from text length.
/// Delegates to router::estimate_tokens (chars/2, better for CJK).
pub use super::router::estimate_tokens;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_short_prompt_not_compressed() {
        // Prompts under threshold should not be compressed
        // (We can't test actual compression without a running local model)
        let short = "This is a short prompt";
        assert!(estimate_tokens(short) < MIN_COMPRESS_THRESHOLD);
    }

    #[test]
    fn test_estimate_tokens() {
        assert_eq!(estimate_tokens(""), 0);
        // Now uses chars/2 from router (better for CJK)
        assert_eq!(estimate_tokens("hello world"), 5); // 11 chars / 2 = 5
        assert_eq!(estimate_tokens(&"a".repeat(8000)), 4000); // 8000 chars / 2
    }

    #[test]
    fn test_min_compress_threshold() {
        assert_eq!(MIN_COMPRESS_THRESHOLD, 2000);
    }
}
