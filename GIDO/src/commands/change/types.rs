//! Change Proposal 타입 정의
//!
//! 변경 제안, 델타, 상태 타입

use serde::{Deserialize, Serialize};

/// 변경 제안 상태
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ChangeStatus {
    /// 초안 (작성 중)
    Draft,
    /// 검토 요청 (리뷰 대기)
    Proposed,
    /// 승인됨 (적용 대기)
    Approved,
    /// 적용됨 (완료)
    Applied,
    /// 아카이브됨
    Archived,
    /// 거부됨
    Rejected,
}

impl ChangeStatus {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "draft" => Some(Self::Draft),
            "proposed" => Some(Self::Proposed),
            "approved" => Some(Self::Approved),
            "applied" => Some(Self::Applied),
            "archived" => Some(Self::Archived),
            "rejected" => Some(Self::Rejected),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Proposed => "proposed",
            Self::Approved => "approved",
            Self::Applied => "applied",
            Self::Archived => "archived",
            Self::Rejected => "rejected",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::Draft => "📝",
            Self::Proposed => "📤",
            Self::Approved => "✅",
            Self::Applied => "🚀",
            Self::Archived => "📦",
            Self::Rejected => "❌",
        }
    }

    pub fn color(&self) -> colored::Color {
        match self {
            Self::Draft => colored::Color::Yellow,
            Self::Proposed => colored::Color::Cyan,
            Self::Approved => colored::Color::Green,
            Self::Applied => colored::Color::Blue,
            Self::Archived => colored::Color::BrightBlack,
            Self::Rejected => colored::Color::Red,
        }
    }

    /// 상태 전이 가능 여부 확인
    pub fn can_transition_to(&self, target: &ChangeStatus) -> bool {
        match (self, target) {
            // draft → proposed, rejected
            (Self::Draft, Self::Proposed) => true,
            (Self::Draft, Self::Rejected) => true,
            // proposed → approved, rejected
            (Self::Proposed, Self::Approved) => true,
            (Self::Proposed, Self::Rejected) => true,
            // approved → applied, archived
            (Self::Approved, Self::Applied) => true,
            (Self::Approved, Self::Archived) => true,
            // applied → archived
            (Self::Applied, Self::Archived) => true,
            // rejected → archived
            (Self::Rejected, Self::Archived) => true,
            _ => false,
        }
    }
}

impl Default for ChangeStatus {
    fn default() -> Self {
        Self::Draft
    }
}

/// 델타 타입 (변경 종류)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DeltaType {
    /// 추가됨
    Added,
    /// 수정됨
    Modified,
    /// 삭제됨
    Removed,
}

impl DeltaType {
    pub fn icon(&self) -> &'static str {
        match self {
            Self::Added => "+",
            Self::Modified => "~",
            Self::Removed => "-",
        }
    }

    pub fn color(&self) -> colored::Color {
        match self {
            Self::Added => colored::Color::Green,
            Self::Modified => colored::Color::Yellow,
            Self::Removed => colored::Color::Red,
        }
    }
}

/// 델타 항목 (개별 변경)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaItem {
    /// 델타 타입
    pub delta_type: DeltaType,
    /// 스펙 ID
    pub spec_id: String,
    /// 요구사항 ID (선택)
    pub requirement_id: Option<String>,
    /// 파일 경로
    pub file_path: String,
    /// 변경 전 내용 (삭제/수정 시)
    pub before: Option<String>,
    /// 변경 후 내용 (추가/수정 시)
    pub after: Option<String>,
}

impl DeltaItem {
    /// 추가 델타 생성
    pub fn added(spec_id: &str, file_path: &str, content: &str) -> Self {
        Self {
            delta_type: DeltaType::Added,
            spec_id: spec_id.to_string(),
            requirement_id: None,
            file_path: file_path.to_string(),
            before: None,
            after: Some(content.to_string()),
        }
    }

    /// 수정 델타 생성
    pub fn modified(spec_id: &str, file_path: &str, before: &str, after: &str) -> Self {
        Self {
            delta_type: DeltaType::Modified,
            spec_id: spec_id.to_string(),
            requirement_id: None,
            file_path: file_path.to_string(),
            before: Some(before.to_string()),
            after: Some(after.to_string()),
        }
    }

