use std::path::{Path, PathBuf};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
pub enum Track {
    Spec,
    Code,
}

impl Track {
    pub fn as_str(&self) -> &'static str {
        match self {
            Track::Spec => "spec",
            Track::Code => "code",
        }
    }

    pub fn base_dir(&self, sponte_root: &Path) -> PathBuf {
        sponte_root.join(self.as_str())
    }

    pub fn results_dir(&self, sponte_root: &Path) -> PathBuf {
        self.base_dir(sponte_root).join("results")
    }

    pub fn backups_dir(&self, sponte_root: &Path) -> PathBuf {
        self.base_dir(sponte_root).join("backups")
    }

    pub fn mem_path(&self, sponte_root: &Path) -> PathBuf {
        self.base_dir(sponte_root).join("mem.md")
    }

    pub fn session_path(&self, sponte_root: &Path) -> PathBuf {
        self.base_dir(sponte_root).join("session.md")
    }

    pub fn metric_definition_path(&self, sponte_root: &Path) -> PathBuf {
        self.base_dir(sponte_root).join("eval").join("metric_definition.toml")
    }

    pub fn program_path(&self, sponte_root: &Path) -> PathBuf {
        self.base_dir(sponte_root).join("strategy").join("program.md")
    }

    pub fn experiment_results_path(&self, sponte_root: &Path) -> PathBuf {
        self.results_dir(sponte_root).join("experiment_results.jsonl")
    }

    pub fn strategy_results_path(&self, sponte_root: &Path) -> PathBuf {
        self.results_dir(sponte_root).join("strategy_results.jsonl")
    }

    pub fn strategy_log_path(&self, sponte_root: &Path) -> PathBuf {
        self.base_dir(sponte_root).join("strategy").join("strategy_log.jsonl")
    }

    pub fn meta_eval_path(&self, sponte_root: &Path) -> PathBuf {
        self.base_dir(sponte_root).join("meta_eval").join("meta_eval.toml")
    }
}
