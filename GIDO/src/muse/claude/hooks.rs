//! Claude Code 자동 컨텍스트 주입 훅
//!
//! 세션 시작/질문/종료 시 자동으로 컨텍스트를 주입합니다.

use crate::muse::claude::MuseSkill;
use anyhow::Result;
use std::path::Path;

/// Claude Code 세션 시작 시 자동 호출되는 훅
pub fn on_session_start(project_root: &Path) -> Result<String> {
    let muse_path = project_root.join(".gido").join("muse");

    if !is_real_dir(&muse_path) {
        return Ok(String::new());
    }

    let skill = MuseSkill::new(muse_path)
        .map_err(|e| anyhow::anyhow!("Failed to create MuseSkill: {}", e))?;

    // SOUL + MEMORY만 주입 (빠름)
    Ok(skill.inject_context(None))
}

/// 질문 시 관련 컨텍스트 주입
pub fn on_query(project_root: &Path, query: &str) -> Result<String> {
    let muse_path = project_root.join(".gido").join("muse");

    if !is_real_dir(&muse_path) {
        return Ok(String::new());
    }

    let skill = MuseSkill::new(muse_path)
        .map_err(|e| anyhow::anyhow!("Failed to create MuseSkill: {}", e))?;

    // 관련 패턴/본능까지 주입
    Ok(skill.inject_context(Some(query)))
}

/// 세션 종료 시 요약 저장
pub fn on_session_end(project_root: &Path, session_summary: &SessionSummary) -> Result<()> {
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
    if path_exists_no_follow(&heartbeat_path) {
        if !is_real_file(&heartbeat_path) {
            return Err(anyhow::anyhow!(
                "heartbeat path is not a real file: {}",
                heartbeat_path.display()
            ));
        }
        let mut content = std::fs::read_to_string(&heartbeat_path)?;
        content.push_str(&entry);
        std::fs::write(&heartbeat_path, content)?;
    } else {
        // 디렉토리 생성
        if let Some(parent) = heartbeat_path.parent() {
            ensure_real_dir(parent)?;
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

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn ensure_real_dir(path: &Path) -> Result<()> {
    if path_exists_no_follow(path) {
        if is_real_dir(path) {
            return Ok(());
        }
        return Err(anyhow::anyhow!(
            "path is not a real directory: {}",
            path.display()
        ));
    }

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        ensure_real_dir(parent)?;
    }
    std::fs::create_dir(path)?;
    Ok(())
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

    #[cfg(unix)]
    #[test]
    fn on_session_end_rejects_symlinked_heartbeat() {
        let dir = tempfile::TempDir::new().unwrap();
        let muse_dir = dir.path().join(".gido").join("muse");
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::create_dir_all(&muse_dir).unwrap();
        std::fs::write(outside.path(), "outside").unwrap();
        std::os::unix::fs::symlink(outside.path(), muse_dir.join("heartbeat.md")).unwrap();

        let mut summary = SessionSummary::new();
        summary.add_task("task");

        assert!(on_session_end(dir.path(), &summary).is_err());
        assert_eq!(std::fs::read_to_string(outside.path()).unwrap(), "outside");
    }
}
