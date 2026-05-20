//! Periodic Self-Review Nudge System
//!
//! Tracks turn counts since last memory/skill review and nudges the
//! agent when thresholds are exceeded. Also checks instinct density
//! per domain to propose consolidation into skills via EvolutionGenerator.

use crate::muse::instincts::InstinctStore;
use std::collections::HashMap;

/// Actions produced by the nudge system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NudgeAction {
    /// Memory hasn't been reviewed in N turns.
    ReviewMemory { stale_turns: usize },
    /// Skills haven't been reviewed in N turns.
    ReviewSkills { stale_turns: usize },
    /// Enough instincts in a domain to propose evolution.
    ConsolidateInstincts {
        domain: String,
        instinct_count: usize,
    },
}

/// Configuration thresholds for nudge triggers.
#[derive(Debug, Clone)]
pub struct NudgeConfig {
    pub memory_review_interval: usize,
    pub skill_review_interval: usize,
    pub consolidation_threshold: usize,
    pub enabled: bool,
}

impl Default for NudgeConfig {
    fn default() -> Self {
        Self {
            memory_review_interval: 10,
            skill_review_interval: 10,
            consolidation_threshold: 5,
            enabled: true,
        }
    }
}

/// Current status of the nudge counters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NudgeStatus {
    pub turns_since_memory_review: usize,
    pub turns_since_skill_review: usize,
    pub memory_review_interval: usize,
    pub skill_review_interval: usize,
}

/// Turn-tracking nudge system.
///
/// Call [`tick`](NudgeSystem::tick) once per agent turn. When a counter
/// exceeds its configured interval the corresponding `NudgeAction` is
/// returned. Reset counters after the review is performed.
pub struct NudgeSystem {
    turns_since_memory_review: usize,
    turns_since_skill_review: usize,
    config: NudgeConfig,
}

impl NudgeSystem {
    pub fn new(config: NudgeConfig) -> Self {
        Self {
            turns_since_memory_review: 0,
            turns_since_skill_review: 0,
            config,
        }
    }

    pub fn with_default_config() -> Self {
        Self::new(NudgeConfig::default())
    }

    /// Advance one turn. Returns actions whose thresholds have been exceeded.
    pub fn tick(&mut self) -> Vec<NudgeAction> {
        if !self.config.enabled {
            return Vec::new();
        }

        let mut actions = Vec::new();

        self.turns_since_memory_review += 1;
        if self.turns_since_memory_review == self.config.memory_review_interval {
            actions.push(NudgeAction::ReviewMemory {
                stale_turns: self.turns_since_memory_review,
            });
        }

        self.turns_since_skill_review += 1;
        if self.turns_since_skill_review == self.config.skill_review_interval {
            actions.push(NudgeAction::ReviewSkills {
                stale_turns: self.turns_since_skill_review,
            });
        }

        actions
    }

    /// Reset the memory review counter (call after performing a memory review).
    pub fn reset_memory(&mut self) {
        self.turns_since_memory_review = 0;
    }

    /// Reset the skill review counter (call after performing a skill review).
    pub fn reset_skills(&mut self) {
        self.turns_since_skill_review = 0;
    }

    /// Load instincts from the store, group by category, and return
    /// `ConsolidateInstincts` for domains exceeding the threshold.
    pub fn check_consolidation(
        &self,
        instinct_store: &InstinctStore,
    ) -> Result<Vec<NudgeAction>, String> {
        if !self.config.enabled {
            return Ok(Vec::new());
        }

        let instincts = instinct_store.list_all()?;
        let mut domain_counts: HashMap<String, usize> = HashMap::new();

        for instinct in &instincts {
            *domain_counts.entry(instinct.category.clone()).or_insert(0) += 1;
        }

        let actions: Vec<NudgeAction> = domain_counts
            .into_iter()
            .filter(|(_, count)| *count >= self.config.consolidation_threshold)
            .map(|(domain, count)| NudgeAction::ConsolidateInstincts {
                domain,
                instinct_count: count,
            })
            .collect();

        Ok(actions)
    }

