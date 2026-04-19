//! Strategy resilience tracking for Sponte

#[derive(Debug, Clone, Default)]
pub struct StrategyHealth {
    pub consecutive_no_improvement: u32,
    pub lateral_thinking_triggered: bool,
    pub last_improvement_round: Option<u32>,
    /// Recent goal alignment scores (last N rounds)
    pub recent_alignment_scores: Vec<f64>,
}

impl StrategyHealth {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_result(&mut self, improved: bool, round: u32) {
        if improved {
            self.consecutive_no_improvement = 0;
            self.last_improvement_round = Some(round);
        } else {
            self.consecutive_no_improvement += 1;
        }

        // Trigger lateral thinking after 3 consecutive no-improvement rounds
        if self.consecutive_no_improvement >= 3 {
            self.lateral_thinking_triggered = true;
        }
    }

    /// Record a goal alignment score for this round.
    pub fn record_alignment(&mut self, score: f64) {
        self.recent_alignment_scores.push(score);
        // Keep only last 5 scores
        if self.recent_alignment_scores.len() > 5 {
            self.recent_alignment_scores.remove(0);
        }
    }

    pub fn reset(&mut self) {
        self.consecutive_no_improvement = 0;
        self.lateral_thinking_triggered = false;
        self.recent_alignment_scores.clear();
    }

    /// Check if lateral thinking mode should be activated
    pub fn should_lateral_think(&self) -> bool {
        self.consecutive_no_improvement >= 3 || self.lateral_thinking_triggered
    }

    /// Check if the strategy should pause (hard cap reached)
    pub fn should_pause(&self) -> bool {
        self.consecutive_no_improvement >= 10
    }

    /// Check if strategy should realign with goal.md (Plan Compliance).
    /// Returns true if average alignment over last 5 rounds drops below 0.4.
    pub fn should_realign(&self) -> bool {
        if self.recent_alignment_scores.len() < 3 {
            return false;
        }
        let avg: f64 = self.recent_alignment_scores.iter().sum::<f64>()
            / self.recent_alignment_scores.len() as f64;
        avg < 0.4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strategy_health_new() {
        let h = StrategyHealth::new();
        assert_eq!(h.consecutive_no_improvement, 0);
        assert!(!h.lateral_thinking_triggered);
        assert!(h.last_improvement_round.is_none());
    }

    #[test]
    fn test_record_improvement_resets_counter() {
        let mut h = StrategyHealth::new();
        h.record_result(false, 1);
        h.record_result(false, 2);
        h.record_result(true, 3);
        assert_eq!(h.consecutive_no_improvement, 0);
        assert_eq!(h.last_improvement_round, Some(3));
    }

    #[test]
    fn test_lateral_thinking_triggers_at_three() {
        let mut h = StrategyHealth::new();
        assert!(!h.should_lateral_think());
        h.record_result(false, 1);
        h.record_result(false, 2);
        assert!(!h.should_lateral_think());
        h.record_result(false, 3);
        assert!(h.should_lateral_think());
    }

    #[test]
    fn test_should_pause_at_ten() {
        let mut h = StrategyHealth::new();
        for i in 1..=9 {
            h.record_result(false, i);
        }
        assert!(!h.should_pause());
        h.record_result(false, 10);
        assert!(h.should_pause());
    }

    #[test]
    fn test_reset_clears_state() {
        let mut h = StrategyHealth::new();
        h.record_result(false, 1);
        h.record_result(false, 2);
        h.record_result(false, 3);
        h.reset();
        assert_eq!(h.consecutive_no_improvement, 0);
        assert!(!h.lateral_thinking_triggered);
    }

    #[test]
    fn test_should_realign_with_low_scores() {
        let mut h = StrategyHealth::new();
        h.record_alignment(0.2);
        h.record_alignment(0.1);
        h.record_alignment(0.3);
        assert!(h.should_realign());
    }

    #[test]
    fn test_should_not_realign_with_good_scores() {
        let mut h = StrategyHealth::new();
        h.record_alignment(0.6);
        h.record_alignment(0.5);
        h.record_alignment(0.7);
        assert!(!h.should_realign());
    }

    #[test]
    fn test_should_not_realign_with_few_scores() {
        let mut h = StrategyHealth::new();
        h.record_alignment(0.1);
        h.record_alignment(0.1);
        assert!(!h.should_realign()); // Need at least 3
    }

    #[test]
    fn test_alignment_scores_capped_at_five() {
        let mut h = StrategyHealth::new();
        for _ in 0..10 {
            h.record_alignment(0.5);
        }
        assert_eq!(h.recent_alignment_scores.len(), 5);
    }

    #[test]
    fn test_lateral_thinking_persists_after_triggered() {
        let mut h = StrategyHealth::new();
        h.record_result(false, 1);
        h.record_result(false, 2);
        h.record_result(false, 3);
        // Once triggered, flag stays set
        assert!(h.lateral_thinking_triggered);
        h.record_result(true, 4); // improvement
        assert!(h.should_lateral_think()); // flag still set
    }
}
