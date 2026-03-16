use regex::Regex;
use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;

static ROUND_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[R(\d+)\]").unwrap());

#[derive(Debug, Clone, Default)]
pub struct Memory {
    pub confirmed_facts: Vec<String>,
    pub active_hypotheses: Vec<String>,
    pub rejected_hypotheses: Vec<String>,
    pub bad_patterns: Vec<String>,
    pub useful_patterns: Vec<String>,
    pub open_questions: Vec<String>,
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
                    _ => {}
                }
            }
        }

        Ok(mem)
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let content =
            std::fs::read_to_string(path).map_err(|e| format!("mem.md read failed: {e}"))?;
        Self::parse(&content)
    }

    pub fn all_round_tags(&self) -> HashSet<u32> {
        let re = &*ROUND_TAG_RE;
        let mut tags = HashSet::new();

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
        write_section(
            &mut out,
            "Bad Patterns (반복 방지)",
            &self.bad_patterns,
        );
        write_section(
            &mut out,
            "Useful Patterns (재활용)",
            &self.useful_patterns,
        );
        write_section(&mut out, "Open Questions", &self.open_questions);

        out
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        std::fs::write(path, self.to_markdown())
            .map_err(|e| format!("mem.md save failed: {e}"))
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
}
