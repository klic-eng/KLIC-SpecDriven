use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerTask {
    pub worker_id: u32,
    pub round: u32,
    pub hypothesis: String,
    pub worktree_path: PathBuf,
    pub metric_config_path: PathBuf,
    pub goal_md: String,
    pub pre_commit_hash: String,
    pub best_value: Option<f64>,
    pub previous_value: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerResult {
    pub worker_id: u32,
    pub round: u32,
    pub verdict: String, // "KEEP" | "DISCARD" | "CRASH"
    pub metric_value: f64,
    pub hypothesis: String,
    pub belief_update_text: String,
    pub commit_hash: String,
    pub error: Option<String>,
}

pub struct Queue {
    pub queue_dir: PathBuf,
}

impl Queue {
    /// Create a new Queue backed by `queue_dir`, creating it if it doesn't exist.
    pub fn new(queue_dir: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(queue_dir)
            .map_err(|e| format!("Failed to create queue dir {:?}: {}", queue_dir, e))?;
        Ok(Queue {
            queue_dir: queue_dir.to_path_buf(),
        })
    }

    fn task_path(&self, worker_id: u32) -> PathBuf {
        self.queue_dir.join(format!("w{}.task.json", worker_id))
    }

    fn result_path(&self, worker_id: u32) -> PathBuf {
        self.queue_dir.join(format!("w{}.result.json", worker_id))
    }

    /// Write a task file for the given worker (direct write, no temp+rename).
    pub fn submit_task(&self, task: &WorkerTask) -> Result<(), String> {
        let json = serde_json::to_string(task)
            .map_err(|e| format!("Failed to serialize task: {}", e))?;
        std::fs::write(self.task_path(task.worker_id), json)
            .map_err(|e| format!("Failed to write task file: {}", e))?;
        Ok(())
    }

    /// Read a task file for the given worker. Returns None if the file does not exist.
    pub fn poll_task(&self, worker_id: u32) -> Result<Option<WorkerTask>, String> {
        let path = self.task_path(worker_id);
        if !path.exists() {
            return Ok(None);
        }
        let data = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read task file {:?}: {}", path, e))?;
        let task: WorkerTask = serde_json::from_str(&data)
            .map_err(|e| format!("Failed to deserialize task: {}", e))?;
        Ok(Some(task))
    }

    /// Write a result file and remove the corresponding task file.
    pub fn submit_result(&self, result: &WorkerResult) -> Result<(), String> {
        let json = serde_json::to_string(result)
            .map_err(|e| format!("Failed to serialize result: {}", e))?;
        std::fs::write(self.result_path(result.worker_id), json)
            .map_err(|e| format!("Failed to write result file: {}", e))?;
        // Remove the task file if present (best-effort).
        let task_path = self.task_path(result.worker_id);
        if task_path.exists() {
            let _ = std::fs::remove_file(&task_path);
        }
        Ok(())
    }

    /// Poll result files for all `worker_ids` until all are present or `timeout_secs` elapses.
    /// Returns whatever results were collected (may be fewer than requested on timeout).
    pub fn collect_results(
        &self,
        worker_ids: &[u32],
        timeout_secs: u64,
    ) -> Result<Vec<WorkerResult>, String> {
        let deadline = Instant::now() + Duration::from_secs(timeout_secs);
        let mut remaining: Vec<u32> = worker_ids.to_vec();
        let mut collected: Vec<WorkerResult> = Vec::new();

        loop {
            let mut still_waiting: Vec<u32> = Vec::new();
            for &id in &remaining {
                let path = self.result_path(id);
                if path.exists() {
                    match std::fs::read_to_string(&path) {
                        Ok(data) => match serde_json::from_str::<WorkerResult>(&data) {
                            Ok(result) => collected.push(result),
                            Err(e) => {
                                return Err(format!("Failed to deserialize result for worker {}: {}", id, e))
                            }
                        },
                        Err(e) => {
                            return Err(format!("Failed to read result file for worker {}: {}", id, e))
                        }
                    }
                } else {
                    still_waiting.push(id);
                }
            }
            remaining = still_waiting;

            if remaining.is_empty() {
                break;
            }
            if Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(500));
        }

        Ok(collected)
    }

    /// Remove all `.task.json` and `.result.json` files in the queue directory.
    pub fn cleanup(&self) -> Result<(), String> {
        let entries = std::fs::read_dir(&self.queue_dir)
            .map_err(|e| format!("Failed to read queue dir: {}", e))?;
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.ends_with(".task.json") || name.ends_with(".result.json") {
                    std::fs::remove_file(&path)
                        .map_err(|e| format!("Failed to remove {:?}: {}", path, e))?;
                }
            }
        }
        Ok(())
    }

    /// Write a `shutdown` sentinel file in the queue directory.
    pub fn shutdown(&self) -> Result<(), String> {
        let sentinel = self.queue_dir.join("shutdown");
        std::fs::write(&sentinel, b"")
            .map_err(|e| format!("Failed to write shutdown sentinel: {}", e))?;
        Ok(())
    }
}
