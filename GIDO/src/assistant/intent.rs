//! 의도 분류 모듈
//!
//! 사용자 메시지를 분석하여 의도를 파악

use super::ConversationContext;
use serde::{Deserialize, Serialize};

/// 사용자 의도
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Intent {
    /// 스펙 이해하기
    Understand,
    /// 스펙 검증
    Validate,
    /// Gap 분석 (진행 확인)
    Gap,
    /// AI 기본법 준수 검사
    Compliance,
    /// 수정 요청
    ChangeRequest,
    /// 리뷰 상태 확인
    Review,
    /// 스펙 승인
    Approve,
    /// 스펙 반려
    Reject,
    /// 검토 시작
    StartReview,
    /// HADA Think 워크플로우
    HadaThink,
    /// 인사
    Greeting,
    /// 도움말
    Help,
    /// 알 수 없음
    Unknown,
}

/// 의도 분류기
pub struct IntentClassifier;

impl IntentClassifier {
    pub fn new() -> Self {
        Self
    }

    /// 메시지에서 의도 분류
    pub fn classify(&self, message: &str, _context: &ConversationContext) -> Intent {
        let msg = message.to_lowercase();

        // 결정적 키워드 기반 분류. 구체적인 의도를 넓은 의도보다 먼저 판정한다.

        // 인사
        if self.matches_any(&msg, &["안녕", "하이", "hello"]) {
            return Intent::Greeting;
        }

        // 도움말
        if self.matches_any(&msg, &["도움", "help", "뭐 할 수 있", "사용법"]) {
            return Intent::Help;
        }

        // HADA Think 워크플로우 (더 구체적인 키워드 우선)
        if self.matches_any(
            &msg,
            &[
                "hada think",
                "hada 워크플로우",
                "hada workflow",
                "종합 분석",
                "인지 분석",
            ],
        ) {
            return Intent::HadaThink;
        }

        // 준수 검사
        if self.matches_any(&msg, &["법", "compliance", "준수", "합법", "규정"]) {
            return Intent::Compliance;
        }

        // 검증
        if self.matches_any(
            &msg,
            &["검증", "validate", "문제", "이슈", "오류", "확인해"],
        ) {
            return Intent::Validate;
        }

        // Gap 분석 / 진행 확인
        if self.matches_any(
            &msg,
            &["진행", "얼마나", "구현", "완료", "gap", "진척", "상황"],
        ) {
            return Intent::Gap;
        }

        // 수정 요청
        if self.matches_any(
            &msg,
            &["추가", "수정", "변경", "바꿔", "고쳐", "삭제", "제거"],
        ) {
            return Intent::ChangeRequest;
        }

        // 승인 (명시적)
        if self.matches_any(
            &msg,
            &["승인할게", "승인해", "approve", "lgtm", "괜찮아", "좋아"],
        ) {
            return Intent::Approve;
        }

        // 반려 (명시적)
        if self.matches_any(&msg, &["반려할게", "반려해", "reject", "거부", "거절"]) {
            return Intent::Reject;
        }

        // 검토 시작
        if self.matches_any(&msg, &["검토 시작", "리뷰 시작", "검토할게", "리뷰할게"])
        {
            return Intent::StartReview;
        }

        // 리뷰 상태 확인
        if self.matches_any(&msg, &["리뷰", "검토", "상태", "승인", "반려"]) {
            return Intent::Review;
        }

        // HADA Think (단축 키워드)
        if self.matches_any(
            &msg,
            &[
                "hada",
                "think",
                "생각",
                "종합",
                "해석",
                "분석해줘",
                "분석해",
            ],
        ) {
            return Intent::HadaThink;
        }

        // 이해하기 (기본)
        if self.matches_any(&msg, &["뭐", "무엇", "설명", "알려", "뜻", "의미", "어떤"])
        {
            return Intent::Understand;
        }

        Intent::Unknown
    }

    /// 키워드 매칭 헬퍼
    fn matches_any(&self, text: &str, keywords: &[&str]) -> bool {
        keywords.iter().any(|k| text.contains(k))
    }
}

impl Default for IntentClassifier {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greeting() {
        let classifier = IntentClassifier::new();
        let ctx = ConversationContext::new("test", "test-spec");

        assert_eq!(classifier.classify("안녕하세요", &ctx), Intent::Greeting);
        assert_eq!(classifier.classify("hello", &ctx), Intent::Greeting);
    }

    #[test]
    fn test_validate() {
        let classifier = IntentClassifier::new();
        let ctx = ConversationContext::new("test", "test-spec");

        assert_eq!(classifier.classify("문제 있어?", &ctx), Intent::Validate);
        assert_eq!(classifier.classify("스펙 검증해줘", &ctx), Intent::Validate);
    }

    #[test]
    fn test_gap() {
        let classifier = IntentClassifier::new();
        let ctx = ConversationContext::new("test", "test-spec");

        assert_eq!(classifier.classify("구현 얼마나 됐어?", &ctx), Intent::Gap);
        assert_eq!(classifier.classify("진행 상황 알려줘", &ctx), Intent::Gap);
    }

    #[test]
    fn test_compliance_has_priority_over_generic_validate() {
        let classifier = IntentClassifier::new();
        let ctx = ConversationContext::new("test", "test-spec");

        assert_eq!(
            classifier.classify("AI 기본법 준수 확인해", &ctx),
            Intent::Compliance
        );
        assert_eq!(
            classifier.classify("compliance 문제 확인해", &ctx),
            Intent::Compliance
        );
    }

    #[test]
    fn test_review_start_has_priority_over_review_status() {
        let classifier = IntentClassifier::new();
        let ctx = ConversationContext::new("test", "test-spec");

        assert_eq!(
            classifier.classify("리뷰 시작해줘", &ctx),
            Intent::StartReview
        );
        assert_eq!(classifier.classify("검토 시작", &ctx), Intent::StartReview);
    }
}
