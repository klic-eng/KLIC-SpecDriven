use serde::{Deserialize, Serialize};

/// 플랜 상태
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PlanStatus {
    Draft,
    Review,
    Approved,
    InProgress,
    Completed,
    Blocked,
}

impl Default for PlanStatus {
    fn default() -> Self {
        Self::Draft
    }
}

/// 티어 (reverse/types.rs의 RequirementTier와 동일 값이나 Serialize/Deserialize 포함)
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Tier {
    Mvp,
    Core,
    Product,
    Rfp,
}

impl Default for Tier {
    fn default() -> Self {
        Self::Mvp
    }
}

/// 세션 락
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionLock {
    pub holder: String,
    pub acquired_at: String,
    pub expires_at: String,
}

/// 플랜 메타데이터
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanMeta {
    pub id: String,
    pub title: String,
    pub version: String,
    pub status: PlanStatus,
    pub created: String,
    pub updated: String,
    pub tags: Vec<String>,
    pub spec_ref: String,
    pub tier: Tier,
    pub progress: f32,
    pub active_task: Option<String>,
    pub checksum: String,
    pub session_id: Option<String>,
    pub session_count: u32,
    pub lock: Option<SessionLock>,
}

impl PlanMeta {
    pub fn new(id: &str, spec_ref: &str) -> Self {
        let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        Self {
            id: id.to_string(),
            title: id.to_string(),
            version: "1.0.0".to_string(),
            status: PlanStatus::Draft,
            created: now.clone(),
            updated: now,
            tags: Vec::new(),
            spec_ref: spec_ref.to_string(),
            tier: Tier::Mvp,
            progress: 0.0,
            active_task: None,
            checksum: String::new(),
            session_id: None,
            session_count: 0,
            lock: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plan_meta_new() {
        let meta = PlanMeta::new("plan-auth-20260224", "user-auth");
        assert_eq!(meta.id, "plan-auth-20260224");
        assert_eq!(meta.spec_ref, "user-auth");
        assert_eq!(meta.status, PlanStatus::Draft);
        assert_eq!(meta.progress, 0.0);
    }

    #[test]
    fn test_plan_status_default() {
        let status = PlanStatus::default();
        assert_eq!(status, PlanStatus::Draft);
    }

    #[test]
    fn test_tier_default() {
        let tier = Tier::default();
        assert_eq!(tier, Tier::Mvp);
    }
}
