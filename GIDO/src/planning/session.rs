use serde::{Deserialize, Serialize};

use super::index::SessionStatus;

/// 작업 액션
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WorkAction {
    Started,
    Completed,
    Blocked,
    Skipped,
}

/// 작업 기록
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkEntry {
    pub task_id: String,
    pub action: WorkAction,
    pub timestamp: String,
}

/// 세션 파일
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionFile {
    pub id: String,
    pub plan_id: String,
    pub started: String,
    pub ended: Option<String>,
    pub status: SessionStatus,
    pub work_done: Vec<WorkEntry>,
    pub learnings: Vec<String>,
    pub decisions: Vec<String>,
    pub issues: Vec<String>,
}

impl SessionFile {
    pub fn new(id: &str, plan_id: &str) -> Self {
        Self {
            id: id.to_string(),
            plan_id: plan_id.to_string(),
            started: chrono::Utc::now()
                .format("%Y-%m-%dT%H:%M:%SZ")
                .to_string(),
            ended: None,
            status: SessionStatus::Active,
            work_done: Vec::new(),
            learnings: Vec::new(),
            decisions: Vec::new(),
            issues: Vec::new(),
        }
    }

    pub fn add_work(&mut self, task_id: &str, action: WorkAction) {
        self.work_done.push(WorkEntry {
            task_id: task_id.to_string(),
            action,
            timestamp: chrono::Utc::now()
                .format("%Y-%m-%dT%H:%M:%SZ")
                .to_string(),
        });
    }

    pub fn add_learning(&mut self, learning: &str) {
        self.learnings.push(learning.to_string());
    }

    pub fn add_decision(&mut self, decision: &str) {
        self.decisions.push(decision.to_string());
    }

    pub fn add_issue(&mut self, issue: &str) {
        self.issues.push(issue.to_string());
    }

    pub fn end(&mut self) {
        self.ended = Some(
            chrono::Utc::now()
                .format("%Y-%m-%dT%H:%M:%SZ")
                .to_string(),
        );
        self.status = SessionStatus::Ended;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_file_new() {
        let session = SessionFile::new("sess-1", "plan-1");
        assert_eq!(session.id, "sess-1");
        assert_eq!(session.plan_id, "plan-1");
        assert_eq!(session.status, SessionStatus::Active);
        assert!(session.work_done.is_empty());
    }

    #[test]
    fn test_session_add_work() {
        let mut session = SessionFile::new("sess-1", "plan-1");
        session.add_work("G-SFR-001", WorkAction::Completed);
        assert_eq!(session.work_done.len(), 1);
        assert_eq!(session.work_done[0].task_id, "G-SFR-001");
    }

    #[test]
    fn test_session_add_learning() {
        let mut session = SessionFile::new("sess-1", "plan-1");
        session.add_learning("Rust async 패턴에서 tokio::join! 권장");
        assert_eq!(session.learnings.len(), 1);
    }

    #[test]
    fn test_session_end() {
        let mut session = SessionFile::new("sess-1", "plan-1");
        session.end();
        assert_eq!(session.status, SessionStatus::Ended);
        assert!(session.ended.is_some());
    }
}
