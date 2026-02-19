//! Feedback System
//!
//! 제안 수락/거부 피드백을 추적하고 신뢰도를 업데이트

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// 피드백 액션
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FeedbackAction {
    /// 제안 수락
    Accept,
    /// 제안 거부
    Reject,
}

impl FeedbackAction {
    /// 신뢰도 업데이트 (Accept: +0.1, Reject: -0.2)
    pub fn update_confidence(&self, current: f64) -> f64 {
        let delta = match self {
            FeedbackAction::Accept => 0.1,
            FeedbackAction::Reject => -0.2,
        };

        (current + delta).clamp(0.0, 1.0)
    }

    /// 기호 반환
    pub fn symbol(&self) -> &str {
        match self {
            FeedbackAction::Accept => "✅",
            FeedbackAction::Reject => "❌",
        }
    }
}

/// 피드백 레코드
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feedback {
    /// 제안 ID
    pub suggestion_id: String,
    /// 액션
    pub action: FeedbackAction,
    /// 타임스탬프
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// 사용자 코멘트 (선택)
    pub comment: Option<String>,
}

impl Feedback {
    /// 새 피드백 생성
    pub fn new(suggestion_id: String, action: FeedbackAction, comment: Option<String>) -> Self {
        Self {
            suggestion_id,
            action,
            timestamp: chrono::Utc::now(),
            comment,
        }
    }

    /// JSON 직렬화
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|e| format!("Failed to serialize feedback: {}", e))
    }

    /// JSON에서 역직렬화
    pub fn from_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("Failed to deserialize feedback: {}", e))
    }
}

/// 피드백 저장소
pub struct FeedbackStore {
    file_path: std::path::PathBuf,
}

impl FeedbackStore {
    /// 새 저장소 생성
    pub fn new(file_path: &Path) -> Self {
        Self {
            file_path: file_path.to_path_buf(),
        }
    }

    /// 피드백 저장
    pub async fn save(&self, feedback: &Feedback) -> Result<(), String> {
        use crate::muse::storage::JsonlStorage;

        let storage = JsonlStorage::new(self.file_path.clone());
        storage.append(feedback).await
    }

    /// 제안별 피드백 로드
    pub async fn load_for_suggestion(&self, suggestion_id: &str) -> Result<Vec<Feedback>, String> {
        use crate::muse::storage::JsonlStorage;

        let storage = JsonlStorage::new(self.file_path.clone());
        let all_feedback: Vec<Feedback> = storage.load_all().await?;

        Ok(all_feedback
            .into_iter()
            .filter(|f| f.suggestion_id == suggestion_id)
            .collect())
    }

    /// 전체 피드백 로드
    pub async fn load_all(&self) -> Result<Vec<Feedback>, String> {
        use crate::muse::storage::JsonlStorage;

        let storage = JsonlStorage::new(self.file_path.clone());
        storage.load_all().await
    }

    /// 제안의 최근 피드백 (최신 N개)
    pub async fn load_recent_for_suggestion(
        &self,
        suggestion_id: &str,
        n: usize,
    ) -> Result<Vec<Feedback>, String> {
        let mut feedbacks = self.load_for_suggestion(suggestion_id).await?;

        // 타임스탬프 내림차순 정렬
        feedbacks.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

        // 최신 N개 반환
        feedbacks.truncate(n);
        Ok(feedbacks)
    }

    /// 제안의 통계 계산
    pub async fn get_stats(&self, suggestion_id: &str) -> Result<FeedbackStats, String> {
        let feedbacks = self.load_for_suggestion(suggestion_id).await?;

        let accept_count = feedbacks
            .iter()
            .filter(|f| f.action == FeedbackAction::Accept)
            .count();

        let reject_count = feedbacks
            .iter()
            .filter(|f| f.action == FeedbackAction::Reject)
            .count();

        Ok(FeedbackStats {
            total: feedbacks.len(),
            accept_count,
            reject_count,
            accept_rate: if feedbacks.is_empty() {
                0.0
            } else {
                accept_count as f64 / feedbacks.len() as f64
            },
        })
    }
}

