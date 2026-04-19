use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use super::veritas::Verdict;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentResult {
    pub experiment_id: String,
    pub track: String,
    pub timestamp: String,
    pub description: String,
    pub metric_value: f64,
    pub status: Verdict,
    pub commit_hash: String,
    pub reasoning_quality: f64,
    pub wasted_attempts: u32,
    pub belief_changes: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changes: Option<Vec<SpecChange>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guard_results: Option<Vec<GuardSnapshot>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkpoint_results: Option<Vec<super::checkpoints::CheckpointResult>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardSnapshot {
    pub name: String,
    pub value: f64,
    pub passed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecChange {
    pub req_id: String,
    pub before: Option<String>,
    pub after: Option<String>,
    pub reason: String,
    pub category: String,
}

pub fn append_result(path: &Path, result: &ExperimentResult) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("results 디렉토리 생성 실패: {e}"))?;
    }

    let json = serde_json::to_string(result)
        .map_err(|e| format!("결과 직렬화 실패: {e}"))?;

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("results 파일 열기 실패: {e}"))?;

    writeln!(file, "{json}")
        .map_err(|e| format!("results 쓰기 실패: {e}"))?;

    Ok(())
}

pub fn load_results(path: &Path) -> Result<Vec<ExperimentResult>, String> {
    if !path.exists() {
        return Ok(vec![]);
    }

    let content = fs::read_to_string(path)
        .map_err(|e| format!("results 읽기 실패: {e}"))?;

    content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            serde_json::from_str(line)
                .map_err(|e| format!("JSONL 파싱 실패: {e}"))
        })
        .collect()
}
