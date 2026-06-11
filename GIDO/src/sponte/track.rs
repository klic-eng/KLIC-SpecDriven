use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
pub enum Track {
    Spec,
    Code,
    Policy,
}

impl Track {
    pub fn as_str(&self) -> &'static str {
        match self {
            Track::Spec => "spec",
            Track::Code => "code",
            Track::Policy => "policy",
        }
    }

    pub fn base_dir(&self, sponte_root: &Path, project: &str) -> PathBuf {
        sponte_root.join(format!("{}-{}", self.as_str(), safe_project_key(project)))
    }

    pub fn backups_dir(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project).join("backups")
    }

    pub fn memory_path(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project).join("memory.md")
    }

    pub fn session_path(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project).join("session.md")
    }

    pub fn metric_path(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project).join("metric.toml")
    }

    pub fn goal_path(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project).join("goal.md")
    }

    pub fn experiments_path(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project)
            .join("experiments.jsonl")
    }

    pub fn strategies_path(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project).join("strategies.jsonl")
    }

    pub fn strategy_log_path(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project)
            .join("strategy-log.jsonl")
    }

    pub fn meta_path(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project).join("meta.toml")
    }

    pub fn queue_dir(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project).join("queue")
    }

    pub fn worktrees_dir(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project).join("worktrees")
    }

    pub fn lock_path(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project).join(".lock")
    }
}

fn safe_project_key(project: &str) -> String {
    let mut key = String::new();
    let mut last_was_dash = false;

    for ch in project.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            key.push(ch.to_ascii_lowercase());
            last_was_dash = false;
        } else if !last_was_dash {
            key.push('-');
            last_was_dash = true;
        }

        if key.len() >= 96 {
            break;
        }
    }

    let key = key.trim_matches('-');
    if key.is_empty() {
        "project".to_string()
    } else {
        key.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_dir_sanitizes_project_path_syntax() {
        let root = Path::new("/tmp/sponte");

        assert_eq!(
            Track::Code.base_dir(root, "../outside"),
            root.join("code-outside")
        );
        assert_eq!(
            Track::Spec.base_dir(root, "nested/project"),
            root.join("spec-nested-project")
        );
        assert_eq!(
            Track::Policy.base_dir(root, "정책"),
            root.join("policy-project")
        );
    }
}
