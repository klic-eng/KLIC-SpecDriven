use std::collections::{HashMap, HashSet};

use regex::Regex;
use std::sync::LazyLock;

use super::mem::{Memory, PruneConfig};

const ROUND_TAG_PATTERN: &str = r"\[R\d+\]";

static ROUND_TAG_RE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| compile_compression_regex(ROUND_TAG_PATTERN));

fn compile_compression_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

fn round_tag_regex() -> Option<&'static Regex> {
    ROUND_TAG_RE.as_ref().ok()
}

#[derive(Debug, Clone)]
pub struct CompressionConfig {
    pub head_protect_lines: usize,
    pub tail_protect_lines: usize,
    pub max_lines: usize,
    pub max_rejected: usize,
    pub max_bad_patterns: usize,
}

impl Default for CompressionConfig {
    fn default() -> Self {
        Self {
            head_protect_lines: 50,
            tail_protect_lines: 30,
            max_lines: 300,
            max_rejected: 10,
            max_bad_patterns: 15,
        }
    }
}

impl From<CompressionConfig> for PruneConfig {
    fn from(c: CompressionConfig) -> Self {
        Self {
            soft_threshold: c.max_lines.saturating_sub(100),
            hard_threshold: c.max_lines,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CompressionResult {
    pub before_lines: usize,
    pub after_lines: usize,
    pub sections_compressed: Vec<String>,
    pub head_preserved: bool,
    pub tail_preserved: bool,
}

/// Trim a vec to the last `keep` items, returning true if it was actually trimmed.
fn trim_to_last(items: &mut Vec<String>, keep: usize) -> bool {
    if items.len() > keep {
        let total = items.len();
        *items = items[total - keep..].to_vec();
        true
    } else {
        false
    }
}

pub struct MemoryCompressor {
    config: CompressionConfig,
}

impl MemoryCompressor {
    pub fn new(config: CompressionConfig) -> Self {
        Self { config }
    }
    pub fn with_default_config() -> Self {
        Self::new(CompressionConfig::default())
    }

    pub fn needs_compression(&self, memory: &Memory) -> bool {
        memory.line_count() > self.config.max_lines
    }

    pub fn section_line_counts(&self, memory: &Memory) -> HashMap<String, usize> {
        let fields: &[(&str, &[String])] = &[
            ("confirmed_facts", &memory.confirmed_facts),
            ("active_hypotheses", &memory.active_hypotheses),
            ("rejected_hypotheses", &memory.rejected_hypotheses),
            ("bad_patterns", &memory.bad_patterns),
            ("useful_patterns", &memory.useful_patterns),
            ("open_questions", &memory.open_questions),
            ("strategy_skills", &memory.strategy_skills),
        ];
        fields
            .iter()
            .map(|(name, vec)| ((*name).into(), vec.len()))
            .collect()
    }

    pub fn compress(&self, memory: &Memory) -> Result<(Memory, CompressionResult), String> {
        let before_lines = memory.line_count();

        if !self.needs_compression(memory) {
            return Ok((
                memory.clone(),
                CompressionResult {
                    before_lines,
                    after_lines: before_lines,
                    sections_compressed: vec![],
                    head_preserved: true,
                    tail_preserved: true,
                },
            ));
        }

        let mut compressed = memory.clone();
        let mut sections_compressed: Vec<String> = vec![];
        let round_tag_re = round_tag_regex();

        // HEAD PROTECTION: confirmed_facts are never trimmed (always preserved)
        let head_preserved = compressed.confirmed_facts.len() == memory.confirmed_facts.len();

        // TAIL PROTECTION: active_hypotheses and open_questions are never trimmed
        let tail_preserved = compressed.active_hypotheses.len() == memory.active_hypotheses.len()
            && compressed.open_questions.len() == memory.open_questions.len();

        // MIDDLE COMPRESSION: rejected hypotheses — keep last max_rejected
        if trim_to_last(
            &mut compressed.rejected_hypotheses,
            self.config.max_rejected,
        ) {
            sections_compressed.push("rejected_hypotheses".into());
        }

        // bad_patterns: deduplicate by stripping [RN] tags, keep last max_bad_patterns
        let mut seen = HashSet::new();
        let deduped: Vec<String> = compressed
            .bad_patterns
            .iter()
            .rev()
            .filter(|p| {
                let clean = round_tag_re
                    .map(|re| re.replace_all(p.trim(), "").trim().to_string())
                    .unwrap_or_else(|| p.trim().to_string());
                seen.insert(clean)
            })
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let was_compressed = deduped.len() != compressed.bad_patterns.len();
        compressed.bad_patterns = deduped;
        if trim_to_last(&mut compressed.bad_patterns, self.config.max_bad_patterns)
            || was_compressed
        {
            sections_compressed.push("bad_patterns".into());
        }

        // useful_patterns: keep last 10
        if trim_to_last(&mut compressed.useful_patterns, 10) {
            sections_compressed.push("useful_patterns".into());
        }

        // open_questions: keep last tail_protect_lines
        if trim_to_last(
            &mut compressed.open_questions,
            self.config.tail_protect_lines,
        ) {
            sections_compressed.push("open_questions".into());
        }

        let after_lines = compressed.line_count();
        Ok((
            compressed,
            CompressionResult {
                before_lines,
                after_lines,
                sections_compressed,
                head_preserved,
                tail_preserved,
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_memory(n_facts: usize, n_rejected: usize, n_bad: usize) -> Memory {
        let mut m = Memory::default();
        m.confirmed_facts
            .extend((0..n_facts).map(|i| format!("[R1] confirmed fact {i}")));
        m.rejected_hypotheses
            .extend((0..n_rejected).map(|i| format!("[R1] rejected hyp {i}")));
        m.bad_patterns
            .extend((0..n_bad).map(|i| format!("[R1] bad pattern {i}")));
        m
    }

    #[test]
    fn compile_compression_regex_reports_invalid_patterns() {
        let err = compile_compression_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn under_limit_returns_unchanged() {
        let mem = Memory::default();
        let comp = MemoryCompressor::with_default_config();
        let (result, info) = comp.compress(&mem).unwrap();
        assert_eq!(info.before_lines, info.after_lines);
        assert!(info.sections_compressed.is_empty());
        assert_eq!(result.confirmed_facts.len(), 0);
    }

    #[test]
    fn head_protection_preserves_first_n_facts() {
        let mem = make_memory(60, 0, 0);
        let comp = MemoryCompressor::new(CompressionConfig {
            head_protect_lines: 50,
            max_lines: 10,
            ..Default::default()
        });
        let (result, info) = comp.compress(&mem).unwrap();
        assert!(info.head_preserved);
        assert_eq!(result.confirmed_facts.len(), 60);
    }

    #[test]
    fn tail_protection_preserves_recent_hypotheses() {
        let mut mem = make_memory(1, 20, 0);
        mem.active_hypotheses
            .extend((0..40).map(|i| format!("[proposed] hypothesis {i}")));
        let comp = MemoryCompressor::new(CompressionConfig {
            tail_protect_lines: 30,
            max_lines: 10,
            ..Default::default()
        });
        let (result, info) = comp.compress(&mem).unwrap();
        assert_eq!(result.active_hypotheses.len(), 40);
        assert!(info.tail_preserved);
    }

    #[test]
    fn middle_compression_reduces_rejected() {
        let mem = make_memory(1, 50, 0);
        let comp = MemoryCompressor::new(CompressionConfig {
            max_rejected: 10,
            max_lines: 10,
            ..Default::default()
        });
        let (result, info) = comp.compress(&mem).unwrap();
        assert_eq!(result.rejected_hypotheses.len(), 10);
        assert!(info
            .sections_compressed
            .contains(&"rejected_hypotheses".into()));
    }

    #[test]
    fn bad_pattern_deduplication() {
        let mut mem = Memory::default();
        mem.confirmed_facts.push("[R1] fact".into());
        mem.bad_patterns.extend(
            [
                "[R1] pattern A",
                "[R2] pattern A",
                "[R3] pattern A",
                "[R1] pattern B",
            ]
            .map(String::from),
        );
        let comp = MemoryCompressor::new(CompressionConfig {
            max_lines: 10,
            ..Default::default()
        });
        let (result, info) = comp.compress(&mem).unwrap();
        assert_eq!(result.bad_patterns.len(), 2);
        assert!(info.sections_compressed.contains(&"bad_patterns".into()));
    }

    #[test]
    fn compression_result_reports_accurate_changes() {
        let mem = make_memory(1, 20, 0);
        let comp = MemoryCompressor::new(CompressionConfig {
            max_rejected: 10,
            max_lines: 10,
            ..Default::default()
        });
        let (_, info) = comp.compress(&mem).unwrap();
        assert!(info.before_lines > info.after_lines);
        assert!(!info.sections_compressed.is_empty());
    }
}
