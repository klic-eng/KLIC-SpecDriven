//! Claude Code 자동 컨텍스트 주입 훅
//!
//! 세션 시작/질문/종료 시 자동으로 컨텍스트를 주입합니다.

use crate::muse::claude::MuseSkill;
use anyhow::Result;
use std::path::Path;

/// Claude Code 세션 시작 시 자동 호출되는 훅
pub fn on_session_start(project_root: &Path) -> Result<String> {
    let muse_path = project_root.join(".gido").join("muse");

    if !muse_path.exists() {
        return Ok(String::new());
    }

    let skill = MuseSkill::new(muse_path)
        .map_err(|e| anyhow::anyhow!("Failed to create MuseSkill: {}", e))?;

    // SOUL + MEMORY만 주입 (빠름)
    Ok(skill.inject_context(None))
}

/// 질문 시 관련 컨텍스트 주입
pub fn on_query(
    project_root: &Path,
    query: &str,
) -> Result<String> {
    let muse_path = project_root.join(".gido").join("muse");

    if !muse_path.exists() {
        return Ok(String::new());
    }

    let skill = MuseSkill::new(muse_path)
        .map_err(|e| anyhow::anyhow!("Failed to create MuseSkill: {}", e))?;

    // 관련 패턴/본능까지 주입
    Ok(skill.inject_context(Some(query)))
}

/// 세션 종료 시 요약 저장
pub fn on_session_end(
    project_root: &Path,
    session_summary: &SessionSummary,
) -> Result<()> {
    let muse_path = project_root.join(".gido").join("muse");
    let heartbeat_path = muse_path.join("heartbeat.md");

    // Heartbeat에 추가
    let entry = format!(
        "\n## {}\n\nTasks: {}\nProblems: {}\nLearnings: {}\n",
        chrono::Utc::now().format("%Y-%m-%d %H:%M"),
        session_summary.tasks.join(", "),
        session_summary.problems.join(", "),
        session_summary.learnings.join(", ")
    );

    // 기존 내용이 있으면 추가, 없으면 새로 생성
    if heartbeat_path.exists() {
        let mut content = std::fs::read_to_string(&heartbeat_path)?;
        content.push_str(&entry);
        std::fs::write(&heartbeat_path, content)?;
    } else {
        // 디렉토리 생성
        if let Some(parent) = heartbeat_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&heartbeat_path, entry)?;
    }

    Ok(())
}

/// 세션 요약
#[derive(Debug, Clone)]
pub struct SessionSummary {
    pub tasks: Vec<String>,
    pub problems: Vec<String>,
    pub learnings: Vec<String>,
}

impl SessionSummary {
    /// 빈 요약 생성
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            problems: Vec::new(),
            learnings: Vec::new(),
        }
    }

    /// 태스크 추가
    pub fn add_task(&mut self, task: impl Into<String>) {
        self.tasks.push(task.into());
    }

    /// 문제 추가
    pub fn add_problem(&mut self, problem: impl Into<String>) {
        self.problems.push(problem.into());
    }

    /// 학습 내용 추가
    pub fn add_learning(&mut self, learning: impl Into<String>) {
        self.learnings.push(learning.into());
    }
}

impl Default for SessionSummary {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_summary() {
        let mut summary = SessionSummary::new();
        summary.add_task("Write tests");
        summary.add_problem("Build failed");
        summary.add_learning("TDD is important");

        assert_eq!(summary.tasks.len(), 1);
        assert_eq!(summary.problems.len(), 1);
        assert_eq!(summary.learnings.len(), 1);
    }

    #[test]
    fn test_session_summary_default() {
        let summary = SessionSummary::default();
        assert!(summary.tasks.is_empty());
        assert!(summary.problems.is_empty());
        assert!(summary.learnings.is_empty());
    }
}
