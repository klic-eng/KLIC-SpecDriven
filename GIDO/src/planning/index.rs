use serde::{Deserialize, Serialize};

use super::types::{PlanMeta, PlanStatus, Tier};

/// 최근 세션 최대 보관 수
const MAX_RECENT_SESSIONS: usize = 10;

/// 플랜 인덱스 항목
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanIndexEntry {
    pub id: String,
    pub title: String,
    pub spec_ref: String,
    pub status: PlanStatus,
    pub tier: Tier,
    pub progress: f32,
    pub checksum: String,
    pub session_count: u32,
    pub active_task: Option<String>,
}

impl PlanIndexEntry {
    pub fn from_meta(meta: &PlanMeta) -> Self {
        Self {
            id: meta.id.clone(),
            title: meta.title.clone(),
            spec_ref: meta.spec_ref.clone(),
            status: meta.status,
            tier: meta.tier,
            progress: meta.progress,
            checksum: meta.checksum.clone(),
            session_count: meta.session_count,
            active_task: meta.active_task.clone(),
        }
    }
}

/// 세션 상태
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
pub enum SessionStatus {
    #[default]
    Active,
    Idle,
    Ended,
}

/// 세션 인덱스 항목
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionEntry {
    pub id: String,
    pub plan_id: String,
    pub started: String,
    pub status: SessionStatus,
}

/// 세션 인덱스
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionIndex {
    pub active: Vec<SessionEntry>,
    pub recent: Vec<SessionEntry>,
}

/// 플랜 통계 (plans 배열에서 자동 계산 — 직렬화 대상 아님)
#[derive(Debug, Clone, Default)]
pub struct PlanStats {
    pub total_plans: u32,
    pub active_plans: u32,
    pub completed_plans: u32,
}

/// 플랜 인덱스
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanIndex {
    pub version: String,
    pub updated: String,
    pub plans: Vec<PlanIndexEntry>,
    pub sessions: SessionIndex,
}

impl Default for PlanIndex {
    fn default() -> Self {
        Self {
            version: "1.0".to_string(),
            updated: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
            plans: Vec::new(),
            sessions: SessionIndex::default(),
        }
    }
}