    /// Snapshot of current counter values and intervals.
    pub fn status(&self) -> NudgeStatus {
        NudgeStatus {
            turns_since_memory_review: self.turns_since_memory_review,
            turns_since_skill_review: self.turns_since_skill_review,
            memory_review_interval: self.config.memory_review_interval,
            skill_review_interval: self.config.skill_review_interval,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::instincts::{Instinct, InstinctSource};

    fn make_instinct(id: &str, category: &str) -> Instinct {
        Instinct {
            id: id.to_string(),
            category: category.to_string(),
            memory_domain: "skills".to_string(),
            trigger: String::new(),
            action: String::new(),
            confidence: 0.8,
            occurrences: 1,
            evidence: String::new(),
            source: InstinctSource::AutoDiscovered,
            created_at: chrono::Utc::now(),
            last_used: None,
        }
    }

    #[test]
    fn tick_triggers_review_memory_after_n_turns() {
        let mut system = NudgeSystem::new(NudgeConfig {
            memory_review_interval: 3,
            skill_review_interval: 100,
            consolidation_threshold: 5,
            enabled: true,
        });

        // Turns 1 and 2 should not trigger.
        assert!(system.tick().is_empty());
        assert!(system.tick().is_empty());

        // Turn 3 should trigger ReviewMemory.
        let actions = system.tick();
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0], NudgeAction::ReviewMemory { stale_turns: 3 });
    }

    #[test]
    fn tick_triggers_review_skills_after_n_turns() {
        let mut system = NudgeSystem::new(NudgeConfig {
            memory_review_interval: 100,
            skill_review_interval: 4,
            consolidation_threshold: 5,
            enabled: true,
        });

        assert!(system.tick().is_empty());
        assert!(system.tick().is_empty());
        assert!(system.tick().is_empty());

        let actions = system.tick();
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0], NudgeAction::ReviewSkills { stale_turns: 4 });
    }

    #[test]
    fn reset_memory_prevents_trigger() {
        let mut system = NudgeSystem::new(NudgeConfig {
            memory_review_interval: 3,
            skill_review_interval: 100,
            consolidation_threshold: 5,
            enabled: true,
        });

        system.tick();
        system.tick();
        system.reset_memory(); // reset before threshold
        let actions = system.tick();
        assert!(actions.is_empty());

        // After reset, needs 3 more ticks to trigger (line 221 was tick 1).
        system.tick(); // counter: 2
        let actions = system.tick(); // counter: 3, triggers
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0], NudgeAction::ReviewMemory { stale_turns: 3 });
    }

    #[test]
    fn check_consolidation_with_mock_instincts() {
        let tmp = tempfile::tempdir().unwrap();
        let personal = tmp.path().join("personal");
        std::fs::create_dir_all(&personal).unwrap();

        // 6 instincts in "Testing", 2 in "Git" — threshold is 5.
        for i in 0..6 {
            let inst = make_instinct(&format!("t{}", i), "Testing");
            std::fs::write(
                personal.join(format!("t{}.json", i)),
                inst.to_json().unwrap(),
            )
            .unwrap();
        }
        for i in 0..2 {
            let inst = make_instinct(&format!("g{}", i), "Git");
            std::fs::write(
                personal.join(format!("g{}.json", i)),
                inst.to_json().unwrap(),
            )
            .unwrap();
        }

        let store = InstinctStore::new(tmp.path());
        let system = NudgeSystem::new(NudgeConfig {
            consolidation_threshold: 5,
            ..NudgeConfig::default()
        });

        let actions = system.check_consolidation(&store).unwrap();
        assert_eq!(actions.len(), 1);
        assert_eq!(
            actions[0],
            NudgeAction::ConsolidateInstincts {
                domain: "Testing".to_string(),
                instinct_count: 6,
            }
        );
    }

    #[test]
    fn disabled_config_never_triggers() {
        let mut system = NudgeSystem::new(NudgeConfig {
            memory_review_interval: 1,
            skill_review_interval: 1,
            consolidation_threshold: 0,
            enabled: false,
        });

        for _ in 0..20 {
            assert!(system.tick().is_empty());
        }

        let tmp = tempfile::tempdir().unwrap();
        let personal = tmp.path().join("personal");
        std::fs::create_dir_all(&personal).unwrap();
        let inst = make_instinct("x1", "Testing");
        std::fs::write(personal.join("x1.json"), inst.to_json().unwrap()).unwrap();

        let store = InstinctStore::new(tmp.path());
        let actions = system.check_consolidation(&store).unwrap();
        assert!(actions.is_empty());
    }
}
