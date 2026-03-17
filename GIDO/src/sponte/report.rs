//! Sponte experiment report generation

use super::session::Session;

pub struct SponteReport {
    pub track: String,
    pub total_rounds: u32,
    pub best_score: Option<f64>,
    pub confirmed_count: usize,
    pub rejected_count: usize,
}

impl SponteReport {
    pub fn from_session(session: &Session) -> Self {
        let scores: Vec<f64> = session.experiments.iter()
            .map(|e| e.score_after)
            .collect();

        let best_score = scores.iter().cloned().fold(None::<f64>, |max, x| {
            Some(max.map_or(x, |m| m.max(x)))
        });

        Self {
            track: session.track.to_string(),
            total_rounds: session.current_strategy_round,
            best_score,
            confirmed_count: 0,
            rejected_count: 0,
        }
    }

    pub fn to_markdown(&self) -> String {
        format!(
            "# Sponte Report\n\n\
            ## Summary\n\
            - Track: {}\n\
            - Total Rounds: {}\n\
            - Best Score: {}\n\
            - Confirmed: {}\n\
            - Rejected: {}\n",
            self.track,
            self.total_rounds,
            self.best_score.map_or("N/A".to_string(), |s| format!("{:.2}", s)),
            self.confirmed_count,
            self.rejected_count
        )
    }
}