impl PlanIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// stats를 plans 배열에서 자동 계산 (drift 방지)
    pub fn stats(&self) -> PlanStats {
        PlanStats {
            total_plans: self.plans.len() as u32,
            active_plans: self
                .plans
                .iter()
                .filter(|p| matches!(p.status, PlanStatus::InProgress))
                .count() as u32,
            completed_plans: self
                .plans
                .iter()
                .filter(|p| matches!(p.status, PlanStatus::Completed))
                .count() as u32,
        }
    }

    pub fn add_plan(&mut self, entry: PlanIndexEntry) {
        self.plans.push(entry);
        self.touch();
    }

    pub fn remove_plan(&mut self, id: &str) -> Option<PlanIndexEntry> {
        if let Some(pos) = self.plans.iter().position(|p| p.id == id) {
            let entry = self.plans.remove(pos);
            self.touch();
            return Some(entry);
        }
        None
    }

    pub fn find_plan(&self, id: &str) -> Option<&PlanIndexEntry> {
        self.plans.iter().find(|p| p.id == id)
    }

    pub fn add_session(&mut self, entry: SessionEntry) {
        self.sessions.active.push(entry);
        self.touch();
    }

    pub fn end_session(&mut self, session_id: &str) {
        if let Some(pos) = self.sessions.active.iter().position(|s| s.id == session_id) {
            let mut session = self.sessions.active.remove(pos);
            session.status = SessionStatus::Ended;
            self.sessions.recent.push(session);
            if self.sessions.recent.len() > MAX_RECENT_SESSIONS {
                self.sessions.recent.remove(0);
            }
            self.touch();
        }
    }

    pub(crate) fn touch(&mut self) {
        self.updated = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plan_index_new() {
        let index = PlanIndex::new();
        assert_eq!(index.version, "1.0");
        assert!(index.plans.is_empty());
    }

    #[test]
    fn test_plan_index_add_plan() {
        let mut index = PlanIndex::new();
        let entry = PlanIndexEntry {
            id: "plan-1".to_string(),
            title: "Test Plan".to_string(),
            spec_ref: "test-spec".to_string(),
            status: PlanStatus::Draft,
            tier: Tier::Mvp,
            progress: 0.0,
            checksum: "abcd1234".to_string(),
            session_count: 0,
            active_task: None,
        };

        index.add_plan(entry);
        assert_eq!(index.plans.len(), 1);
        assert_eq!(index.stats().total_plans, 1);
    }

    #[test]
    fn test_plan_index_find_plan() {
        let mut index = PlanIndex::new();
        let entry = PlanIndexEntry {
            id: "plan-1".to_string(),
            title: "Test Plan".to_string(),
            spec_ref: "test-spec".to_string(),
            status: PlanStatus::Draft,
            tier: Tier::Mvp,
            progress: 0.0,
            checksum: "abcd1234".to_string(),
            session_count: 0,
            active_task: None,
        };

        index.add_plan(entry);
        let found = index.find_plan("plan-1");
        assert!(found.is_some());
        assert_eq!(found.unwrap().title, "Test Plan");
    }

    #[test]
    fn test_plan_index_remove_plan() {
        let mut index = PlanIndex::new();
        let entry = PlanIndexEntry {
            id: "plan-1".to_string(),
            title: "Test Plan".to_string(),
            spec_ref: "test-spec".to_string(),
            status: PlanStatus::Draft,
            tier: Tier::Mvp,
            progress: 0.0,
            checksum: "abcd1234".to_string(),
            session_count: 0,
            active_task: None,
        };

        index.add_plan(entry);
        let removed = index.remove_plan("plan-1");
        assert!(removed.is_some());
        assert!(index.plans.is_empty());
    }

    #[test]
    fn test_session_index_default() {
        let session_index = SessionIndex::default();
        assert!(session_index.active.is_empty());
        assert!(session_index.recent.is_empty());
    }

    #[test]
    fn test_end_session_moves_to_recent() {
        let mut index = PlanIndex::new();
        let session = SessionEntry {
            id: "sess-1".to_string(),
            plan_id: "plan-1".to_string(),
            started: "2026-02-24T00:00:00Z".to_string(),
            status: SessionStatus::Active,
        };
        index.add_session(session);
        assert_eq!(index.sessions.active.len(), 1);

        index.end_session("sess-1");
        assert!(index.sessions.active.is_empty());
        assert_eq!(index.sessions.recent.len(), 1);
        assert_eq!(index.sessions.recent[0].status, SessionStatus::Ended);
    }

    #[test]
    fn test_end_session_nonexistent_is_noop() {
        let mut index = PlanIndex::new();
        index.end_session("nonexistent");
        assert!(index.sessions.active.is_empty());
        assert!(index.sessions.recent.is_empty());
    }

    #[test]
    fn test_recent_sessions_capped() {
        let mut index = PlanIndex::new();
        // Add and end 12 sessions (MAX_RECENT_SESSIONS = 10)
        for i in 0..12 {
            let session = SessionEntry {
                id: format!("sess-{}", i),
                plan_id: "plan-1".to_string(),
                started: "2026-02-24T00:00:00Z".to_string(),
                status: SessionStatus::Active,
            };
            index.add_session(session);
            index.end_session(&format!("sess-{}", i));
        }
        assert_eq!(index.sessions.recent.len(), 10);
        // Oldest sessions should be evicted
        assert_eq!(index.sessions.recent[0].id, "sess-2");
    }

    #[test]
    fn test_stats_auto_calculation() {
        let mut index = PlanIndex::new();
        let draft = PlanIndexEntry {
            id: "p1".to_string(),
            title: "".to_string(),
            spec_ref: "".to_string(),
            status: PlanStatus::Draft,
            tier: Tier::Mvp,
            progress: 0.0,
            checksum: "".to_string(),
            session_count: 0,
            active_task: None,
        };
        let active = PlanIndexEntry {
            id: "p2".to_string(),
            title: "".to_string(),
            spec_ref: "".to_string(),
            status: PlanStatus::InProgress,
            tier: Tier::Mvp,
            progress: 0.5,
            checksum: "".to_string(),
            session_count: 1,
            active_task: None,
        };
        index.add_plan(draft);
        index.add_plan(active);

        let stats = index.stats();
        assert_eq!(stats.total_plans, 2);
        assert_eq!(stats.active_plans, 1);
        assert_eq!(stats.completed_plans, 0);
    }
}
