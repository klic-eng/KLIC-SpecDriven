//! # Intermediate Verification Checkpoints
//!
//! Catches bad experiments early, before expensive Corpus/Metric execution.
//! Inspired by SpecTune (arXiv:2604.11770):
//! Intermediate behavioral signals for precise fault localization.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::LazyLock;

use super::mem::Memory;

/// Result of a checkpoint verification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckpointResult {
    pub passed: bool,
    pub name: String,
    pub message: String,
}

impl CheckpointResult {
    fn pass(name: &str, message: &str) -> Self {
        Self {
            passed: true,
            name: name.to_string(),
            message: message.to_string(),
        }
    }

    fn fail(name: &str, message: &str) -> Self {
        Self {
            passed: false,
            name: name.to_string(),
            message: message.to_string(),
        }
    }
}

const COMPONENT_EN_PATTERN: &str = r"(?i)(?:modify|edit|change|update|fix)\s+\w+";
const COMPONENT_KR_PATTERN: &str = r"(?:수정|변경|개선|최적화|편집|추가|제거)";
const MODULE_PATTERN: &str = r"(?i)(?:module|function)\s+\w+";
const MEASURABLE_EN_PATTERN: &str = r"(?i)(?:reduce|decrease|lower|improve|increase|raise)\s+.*\d";
const MEASURABLE_KR_PATTERN: &str =
    r"(?:줄이|감소|증가|향상|개선|낮추|높이|줄여|줄인|낮춘|높인).*\d";
const BY_N_PATTERN: &str = r"(?i)by\s+\d+";
const PERCENT_PATTERN: &str = r"\d+\s*%";
const FROM_TO_PATTERN: &str = r"(?i)(?:from|to)\s+[\d.]+";
const KR_COUNT_PATTERN: &str = r"\d+\s*(개|건|개수|건수)";

// Pre-compiled regex patterns (fix: compile once, not per call)
static RE_COMPONENT_EN: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| compile_checkpoint_regex(COMPONENT_EN_PATTERN));
static RE_COMPONENT_KR: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| compile_checkpoint_regex(COMPONENT_KR_PATTERN));
static RE_MODULE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| compile_checkpoint_regex(MODULE_PATTERN));

static RE_MEASURABLE_EN: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| compile_checkpoint_regex(MEASURABLE_EN_PATTERN));
static RE_MEASURABLE_KR: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| compile_checkpoint_regex(MEASURABLE_KR_PATTERN));
static RE_BY_N: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| compile_checkpoint_regex(BY_N_PATTERN));
static RE_PERCENT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| compile_checkpoint_regex(PERCENT_PATTERN));
static RE_FROM_TO: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| compile_checkpoint_regex(FROM_TO_PATTERN));
static RE_KR_COUNT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| compile_checkpoint_regex(KR_COUNT_PATTERN));

fn compile_checkpoint_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

fn cached_is_match(cache: &'static LazyLock<Result<Regex, regex::Error>>, text: &str) -> bool {
    cache.as_ref().ok().is_some_and(|re| re.is_match(text))
}

/// Pre-Corpus checkpoint: validate hypothesis quality before implementation.
///
/// Checks:
/// 1. Hypothesis mentions at least one specific file or component
/// 2. Hypothesis states an expected metric change (direction/magnitude)
/// 3. Hypothesis is not a near-duplicate of a rejected hypothesis
pub fn checkpoint_pre_corpus(
    hypothesis: &str,
    _program_md: &str,
    mem: &Memory,
) -> CheckpointResult {
    let mut failures: Vec<String> = Vec::new();

    // Check 1: Specific file or component mentioned
    if !has_specific_target(hypothesis) {
        failures.push("No specific file or component mentioned in hypothesis".to_string());
    }

    // Check 2: Measurable claim about metric change
    if !has_measurable_claim(hypothesis) {
        failures.push(
            "No measurable metric change claimed (e.g., reduce/increase by N, 줄여서 N개)"
                .to_string(),
        );
    }

    // Check 3: Not a duplicate of a rejected hypothesis
    if is_rejected_duplicate(hypothesis, mem) {
        failures.push("Hypothesis appears similar to a previously rejected hypothesis".to_string());
    }

    if failures.is_empty() {
        CheckpointResult::pass(
            "pre_corpus",
            &format!(
                "Hypothesis targets: [{}]",
                extract_mentioned_files(hypothesis).join(", ")
            ),
        )
    } else {
        CheckpointResult::fail(
            "pre_corpus",
            &format!("Checkpoint failures: {}", failures.join("; ")),
        )
    }
}

