//! Git Worktree Manager for Sponte Parallel Workers
//!
//! Creates and manages isolated git worktrees for parallel experiment workers.
//! Each worker gets its own worktree directory (`worktrees/w{id}`) and branch
//! (`sponte-w{id}`), allowing independent file modifications without conflicts.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Manages git worktrees for Sponte parallel experiment workers.
pub struct WorktreeManager {
    project_root: PathBuf,
    worktrees_dir: PathBuf,
}

/// Information about a single worktree.
pub struct WorktreeInfo {
    pub worker_id: u32,
    pub path: PathBuf,
    pub branch: String,
}

impl WorktreeManager {
    /// Create a new WorktreeManager.
    ///
    /// # Arguments
    /// * `project_root` - The root of the git repository (where `.git/` lives).
    /// * `worktrees_dir` - Directory where worktree subdirectories will be created.
    pub fn new(project_root: &Path, worktrees_dir: &Path) -> Self {
        Self {
            project_root: project_root.to_path_buf(),
            worktrees_dir: worktrees_dir.to_path_buf(),
        }
    }

    /// Create a worktree for the given worker id.
    ///
    /// Runs `git worktree add {worktrees_dir}/w{id} -B sponte-w{id} HEAD`.
    /// The `-B` flag forces branch creation/reset, making this re-entrant.
    /// Creates `worktrees_dir` if it does not exist.
    pub fn create(&self, worker_id: u32) -> Result<WorktreeInfo, String> {
        // Ensure the parent directory exists
        if !self.worktrees_dir.exists() {
            fs::create_dir_all(&self.worktrees_dir)
                .map_err(|e| format!("Failed to create worktrees dir: {e}"))?;
        }

        let branch = format!("sponte-w{worker_id}");
        let wt_path = self.worktrees_dir.join(format!("w{worker_id}"));

        // If worktree already exists, remove it first (idempotent re-creation)
        if wt_path.exists() {
            let _ = Command::new("git")
                .args(["worktree", "unlock", wt_path.to_str().unwrap_or("")])
                .current_dir(&self.project_root)
                .output();
            let _ = Command::new("git")
                .args([
                    "worktree",
                    "remove",
                    wt_path.to_str().unwrap_or(""),
                    "--force",
                ])
                .current_dir(&self.project_root)
                .output();
        }

        // Prune stale entries
        let _ = Command::new("git")
            .args(["worktree", "prune"])
            .current_dir(&self.project_root)
            .output();

        let output = Command::new("git")
            .args([
                "worktree",
                "add",
                "--lock",
                wt_path.to_str().ok_or("Invalid path")?,
                "-B",
                &branch,
                "HEAD",
            ])
            .current_dir(&self.project_root)
            .output()
            .map_err(|e| format!("Failed to run git worktree add: {e}"))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("git worktree add failed: {stderr}"));
        }

        Ok(WorktreeInfo {
            worker_id,
            path: wt_path,
            branch,
        })
    }

    /// Remove the worktree for the given worker id.
    ///
    /// Runs `git worktree remove {path} --force`, then deletes branch `sponte-w{id}`.
    pub fn remove(&self, worker_id: u32) -> Result<(), String> {
        let wt_path = self.worktrees_dir.join(format!("w{worker_id}"));
        let branch = format!("sponte-w{worker_id}");

        // Unlock before removing (--lock was used during creation)
        let _ = Command::new("git")
            .args(["worktree", "unlock", wt_path.to_str().unwrap_or("")])
            .current_dir(&self.project_root)
            .output();

        // Prune stale entries first
        let _ = Command::new("git")
            .args(["worktree", "prune"])
            .current_dir(&self.project_root)
            .output();

        // Remove worktree (--force in case of dirty state)
        let output = Command::new("git")
            .args([
                "worktree",
                "remove",
                wt_path.to_str().ok_or("Invalid path")?,
                "--force",
            ])
            .current_dir(&self.project_root)
            .output()
            .map_err(|e| format!("Failed to run git worktree remove: {e}"))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("git worktree remove failed: {stderr}"));
        }

        // Delete the branch
        let branch_output = Command::new("git")
            .args(["branch", "-D", &branch])
            .current_dir(&self.project_root)
            .output()
            .map_err(|e| format!("Failed to run git branch -D: {e}"))?;

        if !branch_output.status.success() {
            let stderr = String::from_utf8_lossy(&branch_output.stderr);
            // Non-fatal: branch may already be deleted
            eprintln!("Warning: git branch -D {branch} failed: {stderr}");
        }

        Ok(())
    }

    /// Remove all managed worktrees.
    pub fn remove_all(&self) -> Result<(), String> {
        let worktrees = self.list()?;
        for info in worktrees {
            self.remove(info.worker_id)?;
        }
        Ok(())
    }

    /// List all worktrees managed by this instance.
    ///
    /// Scans `worktrees_dir` for entries matching `w{N}` pattern.
    /// Does NOT call `git worktree list` — uses filesystem scan only.
    pub fn list(&self) -> Result<Vec<WorktreeInfo>, String> {
        if !self.worktrees_dir.exists() {
            return Ok(vec![]);
        }

        let entries = fs::read_dir(&self.worktrees_dir)
            .map_err(|e| format!("Failed to read worktrees dir: {e}"))?;

        let mut result = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| format!("Failed to read dir entry: {e}"))?;
            let name = entry.file_name();
            let name_str = name.to_string_lossy();

            // Match entries like "w1", "w2", "w42"
            if let Some(id_str) = name_str.strip_prefix('w') {
                if let Ok(worker_id) = id_str.parse::<u32>() {
                    let path = entry.path();
                    if path.is_dir() {
                        result.push(WorktreeInfo {
                            worker_id,
                            path,
                            branch: format!("sponte-w{worker_id}"),
                        });
                    }
                }
            }
        }

        // Sort by worker_id for deterministic output
        result.sort_by_key(|w| w.worker_id);
        Ok(result)
    }

    /// Reset the worktree for the given worker to a specific commit.
    ///
    /// Runs `git reset --hard {commit_hash}` inside the worktree directory.
    pub fn reset_to(&self, worker_id: u32, commit_hash: &str) -> Result<(), String> {
        let wt_path = self.worktrees_dir.join(format!("w{worker_id}"));

        if !wt_path.exists() {
            return Err(format!(
                "Worktree for worker {worker_id} does not exist at {}",
                wt_path.display()
            ));
        }

        let output = Command::new("git")
            .args(["reset", "--hard", commit_hash])
            .current_dir(&wt_path)
            .output()
            .map_err(|e| format!("Failed to run git reset --hard: {e}"))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("git reset --hard failed: {stderr}"));
        }

        Ok(())
    }
}
