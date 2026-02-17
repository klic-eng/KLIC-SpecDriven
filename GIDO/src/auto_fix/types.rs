//! # Auto-Fix Types
//!
//! 자동 수정 관련 타입 정의

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 수정 이슈 유형
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixIssueType {
    /// EARS 형식 위반
    EarsViolation,
    /// RFC 2119 키워드 오류
    RfcKeywordError,
    /// 누락된 섹션
    MissingSection,
    /// 모호한 표현
    AmbiguousTerm,
    /// 중복 내용
    DuplicateContent,
    /// ID 형식 오류
    IdFormatError,
    /// 검증 기준 부족
    MissingValidationCriteria,
    /// "THE" 누락 (SYSTEM SHALL → THE SYSTEM SHALL)
    MissingThe,
    /// SHALL 뒤 RFC 2119 키워드 누락
    MissingRfcKeywordAfterShall,
    /// 기타
    Other,
}

impl FixIssueType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::EarsViolation => "EARS 형식 위반",
            Self::RfcKeywordError => "RFC 2119 키워드 오류",
            Self::MissingSection => "누락된 섹션",
            Self::AmbiguousTerm => "모호한 표현",
            Self::DuplicateContent => "중복 내용",
            Self::IdFormatError => "ID 형식 오류",
            Self::MissingValidationCriteria => "검증 기준 부족",
            Self::MissingThe => "THE 누락",
            Self::MissingRfcKeywordAfterShall => "SHALL 뒤 키워드 누락",
            Self::Other => "기타",
        }
    }

    pub fn severity(&self) -> FixSeverity {
        match self {
            Self::EarsViolation | Self::RfcKeywordError | Self::IdFormatError => FixSeverity::Error,
            Self::MissingSection | Self::MissingValidationCriteria => FixSeverity::Warning,
            Self::MissingThe | Self::MissingRfcKeywordAfterShall => FixSeverity::Warning,
            Self::AmbiguousTerm | Self::DuplicateContent => FixSeverity::Suggestion,
            Self::Other => FixSeverity::Info,
        }
    }
}

/// 수정 심각도
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixSeverity {
    /// 오류 (반드시 수정 필요)
    Error,
    /// 경고 (수정 권장)
    Warning,
    /// 제안 (선택적 수정)
    Suggestion,
    /// 정보
    Info,
}

impl FixSeverity {
    pub fn icon(&self) -> &'static str {
        match self {
            Self::Error => "🔴",
            Self::Warning => "🟡",
            Self::Suggestion => "🔵",
            Self::Info => "ℹ️",
        }
    }

    pub fn color(&self) -> &'static str {
        match self {
            Self::Error => "red",
            Self::Warning => "yellow",
            Self::Suggestion => "blue",
            Self::Info => "gray",
        }
    }
}

/// 수정 이슈
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixIssue {
    /// 이슈 ID
    pub id: String,
    /// 이슈 유형
    pub issue_type: FixIssueType,
    /// 심각도
    pub severity: FixSeverity,
    /// 라인 번호
    pub line: Option<usize>,
    /// 관련 요구사항 ID
    pub requirement_id: Option<String>,
    /// 제목
    pub title: String,
    /// 설명
    pub description: String,
    /// 원본 내용
    pub original_content: Option<String>,
    /// 수정 제안
    pub suggestion: FixSuggestion,
    /// 자동 수정 가능 여부
    pub auto_fixable: bool,
}

/// 수정 제안
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixSuggestion {
    /// 제안된 내용
    pub content: String,
    /// 제안 이유
    pub reason: String,
    /// 예상 효과
    pub expected_effect: Option<String>,
    /// 대안 목록
    pub alternatives: Vec<FixAlternative>,
}

/// 수정 대안
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixAlternative {
    /// 대안 ID
    pub id: String,
    /// 내용
    pub content: String,
    /// 설명
    pub description: String,
}

/// 수정 세션
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixSession {
    /// 세션 ID
    pub id: String,
    /// 스펙 ID
    pub spec_id: String,
    /// 생성 시간
    pub created_at: String,
    /// 이슈 목록
    pub issues: Vec<FixIssue>,
    /// 적용된 수정 목록
    pub applied_fixes: Vec<AppliedFix>,
    /// 상태
    pub status: FixSessionStatus,
}

/// 수정 세션 상태
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixSessionStatus {
    /// 분석 중
    Analyzing,
    /// 수정 제안 생성 완료
    Ready,
    /// 수정 적용 중
    Applying,
    /// 완료
    Completed,
    /// 취소됨
    Cancelled,
    /// 오류
    Error,
}

/// 적용된 수정
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedFix {
    /// 이슈 ID
    pub issue_id: String,
    /// 적용 시간
    pub applied_at: String,
    /// 원본 내용
    pub original: String,
    /// 수정된 내용
    pub modified: String,
    /// 적용 방식
    pub method: FixMethod,
}

/// 수정 적용 방식
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixMethod {
    /// 자동 적용
    Auto,
    /// 사용자 확인 후 적용
    Manual,
    /// LLM 생성
    LlmGenerated,
    /// 사용자 직접 입력
    UserInput,
}

/// 수정 분석 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixAnalysis {
    /// 스펙 ID
    pub spec_id: String,
    /// 전체 이슈 수
    pub total_issues: usize,
    /// 자동 수정 가능 이슈 수
    pub auto_fixable_count: usize,
    /// 심각도별 집계
    pub by_severity: HashMap<String, usize>,
    /// 유형별 집계
    pub by_type: HashMap<String, usize>,
    /// 예상 수정 시간 (분)
    pub estimated_time_minutes: usize,
}

/// LLM 수정 생성 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmFixRequest {
    /// 스펙 ID
    pub spec_id: String,
    /// 스펙 내용
    pub content: String,
    /// 대상 이슈 IDs
    pub issue_ids: Vec<String>,
    /// 컨텍스트 (관련 요구사항 등)
    pub context: Option<String>,
    /// 수정 스타일
    pub style: FixStyle,
}

/// 수정 스타일
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixStyle {
    /// 최소한의 수정만
    Minimal,
    /// 설명 추가
    Verbose,
    /// 예제 포함
    WithExamples,
    /// 표준 템플릿 따르기
    TemplateCompliant,
}

/// 일괄 수정 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchFixRequest {
    /// 스펙 ID
    pub spec_id: String,
    /// 세션 ID
    pub session_id: String,
    /// 적용할 이슈 IDs
    pub issue_ids: Vec<String>,
    /// 백업 생성 여부
    pub backup: bool,
}

/// 일괄 수정 응답
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchFixResponse {
    /// 세션 ID
    pub session_id: String,
    /// 성공한 수정
    pub succeeded: Vec<String>,
    /// 실패한 수정
    pub failed: Vec<FixError>,
    /// 백업 경로
    pub backup_path: Option<String>,
}

/// 수정 오류
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixError {
    /// 이슈 ID
    pub issue_id: String,
    /// 오류 메시지
    pub error: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_issue_type_severity() {
        assert_eq!(
            FixIssueType::EarsViolation.severity(),
            FixSeverity::Error
        );
        assert_eq!(
            FixIssueType::AmbiguousTerm.severity(),
            FixSeverity::Suggestion
        );
    }

    #[test]
    fn test_severity_icon() {
        assert_eq!(FixSeverity::Error.icon(), "🔴");
        assert_eq!(FixSeverity::Warning.icon(), "🟡");
    }
}