/// Pre-Metric checkpoint: verify Corpus actually made changes before running metric.
///
/// Uses `git status --porcelain` (works with auto-committed changes and single-commit repos).
pub fn checkpoint_pre_metric(working_dir: &Path, _hypothesis: &str) -> CheckpointResult {
    // Use git status --porcelain to detect any changes (committed or not)
    // This works even with single-commit repos where HEAD~1 doesn't exist.
    let diff_output = std::process::Command::new("git")
        .args(["diff", "--stat", "HEAD~1"])
        .current_dir(working_dir)
        .output();

    let has_committed_changes = match diff_output {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            !stdout.trim().is_empty()
        }
        Err(_) => false, // HEAD~1 doesn't exist (single commit repo)
    };

    if has_committed_changes {
        return CheckpointResult::pass("pre_metric", "Committed changes detected");
    }

    // Fallback: check git status for any staged/uncommitted changes
    let status_output = std::process::Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(working_dir)
        .output();

    match status_output {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if stdout.trim().is_empty() {
                CheckpointResult::fail(
                    "pre_metric",
                    "No file changes detected after Corpus execution",
                )
            } else {
                CheckpointResult::pass("pre_metric", "Working directory changes detected")
            }
        }
        Err(e) => {
            CheckpointResult::fail("pre_metric", &format!("Failed to check git status: {}", e))
        }
    }
}

/// Check if hypothesis mentions a specific file or component.
fn has_specific_target(hypothesis: &str) -> bool {
    // File path patterns: file extensions
    let file_extensions = [
        ".rs", ".ts", ".tsx", ".js", ".jsx", ".py", ".toml", ".md", ".css", ".html", ".json",
        ".yaml", ".yml",
    ];
    for ext in &file_extensions {
        if hypothesis.contains(ext) {
            return true;
        }
    }

    // English module/component patterns
    if cached_is_match(&RE_COMPONENT_EN, hypothesis) || cached_is_match(&RE_MODULE, hypothesis) {
        return true;
    }

    // Korean verb + target patterns (e.g., "parser를 수정", "메모리를 최적화")
    if cached_is_match(&RE_COMPONENT_KR, hypothesis) {
        return true;
    }

    false
}

/// Check if hypothesis states a measurable metric change.
fn has_measurable_claim(hypothesis: &str) -> bool {
    // English patterns
    if cached_is_match(&RE_MEASURABLE_EN, hypothesis) {
        return true;
    }
    if cached_is_match(&RE_BY_N, hypothesis) || cached_is_match(&RE_PERCENT, hypothesis) {
        return true;
    }
    if cached_is_match(&RE_FROM_TO, hypothesis) {
        return true;
    }

    // Korean patterns (e.g., "15% 줄인다", "10개 감소", "0.8로 향상")
    if cached_is_match(&RE_MEASURABLE_KR, hypothesis) {
        return true;
    }
    if cached_is_match(&RE_KR_COUNT, hypothesis) {
        return true;
    }

    false
}

/// Check if hypothesis is similar to a rejected hypothesis in memory.
fn is_rejected_duplicate(hypothesis: &str, mem: &Memory) -> bool {
    let hypothesis_lower = hypothesis.to_lowercase();
    // Use char count, not byte count, for CJK correctness
    let hypothesis_words: Vec<&str> = hypothesis_lower
        .split_whitespace()
        .filter(|w| w.chars().count() > 2) // Char-based filter for CJK
        .collect();

    if hypothesis_words.is_empty() {
        return false;
    }

    for rejected in &mem.rejected_hypotheses {
        let rejected_lower = rejected.to_lowercase();
        let overlap = hypothesis_words
            .iter()
            .filter(|w| rejected_lower.contains(*w))
            .count();

        // If more than 70% of significant words overlap, consider it a duplicate
        let overlap_ratio = overlap as f64 / hypothesis_words.len() as f64;
        if overlap_ratio > 0.7 {
            return true;
        }
    }

    false
}

