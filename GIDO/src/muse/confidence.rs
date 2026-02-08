//! Confidence Calculator
//!
//! 피드백과 시간 감쇠를 고려한 신뢰도 계산

use crate::muse::feedback::Feedback;
use chrono::{DateTime, Utc};

/// 신뢰도 계산기
pub struct ConfidenceCalculator {
    /// 일일 감쇠율 (기본 0.01)
    decay_rate: f64,
}

impl ConfidenceCalculator {
    /// 새 계산기 생성
    pub fn new() -> Self {
        Self { decay_rate: 0.01 }
    }

    /// 감쇠율 설정
    pub fn with_decay_rate(mut self, rate: f64) -> Self {
        self.decay_rate = rate;
        self
    }

    /// 감쇠율 반환
    pub fn decay_rate(&self) -> f64 {
        self.decay_rate
    }

    /// 신뢰도 계산
    ///
    /// # Arguments
    /// * `initial` - 초기 신뢰도
    /// * `feedbacks` - 피드백 목록
    /// * `now` - 현재 시간 (감쇠 계산용)
    ///
    /// # Formula
    /// ```text
    /// confidence = initial + Σ(feedback_delta) - time_decay
    ///
    /// where:
    ///   feedback_delta = +0.1 (Accept), -0.2 (Reject)
    ///   time_decay = days_since_last_activity * decay_rate
    /// ```
    pub fn calculate(&self, initial: f64, feedbacks: &[Feedback], now: DateTime<Utc>) -> f64 {
        let mut confidence = initial;

        // 1. 피드백 델타 합산
        for feedback in feedbacks {
            confidence = feedback.action.update_confidence(confidence);
        }

        // 2. 시간 감쇠 적용
        if let Some(latest) = feedbacks.iter().map(|f| f.timestamp).max() {
            let days_since = (now - latest).num_days().max(0) as f64;
            let decay = days_since * self.decay_rate;
            confidence = (confidence - decay).max(0.0);
        }

        // 3. 범위 제한
        confidence.max(0.0).min(1.0)
    }

    /// 제안의 현재 신뢰도 계산
    pub async fn calculate_for_suggestion(
        &self,
        initial: f64,
        suggestion_id: &str,
        feedback_store: &crate::muse::feedback::FeedbackStore
    ) -> Result<f64, String> {
        let feedbacks = feedback_store.load_for_suggestion(suggestion_id).await?;
        Ok(self.calculate(initial, &feedbacks, Utc::now()))
    }

    /// 제안을 승격할지 확인 (임계값 기반)
    pub fn should_promote(&self, confidence: f64, threshold: f64) -> bool {
        confidence >= threshold
    }

    /// 제안을 제거할지 확인 (낮은 신뢰도)
    pub fn should_discard(&self, confidence: f64, threshold: f64) -> bool {
        confidence < threshold
    }
}

impl Default for ConfidenceCalculator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_promote() {
        let calc = ConfidenceCalculator::new();

        assert!(calc.should_promote(0.8, 0.7)); // 0.8 >= 0.7
        assert!(!calc.should_promote(0.6, 0.7)); // 0.6 < 0.7
    }

    #[test]
    fn test_should_discard() {
        let calc = ConfidenceCalculator::new();

        assert!(calc.should_discard(0.2, 0.3)); // 0.2 < 0.3
        assert!(!calc.should_discard(0.5, 0.3)); // 0.5 >= 0.3
    }
}
