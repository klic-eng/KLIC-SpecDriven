//! Strategy resilience tracking for Sponte

#[derive(Debug, Clone, Default)]
pub struct StrategyHealth {
    pub consecutive_no_improvement: u32,
    pub lateral_thinking_triggered: bool,
    pub last_improvement_round: Option<u32>,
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

    pub fn reset(&mut self) {
        self.consecutive_no_improvement = 0;
        self.lateral_thinking_triggered = false;
    }

    /// Check if lateral thinking mode should be activated
    pub fn should_lateral_think(&self) -> bool {
        self.consecutive_no_improvement >= 3 || self.lateral_thinking_triggered
    }

    /// Check if the strategy should pause (hard cap reached)
    pub fn should_pause(&self) -> bool {
        self.consecutive_no_improvement >= 10
    }
}