    /// 삭제 델타 생성
    pub fn removed(spec_id: &str, file_path: &str, content: &str) -> Self {
        Self {
            delta_type: DeltaType::Removed,
            spec_id: spec_id.to_string(),
            requirement_id: None,
            file_path: file_path.to_string(),
            before: Some(content.to_string()),
            after: None,
        }
    }
}

/// 변경 제안서
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeProposal {
    /// 변경 ID (CHG-001 형식)
    pub id: String,
    /// 제목
    pub title: String,
    /// 설명
    pub description: String,
    /// 상태
    #[serde(default)]
    pub status: ChangeStatus,
    /// 작성자
    pub author: String,
    /// 영향받는 스펙 ID 목록
    #[serde(default)]
    pub affected_specs: Vec<String>,
    /// 영향받는 도메인 ID 목록
    #[serde(default)]
    pub affected_domains: Vec<String>,
    /// 델타 목록
    #[serde(default)]
    pub deltas: Vec<DeltaItem>,
    /// 변경 이유
    pub reason: String,
    /// 영향도 설명
    pub impact: String,
    /// 생성 시간
    pub created_at: String,
    /// 수정 시간
    pub updated_at: String,
    /// 상태 변경 이력
    #[serde(default)]
    pub status_history: Vec<StatusChange>,
}

/// 상태 변경 이력
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusChange {
    /// 이전 상태
    pub from: ChangeStatus,
    /// 새 상태
    pub to: ChangeStatus,
    /// 메시지
    pub message: Option<String>,
    /// 변경 시간
    pub timestamp: String,
}

impl ChangeProposal {
    /// 새 변경 제안 생성
    pub fn new(id: &str, title: &str, reason: &str) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        Self {
            id: id.to_string(),
            title: title.to_string(),
            description: String::new(),
            status: ChangeStatus::Draft,
            author: std::env::var("USER")
                .or_else(|_| std::env::var("USERNAME"))
                .unwrap_or_else(|_| "unknown".to_string()),
            affected_specs: Vec::new(),
            affected_domains: Vec::new(),
            deltas: Vec::new(),
            reason: reason.to_string(),
            impact: String::new(),
            created_at: now.clone(),
            updated_at: now,
            status_history: Vec::new(),
        }
    }

    /// 스펙 추가
    pub fn add_spec(&mut self, spec_id: &str) {
        if !self.affected_specs.contains(&spec_id.to_string()) {
            self.affected_specs.push(spec_id.to_string());
            self.touch();
        }
    }

    /// 스펙 제거
    pub fn remove_spec(&mut self, spec_id: &str) {
        self.affected_specs.retain(|s| s != spec_id);
        self.touch();
    }

    /// 도메인 추가
    pub fn add_domain(&mut self, domain_id: &str) {
        if !self.affected_domains.contains(&domain_id.to_string()) {
            self.affected_domains.push(domain_id.to_string());
            self.touch();
        }
    }

    /// 델타 추가
    pub fn add_delta(&mut self, delta: DeltaItem) {
        self.deltas.push(delta);
        self.touch();
    }

    /// 상태 변경
    pub fn set_status(&mut self, new_status: ChangeStatus, message: Option<String>) -> Result<(), String> {
        if !self.status.can_transition_to(&new_status) {
            return Err(format!(
                "상태 전이 불가: {} → {}",
                self.status.as_str(),
                new_status.as_str()
            ));
        }

        let change = StatusChange {
            from: self.status.clone(),
            to: new_status.clone(),
            message,
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        self.status_history.push(change);
        self.status = new_status;
        self.touch();

        Ok(())
    }

    /// 수정 시간 갱신
    fn touch(&mut self) {
        self.updated_at = chrono::Utc::now().to_rfc3339();
    }
}

/// 변경 요약
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeSummary {
    pub id: String,
    pub title: String,
    pub status: ChangeStatus,
    pub author: String,
    pub specs_count: usize,
    pub deltas_count: usize,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&ChangeProposal> for ChangeSummary {
    fn from(proposal: &ChangeProposal) -> Self {
        Self {
            id: proposal.id.clone(),
            title: proposal.title.clone(),
            status: proposal.status.clone(),
            author: proposal.author.clone(),
            specs_count: proposal.affected_specs.len(),
            deltas_count: proposal.deltas.len(),
            created_at: proposal.created_at.clone(),
            updated_at: proposal.updated_at.clone(),
        }
    }
}
