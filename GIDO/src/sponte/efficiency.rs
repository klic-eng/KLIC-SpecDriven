use regex::Regex;
use std::sync::LazyLock;

use super::mem::Memory;

static ROUND_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[R(\d+)\]").unwrap());

/// Measures coverage of available knowledge: what fraction of mem.md [RN] tags
/// are referenced in hypothesis text. Penalizes for not citing available evidence.
/// Returns 1.0 if mem has no tags (can't penalize for empty memory).
pub fn reasoning_quality(hypothesis_text: &str, mem: &Memory) -> f64 {
    let available_tags = mem.all_round_tags();
    if available_tags.is_empty() {
        return 1.0;
    }

    let re = &*ROUND_TAG_RE;
    let referenced: std::collections::HashSet<u32> = re
        .captures_iter(hypothesis_text)
        .filter_map(|cap| cap[1].parse().ok())
        .collect();

    if referenced.is_empty() {
        return 0.0;
    }

    let matched = referenced.intersection(&available_tags).count();
    matched as f64 / available_tags.len() as f64
}

/// Count recent experiment descriptions that contain substrings from bad_patterns.
/// Extracts keywords (4+ char words, skipping [RN] tags) and checks if any appear
/// in the description. Each description is counted at most once.
pub fn wasted_attempts(recent_descriptions: &[String], bad_patterns: &[String]) -> u32 {
    let mut count = 0u32;
    for desc in recent_descriptions {
        for pattern in bad_patterns {
            // Extract keywords (first 4+ char words) from bad pattern
            let keywords: Vec<&str> = pattern
                .split_whitespace()
                .filter(|w| w.len() >= 4)
                .filter(|w| !w.starts_with('[')) // skip [RN] tags
                .take(3)
                .collect();

            let matches = keywords.iter().any(|kw| desc.contains(kw));
            if matches {
                count += 1;
                break; // count each description once
            }
        }
    }
    count
}

/// Count entries in mem.md tagged with specific round number.
pub fn belief_changes(mem: &Memory, round: u32) -> u32 {
    mem.count_updates_in_round(round)
}