/// 피드백 통계
#[derive(Debug, Clone)]
pub struct FeedbackStats {
    pub total: usize,
    pub accept_count: usize,
    pub reject_count: usize,
    pub accept_rate: f64,
}

// === Instructive Feedback Types ===

/// 교정 피드백
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstructiveFeedback {
    /// 피드백 타입
    pub feedback_type: FeedbackType,
    /// 설명
    pub description: String,
    /// 제안된 수정사항
    pub suggested_fix: Option<String>,
}

/// 피드백 타입
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FeedbackType {
    /// 잘못된 패턴
    IncorrectPattern,
    /// 컨텍스트 부족
    MissingContext,
    /// 우선순위 오류
    PriorityError,
    /// 범위 초과
    ScopeViolation,
    /// 사용자 선호
    UserPreference,
}

// === Correction Record Types ===

/// 교정 기록
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrectionRecord {
    /// 고유 ID
    pub id: String,
    /// 원본 제안 ID
    pub suggestion_id: String,
    /// 위반 규칙 ID
    pub rule_id: String,
    /// 적용된 피드백
    pub feedback: InstructiveFeedback,
    /// 타임스탬프
    pub timestamp: DateTime<Utc>,
    /// 교정 결과
    pub outcome: CorrectionOutcome,
}

/// 교정 결과
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CorrectionOutcome {
    /// 교정 적용됨
    Applied,
    /// 건너뜀
    Skipped,
    /// 대기 중
    Pending,
    /// 자동 교정됨
    AutoFixed,
}

impl CorrectionRecord {
    /// 새 교정 기록 생성
    pub fn new(
        suggestion_id: impl Into<String>,
        rule_id: impl Into<String>,
        feedback: InstructiveFeedback,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            suggestion_id: suggestion_id.into(),
            rule_id: rule_id.into(),
            feedback,
            timestamp: Utc::now(),
            outcome: CorrectionOutcome::Pending,
        }
    }

    /// 결과 설정
    pub fn with_outcome(mut self, outcome: CorrectionOutcome) -> Self {
        self.outcome = outcome;
        self
    }

    /// Save to corrections.jsonl
    pub fn save(&self) -> std::io::Result<()> {
        use std::fs::OpenOptions;
        use std::io::Write;

        let path = crate::gido_paths::muse_corrections_jsonl();

        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)?;

        let json = serde_json::to_string(self)
            .map_err(|e| std::io::Error::other(format!("Failed to serialize: {}", e)))?;
        writeln!(file, "{}", json)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feedback_action_symbol() {
        assert_eq!(FeedbackAction::Accept.symbol(), "✅");
        assert_eq!(FeedbackAction::Reject.symbol(), "❌");
    }

    #[test]
    fn test_correction_record_new() {
        let feedback = InstructiveFeedback {
            feedback_type: FeedbackType::IncorrectPattern,
            description: "Test feedback".to_string(),
            suggested_fix: Some("Fix suggestion".to_string()),
        };

        let record = CorrectionRecord::new("suggestion-1", "rule-1", feedback);

        assert!(!record.id.is_empty());
        assert_eq!(record.suggestion_id, "suggestion-1");
        assert_eq!(record.rule_id, "rule-1");
        assert_eq!(record.outcome, CorrectionOutcome::Pending);
    }

    #[test]
    fn test_correction_record_with_outcome() {
        let feedback = InstructiveFeedback {
            feedback_type: FeedbackType::UserPreference,
            description: "User prefers different approach".to_string(),
            suggested_fix: None,
        };

        let record = CorrectionRecord::new("suggestion-2", "rule-2", feedback)
            .with_outcome(CorrectionOutcome::Applied);

        assert_eq!(record.outcome, CorrectionOutcome::Applied);
    }
}
