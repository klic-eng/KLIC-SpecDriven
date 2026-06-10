use regex::Regex;
use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;

const ROUND_TAG_PATTERN: &str = r"\[R(\d+)\]";
const HYPOTHESIS_STATE_PATTERN: &str = r"^\[(proposed|testing:R(\d+))\]\s*(.+)$";

static ROUND_TAG_RE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| compile_memory_regex(ROUND_TAG_PATTERN));

static RE_HYPOTHESIS_STATE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| compile_memory_regex(HYPOTHESIS_STATE_PATTERN));

fn compile_memory_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

fn round_tag_regex() -> Option<&'static Regex> {
    ROUND_TAG_RE.as_ref().ok()
}

fn hypothesis_state_regex() -> Option<&'static Regex> {
    RE_HYPOTHESIS_STATE.as_ref().ok()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HypothesisState {
    Proposed,
    Testing(u32), // round number
}

#[derive(Debug, Clone)]
pub struct HypothesisEntry {
    pub state: HypothesisState,
    pub text: String,
}

pub struct PruneConfig {
    pub soft_threshold: usize, // line count for warning (default: 200)
    pub hard_threshold: usize, // line count for auto-prune (default: 400)
}

impl Default for PruneConfig {
    fn default() -> Self {
        Self {
            soft_threshold: 200,
            hard_threshold: 400,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Memory {
    pub confirmed_facts: Vec<String>,
    pub active_hypotheses: Vec<String>,
    pub rejected_hypotheses: Vec<String>,
    pub bad_patterns: Vec<String>,
    pub useful_patterns: Vec<String>,
    pub open_questions: Vec<String>,
    pub strategy_skills: Vec<String>,
}

pub enum BeliefUpdate {
    Keep {
        round: u32,
        description: String,
        from_active: Option<String>,
    },
    Discard {
        round: u32,
        description: String,
        from_active: Option<String>,
    },
    Crash {
        round: u32,
        pattern: String,
    },
}

impl Memory {
    pub fn parse(content: &str) -> Result<Self, String> {
        let mut mem = Memory::default();
        let mut current_section: Option<&str> = None;

        for line in content.lines() {
            let trimmed = line.trim();

            if trimmed.starts_with("## Confirmed Facts") {
                current_section = Some("confirmed");
            } else if trimmed.starts_with("## Active Hypotheses") {
                current_section = Some("active");
            } else if trimmed.starts_with("## Rejected Hypotheses") {
                current_section = Some("rejected");
            } else if trimmed.starts_with("## Bad Patterns") {
                current_section = Some("bad");
            } else if trimmed.starts_with("## Useful Patterns") {
                current_section = Some("useful");
            } else if trimmed.starts_with("## Open Questions") {
                current_section = Some("open");
            } else if trimmed.starts_with("## Strategy Skills") {
                current_section = Some("strategy_skills");
            } else if trimmed.starts_with("## ") || trimmed.starts_with("# ") {
                current_section = None;
            } else if let Some(entry) = trimmed.strip_prefix("- ") {
                let entry = entry.to_string();
                match current_section {
                    Some("confirmed") => mem.confirmed_facts.push(entry),
                    Some("active") => mem.active_hypotheses.push(entry),
                    Some("rejected") => mem.rejected_hypotheses.push(entry),
                    Some("bad") => mem.bad_patterns.push(entry),
                    Some("useful") => mem.useful_patterns.push(entry),
                    Some("open") => mem.open_questions.push(entry),
                    Some("strategy_skills") => mem.strategy_skills.push(entry),
                    _ => {}
                }
            }
        }

        Ok(mem)
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let content =
            std::fs::read_to_string(path).map_err(|e| format!("memory.md read failed: {e}"))?;
        Self::parse(&content)
    }

    pub fn all_round_tags(&self) -> HashSet<u32> {
        let mut tags = HashSet::new();
        let Some(re) = round_tag_regex() else {
            return tags;
        };

        let all_entries = self
            .confirmed_facts
            .iter()
            .chain(&self.rejected_hypotheses)
            .chain(&self.bad_patterns)
            .chain(&self.useful_patterns);

        for entry in all_entries {
            for cap in re.captures_iter(entry) {
                if let Ok(n) = cap[1].parse::<u32>() {
                    tags.insert(n);
                }
            }
        }

        tags
    }

    pub fn apply_update(&mut self, update: BeliefUpdate) {
        match update {
            BeliefUpdate::Keep {
                round,
                description,
                from_active,
            } => {
                self.confirmed_facts
                    .push(format!("[R{round}] {description}"));
                if let Some(ref hyp) = from_active {
                    self.active_hypotheses.retain(|h| h != hyp);
                }
            }
            BeliefUpdate::Discard {
                round,
                description,
                from_active,
            } => {
                self.rejected_hypotheses
                    .push(format!("[R{round}] {description}"));
                if let Some(ref hyp) = from_active {
                    self.active_hypotheses.retain(|h| h != hyp);
                }
            }
            BeliefUpdate::Crash { round, pattern } => {
                self.bad_patterns.push(format!("[R{round}] {pattern}"));
            }
        }
    }

    pub fn to_markdown(&self) -> String {
        let mut out = String::from("# Sponte Memory\n\n");

        fn write_section(out: &mut String, title: &str, items: &[String]) {
            out.push_str(&format!("## {title}\n"));
            for item in items {
                out.push_str(&format!("- {item}\n"));
            }
            out.push('\n');
        }

        write_section(&mut out, "Confirmed Facts", &self.confirmed_facts);
        write_section(&mut out, "Active Hypotheses", &self.active_hypotheses);
        write_section(&mut out, "Rejected Hypotheses", &self.rejected_hypotheses);
        write_section(&mut out, "Bad Patterns (반복 방지)", &self.bad_patterns);
        write_section(&mut out, "Useful Patterns (재활용)", &self.useful_patterns);
        write_section(
            &mut out,
            "Strategy Skills (검증된 전략 패턴)",
            &self.strategy_skills,
        );
        write_section(&mut out, "Open Questions", &self.open_questions);

        out
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        std::fs::write(path, self.to_markdown()).map_err(|e| format!("memory.md save failed: {e}"))
    }

    /// Count total lines in the markdown representation.
    pub fn line_count(&self) -> usize {
        self.to_markdown().lines().count()
    }

    /// Prune memory if it exceeds thresholds.
    /// Returns `(pruned, optional_warning_message)`.
    pub fn prune_if_needed(&mut self, config: &PruneConfig) -> (bool, Option<String>) {
        let lines = self.line_count();

        if lines < config.soft_threshold {
            return (false, None);
        }

        if lines < config.hard_threshold {
            return (
                false,
                Some(format!(
                    "mem.md approaching limit: {} lines (soft threshold: {})",
                    lines, config.soft_threshold
                )),
            );
        }

        // Hard threshold exceeded: prune
        let before = lines;

        // Phase 1: Remove oldest rejected hypotheses (keep last 10)
        if self.rejected_hypotheses.len() > 10 {
            let drain_count = self.rejected_hypotheses.len() - 10;
            self.rejected_hypotheses.drain(..drain_count);
        }

        // Phase 2: Deduplicate bad patterns
        // Strip round tags [RN] for comparison, keep first occurrence
        let round_tag_re = round_tag_regex();
        let mut seen = HashSet::new();
        self.bad_patterns.retain(|p| {
            let clean = round_tag_re
                .map(|re| re.replace_all(p.trim(), "").trim().to_string())
                .unwrap_or_else(|| p.trim().to_string());
            seen.insert(clean)
        });

        // Phase 3: If still over, trim oldest open questions (keep last 5)
        if self.line_count() >= config.hard_threshold && self.open_questions.len() > 5 {
            let drain_count = self.open_questions.len() - 5;
            self.open_questions.drain(..drain_count);
        }

        let after = self.line_count();
        (
            true,
            Some(format!(
                "mem.md auto-pruned: {} → {} lines (hard threshold: {})",
                before, after, config.hard_threshold
            )),
        )
    }

    /// Count belief changes tagged with a specific round number.
    pub fn count_updates_in_round(&self, round: u32) -> u32 {
        let tag = format!("[R{round}]");
        self.confirmed_facts
            .iter()
            .chain(&self.rejected_hypotheses)
            .chain(&self.bad_patterns)
            .filter(|entry| entry.contains(&tag))
            .count() as u32
    }

    /// Parse Active Hypotheses with state tags ([proposed] / [testing:RN]).
    pub fn hypothesis_states(&self) -> Vec<HypothesisEntry> {
        let state_re = hypothesis_state_regex();

        self.active_hypotheses
            .iter()
            .map(|entry| {
                if let Some(caps) = state_re.and_then(|re| re.captures(entry)) {
                    let state = if let Some(round_match) = caps.get(2) {
                        let round: u32 = round_match.as_str().parse().unwrap_or(0);
                        HypothesisState::Testing(round)
                    } else {
                        HypothesisState::Proposed
                    };
                    let text = caps
                        .get(3)
                        .map(|m| m.as_str().trim().to_string())
                        .unwrap_or_else(|| entry.clone());
                    HypothesisEntry { state, text }
                } else {
                    // No state tag — treat as proposed
                    HypothesisEntry {
                        state: HypothesisState::Proposed,
                        text: entry.clone(),
                    }
                }
            })
            .collect()
    }

    /// Transition a [proposed] hypothesis to [testing:RN] state.
    pub fn start_testing(&mut self, hypothesis_substring: &str, round: u32) {
        for entry in &mut self.active_hypotheses {
            if entry.contains(hypothesis_substring) && entry.contains("[proposed]") {
                let text = entry.replace("[proposed] ", "");
                *entry = format!("[testing:R{round}] {text}");
                return;
            }
        }
    }

    /// Check if any active hypothesis is in testing state and matches substring.
    pub fn is_testing(&self, substring: &str) -> bool {
        self.active_hypotheses
            .iter()
            .any(|h| h.contains("[testing:") && h.contains(substring))
    }

    /// Check if rejected_hypotheses contains substring (prevent re-proposal).
    pub fn was_rejected(&self, substring: &str) -> bool {
        self.rejected_hypotheses
            .iter()
            .any(|h| h.contains(substring))
    }

    /// Return bad_patterns + rejected_hypotheses.
    pub fn query_failures(&self) -> Vec<&String> {
        self.bad_patterns
            .iter()
            .chain(self.rejected_hypotheses.iter())
            .collect()
    }

    /// Return confirmed_facts.
    pub fn query_confirmed(&self) -> Vec<&String> {
        self.confirmed_facts.iter().collect()
    }

    /// Filter active_hypotheses by state prefix (e.g. "proposed" or "testing").
    pub fn query_hypotheses_by_state(&self, state_prefix: &str) -> Vec<&String> {
        self.active_hypotheses
            .iter()
            .filter(|h| h.contains(&format!("[{state_prefix}")))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_memory_regex_reports_invalid_patterns() {
        let err = compile_memory_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn hypothesis_states_parse_tagged_entries() {
        let memory = Memory {
            active_hypotheses: vec![
                "[proposed] try cached parser".to_string(),
                "[testing:R7] validate retry path".to_string(),
                "legacy hypothesis".to_string(),
            ],
            ..Default::default()
        };

        let states = memory.hypothesis_states();

        assert_eq!(states[0].state, HypothesisState::Proposed);
        assert_eq!(states[0].text, "try cached parser");
        assert_eq!(states[1].state, HypothesisState::Testing(7));
        assert_eq!(states[1].text, "validate retry path");
        assert_eq!(states[2].state, HypothesisState::Proposed);
        assert_eq!(states[2].text, "legacy hypothesis");
    }
}