/// Extract file paths mentioned in hypothesis text.
fn extract_mentioned_files(hypothesis: &str) -> Vec<String> {
    let extensions = [
        ".rs", ".ts", ".tsx", ".js", ".jsx", ".py", ".toml", ".md", ".css", ".html", ".json",
        ".yaml", ".yml",
    ];

    hypothesis
        .split_whitespace()
        .filter(|word| extensions.iter().any(|ext| word.contains(ext)))
        .map(|s| {
            // Clean up surrounding punctuation (preserve _, -, ., /)
            s.trim_matches(|c: char| {
                !c.is_alphanumeric() && c != '.' && c != '/' && c != '-' && c != '_'
            })
            .to_string()
        })
        .filter(|s| !s.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_memory() -> Memory {
        Memory::default()
    }

    fn memory_with_rejections() -> Memory {
        let mut mem = Memory::default();
        mem.rejected_hypotheses.push(
            "Optimize the parser function in ast_parser.rs to reduce allocation overhead"
                .to_string(),
        );
        mem
    }

    #[test]
    fn compile_checkpoint_regex_reports_invalid_patterns() {
        let err = compile_checkpoint_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn test_pre_corpus_good_hypothesis() {
        let hypothesis = "Optimize parsing in src/parser.rs to reduce memory usage by 15%";
        let result = checkpoint_pre_corpus(hypothesis, "## goal", &empty_memory());
        assert!(result.passed, "Should pass: {}", result.message);
    }

    #[test]
    fn test_pre_corpus_korean_hypothesis() {
        let hypothesis = "src/parser.rs의 메모리 할당을 15% 줄여서 성능을 향상시킨다";
        let result = checkpoint_pre_corpus(hypothesis, "## goal", &empty_memory());
        assert!(
            result.passed,
            "Korean hypothesis should pass: {}",
            result.message
        );
    }

    #[test]
    fn test_pre_corpus_korean_no_metric() {
        let hypothesis = "src/parser.rs의 코드를 정리한다";
        let result = checkpoint_pre_corpus(hypothesis, "## goal", &empty_memory());
        assert!(
            !result.passed,
            "Korean hypothesis without metric should fail"
        );
    }

    #[test]
    fn test_pre_corpus_vague_hypothesis() {
        let hypothesis = "Make things better";
        let result = checkpoint_pre_corpus(hypothesis, "## goal", &empty_memory());
        assert!(!result.passed, "Should fail for vague hypothesis");
    }

    #[test]
    fn test_pre_corpus_no_metric_claim() {
        let hypothesis = "Refactor the authentication module in src/auth.rs for better readability";
        let result = checkpoint_pre_corpus(hypothesis, "## goal", &empty_memory());
        assert!(
            !result.passed,
            "Should fail: no measurable metric claim: {}",
            result.message
        );
    }

    #[test]
    fn test_pre_corpus_rejected_duplicate() {
        let hypothesis =
            "Optimize the parser function in ast_parser.rs to reduce memory allocation overhead";
        let result = checkpoint_pre_corpus(hypothesis, "## goal", &memory_with_rejections());
        assert!(
            !result.passed,
            "Should fail as duplicate of rejected hypothesis"
        );
    }

    #[test]
    fn test_has_specific_target() {
        assert!(has_specific_target("modify src/main.rs"));
        assert!(has_specific_target("update the config.toml file"));
        assert!(has_specific_target("change the authentication module"));
        assert!(has_specific_target("parser를 수정하여"));
        assert!(has_specific_target("메모리를 최적화"));
        assert!(!has_specific_target("make things better"));
        assert!(!has_specific_target("improve performance"));
    }

    #[test]
    fn test_has_measurable_claim() {
        assert!(has_measurable_claim("reduce latency by 20%"));
        assert!(has_measurable_claim("increase score from 0.5 to 0.8"));
        assert!(has_measurable_claim("lower warnings by at least 10"));
        // Korean
        assert!(has_measurable_claim("메모리 사용량을 15% 줄인다"));
        assert!(has_measurable_claim("경고를 10개 감소시킨다"));
        assert!(!has_measurable_claim("refactor for readability"));
        assert!(!has_measurable_claim("improve code quality"));
    }

    #[test]
    fn test_extract_mentioned_files() {
        let files = extract_mentioned_files("modify src/main.rs and config.toml for tests");
        assert!(files.iter().any(|f| f.contains("main.rs")));
    }

    #[test]
    fn test_extract_mentioned_files_underscore() {
        let files = extract_mentioned_files("modify src/my_module.rs");
        assert!(files.iter().any(|f| f.contains("my_module.rs")));
    }

    #[test]
    fn test_checkpoint_result_pass() {
        let r = CheckpointResult::pass("test", "all good");
        assert!(r.passed);
        assert_eq!(r.name, "test");
    }

    #[test]
    fn test_checkpoint_result_fail() {
        let r = CheckpointResult::fail("test", "something wrong");
        assert!(!r.passed);
    }
}
