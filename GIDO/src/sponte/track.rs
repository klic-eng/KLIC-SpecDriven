use std::path::{Path, PathBuf};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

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
        sponte_root.join(format!("{}-{}", self.as_str(), project))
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
        self.base_dir(sponte_root, project).join("experiments.jsonl")
    }

    pub fn strategies_path(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project).join("strategies.jsonl")
    }

    pub fn strategy_log_path(&self, sponte_root: &Path, project: &str) -> PathBuf {
        self.base_dir(sponte_root, project).join("strategy-log.jsonl")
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
