# Sponte Parallel Execution Engine Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Enable parallel experiment execution in Sponte via a central orchestrator that distributes hypotheses to multiple workers running in isolated git worktrees.

**Architecture:** The orchestrator exclusively owns `memory.md` and `session.md` state. Workers receive task assignments via a file-based queue (`queue/w{id}.task.json` / `w{id}.result.json`), execute experiments in isolated git worktrees, and report results back. The pane spawner trait auto-detects tmux/cmux/zellij or falls back to subprocess.

**Tech Stack:** Rust (clap, serde_json, chrono), git worktree, file-based IPC, optional tmux/cmux/zellij integration.

**Prerequisites:** Commit the existing uncommitted `track.rs` project-parameter refactor before starting.

**Platform notes:**
- WSL `/mnt/d/` (9P/NTFS): `flock()` is unreliable — use PID-file lock as fallback. `rename()` not atomic — use direct `write()` instead of temp+rename for queue files. Git worktree performance is slower on NTFS.
- Native Linux: All features work optimally.

---

## File Structure

| Action | Path | Responsibility |
|--------|------|---------------|
| Create | `GIDO/src/sponte/queue.rs` | File-based task/result queue (JSON read/write, polling) |
| Create | `GIDO/src/sponte/worktree.rs` | Git worktree create/cleanup per worker |
| Create | `GIDO/src/sponte/worker.rs` | Worker loop: poll task → run experiment → write result |
| Create | `GIDO/src/sponte/pane_spawn.rs` | PaneSpawner trait + tmux/cmux/zellij/subprocess impls |
| Create | `GIDO/src/sponte/parallel.rs` | Parallel orchestrator: distribute hypotheses, collect results, update beliefs |
| Modify | `GIDO/src/sponte/mod.rs` | Add `pub mod` declarations for 5 new modules |
| Modify | `GIDO/src/sponte/track.rs` | Add `queue_dir()`, `worktrees_dir()`, `lock_path()` helper methods |
| Modify | `GIDO/src/commands/sponte/run.rs` | Add `--workers N` flag, dispatch to parallel engine when N > 1 |
| Modify | `GIDO/src/commands/sponte/mod.rs` | Add `worker` subcommand for external worker mode |
| Create | `GIDO/src/commands/sponte/worker_cmd.rs` | CLI handler for `gido sponte worker --id N --track T --project P` |
| Create | `GIDO/tests/sponte_queue_test.rs` | Queue unit tests |
| Create | `GIDO/tests/sponte_worktree_test.rs` | Worktree unit tests |
| Create | `GIDO/tests/sponte_worker_test.rs` | Worker unit tests |
| Create | `GIDO/tests/sponte_pane_spawn_test.rs` | PaneSpawner unit tests |
| Create | `GIDO/tests/sponte_parallel_test.rs` | Parallel orchestrator integration tests |

---

## Task 1: File-Based Queue (`queue.rs`)

**Files:**
- Create: `GIDO/src/sponte/queue.rs`
- Test: `GIDO/tests/sponte_queue_test.rs`

### Types

```rust
// queue.rs
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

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
    pub verdict: String,           // "KEEP" | "DISCARD" | "CRASH"
    pub metric_value: f64,
    pub hypothesis: String,
    pub belief_update_text: String,
    pub commit_hash: String,
    pub error: Option<String>,
}

pub struct Queue {
    queue_dir: PathBuf,
}
```

### Methods

```rust
impl Queue {
    pub fn new(queue_dir: &Path) -> Result<Self, String>;
    pub fn submit_task(&self, task: &WorkerTask) -> Result<(), String>;
    pub fn poll_task(&self, worker_id: u32) -> Result<Option<WorkerTask>, String>;
    pub fn submit_result(&self, result: &WorkerResult) -> Result<(), String>;
    pub fn collect_results(&self, worker_ids: &[u32], timeout_secs: u64) -> Result<Vec<WorkerResult>, String>;
    pub fn cleanup(&self) -> Result<(), String>;
}
```

Key behaviors:
- `submit_task`: writes `queue/w{id}.task.json` directly (no temp+rename — unreliable on WSL 9P)
- `poll_task`: reads `queue/w{id}.task.json`, returns None if not exists
- `submit_result`: writes `queue/w{id}.result.json`, deletes `.task.json`
- `collect_results`: polls all worker result files until all present or timeout
- `cleanup`: removes all `.task.json` and `.result.json` files
- `shutdown`: writes `queue/shutdown` sentinel file
- `queue_dir` field is `pub` (accessed by parallel orchestrator for shutdown signal)

- [ ] **Step 1: Write failing tests for Queue**

```rust
// tests/sponte_queue_test.rs
use gido::sponte::queue::{Queue, WorkerTask, WorkerResult};
use std::path::PathBuf;
use tempfile::TempDir;

#[test]
fn test_submit_and_poll_task() {
    let tmp = TempDir::new().unwrap();
    let q = Queue::new(tmp.path()).unwrap();
    let task = WorkerTask {
        worker_id: 1,
        round: 1,
        hypothesis: "test hypothesis".into(),
        worktree_path: PathBuf::from("/tmp/w1"),
        metric_config_path: PathBuf::from("metric.toml"),
        goal_md: "goal content".into(),
        pre_commit_hash: "abc123".into(),
        best_value: None,
        previous_value: None,
    };
    q.submit_task(&task).unwrap();
    let polled = q.poll_task(1).unwrap().unwrap();
    assert_eq!(polled.hypothesis, "test hypothesis");
    assert_eq!(polled.worker_id, 1);
}

#[test]
fn test_poll_nonexistent_returns_none() {
    let tmp = TempDir::new().unwrap();
    let q = Queue::new(tmp.path()).unwrap();
    assert!(q.poll_task(99).unwrap().is_none());
}

#[test]
fn test_submit_result_and_collect() {
    let tmp = TempDir::new().unwrap();
    let q = Queue::new(tmp.path()).unwrap();
    let result = WorkerResult {
        worker_id: 1,
        round: 1,
        verdict: "KEEP".into(),
        metric_value: 42.5,
        hypothesis: "test".into(),
        belief_update_text: "confirmed".into(),
        commit_hash: "def456".into(),
        error: None,
    };
    q.submit_result(&result).unwrap();
    let results = q.collect_results(&[1], 1).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].metric_value, 42.5);
}

#[test]
fn test_collect_timeout_missing_worker() {
    let tmp = TempDir::new().unwrap();
    let q = Queue::new(tmp.path()).unwrap();
    // Worker 1 submitted, worker 2 missing
    let result = WorkerResult {
        worker_id: 1, round: 1, verdict: "KEEP".into(),
        metric_value: 1.0, hypothesis: "h".into(),
        belief_update_text: "b".into(), commit_hash: "c".into(),
        error: None,
    };
    q.submit_result(&result).unwrap();
    // Should return partial results after timeout (1 sec)
    let results = q.collect_results(&[1, 2], 1).unwrap();
    assert_eq!(results.len(), 1);
}

#[test]
fn test_cleanup_removes_files() {
    let tmp = TempDir::new().unwrap();
    let q = Queue::new(tmp.path()).unwrap();
    let task = WorkerTask {
        worker_id: 1, round: 1, hypothesis: "h".into(),
        worktree_path: PathBuf::from("/tmp"), metric_config_path: PathBuf::from("m"),
        goal_md: "g".into(), pre_commit_hash: "a".into(),
        best_value: None, previous_value: None,
    };
    q.submit_task(&task).unwrap();
    q.cleanup().unwrap();
    assert!(q.poll_task(1).unwrap().is_none());
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd GIDO && cargo test --test sponte_queue_test 2>&1 | tail -5`
Expected: compilation error (module not found)

- [ ] **Step 3: Implement `queue.rs`**

Implement `Queue` struct with all 5 methods. Use `std::fs::write` to temp file then `std::fs::rename` for atomicity. `collect_results` polls with 500ms sleep intervals until timeout.

- [ ] **Step 4: Register module in `mod.rs`**

Add `pub mod queue;` to `GIDO/src/sponte/mod.rs`.

- [ ] **Step 5: Run tests to verify they pass**

Run: `cd GIDO && cargo test --test sponte_queue_test -- --nocapture`
Expected: all 5 tests pass

- [ ] **Step 6: Commit**

```bash
git add GIDO/src/sponte/queue.rs GIDO/src/sponte/mod.rs GIDO/tests/sponte_queue_test.rs
git commit -m "feat(sponte): add file-based task/result queue for parallel workers"
```

---

## Task 2: Git Worktree Manager (`worktree.rs`)

**Files:**
- Create: `GIDO/src/sponte/worktree.rs`
- Test: `GIDO/tests/sponte_worktree_test.rs`

### Types

```rust
// worktree.rs
use std::path::{Path, PathBuf};

pub struct WorktreeManager {
    project_root: PathBuf,
    worktrees_dir: PathBuf,
}

pub struct WorktreeInfo {
    pub worker_id: u32,
    pub path: PathBuf,
    pub branch: String,
}
```

### Methods

```rust
impl WorktreeManager {
    pub fn new(project_root: &Path, worktrees_dir: &Path) -> Self;
    pub fn create(&self, worker_id: u32) -> Result<WorktreeInfo, String>;
    pub fn remove(&self, worker_id: u32) -> Result<(), String>;
    pub fn remove_all(&self) -> Result<(), String>;
    pub fn list(&self) -> Result<Vec<WorktreeInfo>, String>;
    pub fn reset_to(&self, worker_id: u32, commit_hash: &str) -> Result<(), String>;
}
```

Key behaviors:
- `create`: runs `git worktree add {worktrees_dir}/w{id} -b sponte-w{id} HEAD`
- `remove`: runs `git worktree remove {worktrees_dir}/w{id} --force`
- `remove_all`: iterates and removes all sponte worktrees
- `reset_to`: runs `git reset --hard {hash}` inside the worktree directory
- Branch naming: `sponte-w{id}` to avoid conflicts

- [ ] **Step 1: Write failing tests**

```rust
// tests/sponte_worktree_test.rs
use gido::sponte::worktree::WorktreeManager;
use std::process::Command;
use tempfile::TempDir;

fn setup_git_repo() -> TempDir {
    let tmp = TempDir::new().unwrap();
    Command::new("git").args(["init"]).current_dir(tmp.path()).output().unwrap();
    Command::new("git").args(["commit", "--allow-empty", "-m", "init"])
        .current_dir(tmp.path()).output().unwrap();
    tmp
}

#[test]
fn test_create_worktree() {
    let repo = setup_git_repo();
    let wt_dir = repo.path().join("worktrees");
    let mgr = WorktreeManager::new(repo.path(), &wt_dir);
    let info = mgr.create(1).unwrap();
    assert!(info.path.exists());
    assert_eq!(info.branch, "sponte-w1");
}

#[test]
fn test_remove_worktree() {
    let repo = setup_git_repo();
    let wt_dir = repo.path().join("worktrees");
    let mgr = WorktreeManager::new(repo.path(), &wt_dir);
    mgr.create(1).unwrap();
    mgr.remove(1).unwrap();
    assert!(!wt_dir.join("w1").exists());
}

#[test]
fn test_list_worktrees() {
    let repo = setup_git_repo();
    let wt_dir = repo.path().join("worktrees");
    let mgr = WorktreeManager::new(repo.path(), &wt_dir);
    mgr.create(1).unwrap();
    mgr.create(2).unwrap();
    let list = mgr.list().unwrap();
    assert_eq!(list.len(), 2);
}

#[test]
fn test_remove_all() {
    let repo = setup_git_repo();
    let wt_dir = repo.path().join("worktrees");
    let mgr = WorktreeManager::new(repo.path(), &wt_dir);
    mgr.create(1).unwrap();
    mgr.create(2).unwrap();
    mgr.remove_all().unwrap();
    assert!(mgr.list().unwrap().is_empty());
}
```

- [ ] **Step 2: Run tests to verify they fail**

- [ ] **Step 3: Implement `worktree.rs`**

All git commands via `std::process::Command`. Ensure `worktrees_dir` is created if not exists.

- [ ] **Step 4: Register module in `mod.rs`**

Add `pub mod worktree;` to `GIDO/src/sponte/mod.rs`.

- [ ] **Step 5: Run tests to verify they pass**

Run: `cd GIDO && cargo test --test sponte_worktree_test -- --nocapture`

- [ ] **Step 6: Commit**

```bash
git add GIDO/src/sponte/worktree.rs GIDO/src/sponte/mod.rs GIDO/tests/sponte_worktree_test.rs
git commit -m "feat(sponte): add git worktree manager for worker isolation"
```

---

## Task 3: Track Path Extensions (`track.rs`)

**Files:**
- Modify: `GIDO/src/sponte/track.rs:58` (append new methods after existing ones)

- [ ] **Step 1: Add helper methods to Track impl**

```rust
// Add to Track impl block in track.rs

pub fn queue_dir(&self, sponte_root: &Path, project: &str) -> PathBuf {
    self.base_dir(sponte_root, project).join("queue")
}

pub fn worktrees_dir(&self, sponte_root: &Path, project: &str) -> PathBuf {
    self.base_dir(sponte_root, project).join("worktrees")
}

pub fn lock_path(&self, sponte_root: &Path, project: &str) -> PathBuf {
    self.base_dir(sponte_root, project).join(".lock")
}
```

- [ ] **Step 2: Verify build passes**

Run: `cd GIDO && cargo check`

- [ ] **Step 3: Commit**

```bash
git add GIDO/src/sponte/track.rs
git commit -m "feat(sponte): add queue_dir, worktrees_dir, lock_path to Track"
```

---

## Task 4: Pane Spawner (`pane_spawn.rs`)

**Files:**
- Create: `GIDO/src/sponte/pane_spawn.rs`
- Test: `GIDO/tests/sponte_pane_spawn_test.rs`

### Types

```rust
// pane_spawn.rs
use std::process::Command;

pub struct PaneHandle {
    pub worker_id: u32,
    pub backend: String,  // "tmux" | "cmux" | "zellij" | "subprocess"
    pub pid: Option<u32>,
}

pub trait PaneSpawner {
    fn spawn(&self, worker_id: u32, command: &str) -> Result<PaneHandle, String>;
    fn kill(&self, handle: &PaneHandle) -> Result<(), String>;
    fn is_available(&self) -> bool;
    fn name(&self) -> &'static str;
}

pub struct TmuxSpawner;
pub struct CmuxSpawner;
pub struct ZellijSpawner;
pub struct SubprocessSpawner;

/// Auto-detect best available spawner.
pub fn detect_spawner() -> Box<dyn PaneSpawner> {
    let candidates: Vec<Box<dyn PaneSpawner>> = vec![
        Box::new(TmuxSpawner),
        Box::new(CmuxSpawner),
        Box::new(ZellijSpawner),
        Box::new(SubprocessSpawner),  // always available
    ];
    for c in candidates {
        if c.is_available() {
            return c;
        }
    }
    Box::new(SubprocessSpawner) // unreachable, but safe
}
```

### Detection logic

```rust
impl PaneSpawner for TmuxSpawner {
    fn is_available(&self) -> bool {
        std::env::var("TMUX").is_ok()
    }
    fn spawn(&self, worker_id: u32, command: &str) -> Result<PaneHandle, String> {
        Command::new("tmux")
            .args(["split-window", "-d", "-h", command])
            .output()
            .map_err(|e| format!("tmux spawn failed: {e}"))?;
        Ok(PaneHandle { worker_id, backend: "tmux".into(), pid: None })
    }
    fn kill(&self, _handle: &PaneHandle) -> Result<(), String> { Ok(()) }
    fn name(&self) -> &'static str { "tmux" }
}

impl PaneSpawner for CmuxSpawner {
    fn is_available(&self) -> bool {
        // cmux sets a specific env var when running inside claude multiplexer
        std::env::var("CMUX").is_ok() || which_exists("cmux")
    }
    fn spawn(&self, worker_id: u32, command: &str) -> Result<PaneHandle, String> {
        Command::new("cmux")
            .args(["run", command])
            .output()
            .map_err(|e| format!("cmux spawn failed: {e}"))?;
        Ok(PaneHandle { worker_id, backend: "cmux".into(), pid: None })
    }
    // ...
}

impl PaneSpawner for ZellijSpawner {
    fn is_available(&self) -> bool {
        std::env::var("ZELLIJ").is_ok()
    }
    fn spawn(&self, worker_id: u32, command: &str) -> Result<PaneHandle, String> {
        Command::new("zellij")
            .args(["run", "--", "sh", "-c", command])
            .output()
            .map_err(|e| format!("zellij spawn failed: {e}"))?;
        Ok(PaneHandle { worker_id, backend: "zellij".into(), pid: None })
    }
    // ...
}

impl PaneSpawner for SubprocessSpawner {
    fn is_available(&self) -> bool { true }  // always available
    fn spawn(&self, worker_id: u32, command: &str) -> Result<PaneHandle, String> {
        let child = Command::new("sh")
            .args(["-c", command])
            .spawn()
            .map_err(|e| format!("subprocess spawn failed: {e}"))?;
        Ok(PaneHandle {
            worker_id,
            backend: "subprocess".into(),
            pid: Some(child.id()),
        })
    }
    // ...
}
```

- [ ] **Step 1: Write failing tests**

```rust
// tests/sponte_pane_spawn_test.rs
use gido::sponte::pane_spawn::{detect_spawner, SubprocessSpawner, PaneSpawner};

#[test]
fn test_subprocess_always_available() {
    let spawner = SubprocessSpawner;
    assert!(spawner.is_available());
    assert_eq!(spawner.name(), "subprocess");
}

#[test]
fn test_detect_spawner_returns_something() {
    let spawner = detect_spawner();
    // Should always succeed (subprocess fallback)
    assert!(!spawner.name().is_empty());
}

#[test]
fn test_subprocess_spawn_and_kill() {
    let spawner = SubprocessSpawner;
    let handle = spawner.spawn(1, "sleep 0.1").unwrap();
    assert_eq!(handle.worker_id, 1);
    assert_eq!(handle.backend, "subprocess");
    assert!(handle.pid.is_some());
    spawner.kill(&handle).unwrap();
}
```

- [ ] **Step 2: Run tests to verify they fail**

- [ ] **Step 3: Implement `pane_spawn.rs`**

- [ ] **Step 4: Register module in `mod.rs`**

Add `pub mod pane_spawn;` to `GIDO/src/sponte/mod.rs`.

- [ ] **Step 5: Run tests to verify they pass**

- [ ] **Step 6: Commit**

```bash
git add GIDO/src/sponte/pane_spawn.rs GIDO/src/sponte/mod.rs GIDO/tests/sponte_pane_spawn_test.rs
git commit -m "feat(sponte): add PaneSpawner trait with tmux/cmux/zellij/subprocess"
```

---

## Task 5: Worker (`worker.rs` + CLI)

**Files:**
- Create: `GIDO/src/sponte/worker.rs`
- Create: `GIDO/src/commands/sponte/worker_cmd.rs`
- Modify: `GIDO/src/commands/sponte/mod.rs`
- Test: `GIDO/tests/sponte_worker_test.rs`

### Worker loop

```rust
// worker.rs
use super::queue::{Queue, WorkerTask, WorkerResult};
use super::orchestrator;
use super::mem::Memory;
use super::metric::MetricConfig;
use super::session::Session;

pub fn run_worker(
    worker_id: u32,
    queue_dir: &Path,
    poll_interval_ms: u64,
) -> Result<(), String> {
    let queue = Queue::new(queue_dir)?;
    eprintln!("[Worker {worker_id}] Polling {}", queue_dir.display());

    loop {
        match queue.poll_task(worker_id)? {
            Some(task) => {
                let result = execute_task(&task)?;
                queue.submit_result(&result)?;
            }
            None => {
                // Check for poison pill (shutdown signal)
                if queue_dir.join("shutdown").exists() {
                    eprintln!("[Worker {worker_id}] Shutdown signal received");
                    break;
                }
                std::thread::sleep(Duration::from_millis(poll_interval_ms));
            }
        }
    }
    Ok(())
}

fn execute_task(task: &WorkerTask) -> Result<WorkerResult, String> {
    // 1. Load metric config from task
    // 2. Build ExperimentContext pointing to worktree_path
    // 3. Run single experiment (Corpus + Metric only, no Ratio — hypothesis already provided)
    // 4. Return WorkerResult with verdict and metric_value
}
```

### CLI handler

```rust
// commands/sponte/worker_cmd.rs
use gido::sponte::worker;
use gido::sponte::Track;

pub fn handle_worker(track: Track, project: &str, worker_id: u32) -> Result<(), String> {
    let sponte_root = gido::gido_paths::gido_dir().join("sponte");
    let queue_dir = track.queue_dir(&sponte_root, project);
    worker::run_worker(worker_id, &queue_dir, 500)
}
```

- [ ] **Step 1: Write failing tests**

```rust
// tests/sponte_worker_test.rs
use gido::sponte::queue::{Queue, WorkerTask, WorkerResult};
use gido::sponte::worker::execute_task;
use std::path::PathBuf;
use tempfile::TempDir;

#[test]
fn test_execute_task_with_invalid_worktree_returns_crash() {
    let task = WorkerTask {
        worker_id: 1,
        round: 1,
        hypothesis: "test".into(),
        worktree_path: PathBuf::from("/nonexistent"),
        metric_config_path: PathBuf::from("/nonexistent/metric.toml"),
        goal_md: "".into(),
        pre_commit_hash: "abc".into(),
        best_value: None,
        previous_value: None,
    };
    let result = execute_task(&task);
    // Should return a WorkerResult with CRASH verdict (not panic)
    let r = result.unwrap();
    assert_eq!(r.verdict, "CRASH");
    assert!(r.error.is_some());
}
```

- [ ] **Step 2: Run tests to verify they fail**

- [ ] **Step 3: Implement `worker.rs`**

The worker's `execute_task` is a **standalone function** that uses `task.worktree_path` as working directory for ALL operations. It does NOT use `gido_paths::project_root()` (global static, points to main repo). It does NOT call Ratio (hypothesis is pre-generated by orchestrator). It calls `orchestrator::agent_call(corpus_prompt, &task.worktree_path, ...)` for Corpus, then `orchestrator::run_metric_command(cmd, &task.worktree_path, ...)` for Metric. Returns `WorkerResult` with verdict string.

- [ ] **Step 4: Implement `worker_cmd.rs` and register in CLI**

Add `Worker` variant to `SponteAction` in `commands/sponte/mod.rs`:
```rust
/// 병렬 워커 실행 (수동 모드)
Worker {
    #[arg(long)]
    id: u32,
    #[arg(long, value_enum)]
    track: Track,
    #[arg(long)]
    project: String,
}
```

- [ ] **Step 5: Register module in `mod.rs`**

Add `pub mod worker;` to `GIDO/src/sponte/mod.rs`.

- [ ] **Step 6: Run tests to verify they pass**

- [ ] **Step 7: Commit**

```bash
git add GIDO/src/sponte/worker.rs GIDO/src/commands/sponte/worker_cmd.rs \
       GIDO/src/commands/sponte/mod.rs GIDO/src/sponte/mod.rs \
       GIDO/tests/sponte_worker_test.rs
git commit -m "feat(sponte): add worker module with task polling and CLI subcommand"
```

---

## Task 6: Parallel Orchestrator (`parallel.rs`)

**Files:**
- Create: `GIDO/src/sponte/parallel.rs`
- Test: `GIDO/tests/sponte_parallel_test.rs`

### Core logic

```rust
// parallel.rs
use super::mem::{BeliefUpdate, Memory};
use super::metric::MetricConfig;
use super::orchestrator;
use super::pane_spawn::{detect_spawner, PaneHandle};
use super::queue::Queue;
use super::session::Session;
use super::veritas::{judge, Verdict};
use super::worktree::WorktreeManager;
use super::Track;

pub struct ParallelConfig {
    pub track: Track,
    pub project: String,
    pub num_workers: u32,
    pub max_rounds: u32,
    pub strategy: bool,
    pub timeout_secs: u64,
}

pub fn run_parallel(config: ParallelConfig) -> Result<(), String> {
    let sponte_root = gido_paths::gido_dir().join("sponte");
    let project_root = gido_paths::project_root();

    // 1. Acquire process lock (PID-file based — flock unreliable on WSL 9P)
    let lock = acquire_lock(&config.track.lock_path(&sponte_root, &config.project))?;
    // PID lock: write current PID, on startup check if existing PID is alive.
    // Lock struct holds file handle; Drop cleans up.

    // 2. Setup worktrees
    let wt_mgr = WorktreeManager::new(
        &project_root,
        &config.track.worktrees_dir(&sponte_root, &config.project),
    );
    let worktree_infos: Vec<_> = (1..=config.num_workers)
        .map(|id| wt_mgr.create(id))
        .collect::<Result<_, _>>()?;

    // 3. Setup queue
    let queue = Queue::new(&config.track.queue_dir(&sponte_root, &config.project))?;

    // 4. Spawn workers (auto-detect pane spawner)
    let spawner = detect_spawner();
    let mut handles: Vec<PaneHandle> = vec![];
    for id in 1..=config.num_workers {
        let cmd = format!(
            "gido sponte worker --id {id} --track {} --project {}",
            config.track.as_str(), config.project
        );
        handles.push(spawner.spawn(id, &cmd)?);
    }

    // 5. Load orchestrator state (exclusive owner)
    let mem_path = config.track.memory_path(&sponte_root, &config.project);
    let session_path = config.track.session_path(&sponte_root, &config.project);
    let mut mem = if mem_path.exists() { Memory::load(&mem_path)? } else { Memory::default() };
    let metric_config = MetricConfig::load(&config.track.metric_path(&sponte_root, &config.project))?;
    let mut session = if session_path.exists() {
        Session::load(&session_path)?
    } else {
        Session::new(&metric_config.metric.name, config.track.as_str())
    };
    let mut best_value = session.best_score;
    let mut round = (session.experiments.len() as u32) + 1;

    // 6. Main loop
    loop {
        if round > config.max_rounds { break; }

        // 6a. Ratio: generate N hypotheses (one LLM call)
        let hypotheses = generate_hypotheses(&mem, &config, round, config.num_workers)?;

        // 6b. Distribute tasks to workers via queue
        let pre_hash = orchestrator::get_current_commit_hash(&project_root)?;
        for (i, hypothesis) in hypotheses.iter().enumerate() {
            let worker_id = (i as u32) + 1;
            queue.submit_task(&WorkerTask {
                worker_id,
                round,
                hypothesis: hypothesis.clone(),
                worktree_path: worktree_infos[i].path.clone(),
                metric_config_path: config.track.metric_path(&sponte_root, &config.project),
                goal_md: read_goal(&config)?,
                pre_commit_hash: pre_hash.clone(),
                best_value,
                previous_value: None,
            })?;
        }

        // 6c. Wait for all results
        let worker_ids: Vec<u32> = (1..=config.num_workers).collect();
        let results = queue.collect_results(&worker_ids, config.timeout_secs)?;

        // 6d. Veritas: judge each result, pick best KEEP
        let mut best_in_round: Option<&WorkerResult> = None;
        for r in &results {
            let verdict = match r.verdict.as_str() {
                "KEEP" => Verdict::Keep,
                "DISCARD" => Verdict::Discard,
                _ => Verdict::Crash,
            };
            // Update beliefs based on each result
            apply_belief_from_result(&mut mem, &r, round);
            if verdict == Verdict::Keep {
                match best_in_round {
                    None => best_in_round = Some(r),
                    Some(prev) if r.metric_value > prev.metric_value => {
                        best_in_round = Some(r);
                    }
                    _ => {}
                }
            }
        }

        // 6e. If best KEEP found, cherry-pick from that worktree to main
        if let Some(best) = best_in_round {
            cherry_pick_from_worktree(&project_root, &best)?;
            best_value = Some(best.metric_value);
        }

        // 6f. Reset all worktrees to current HEAD for next round
        for info in &worktree_infos {
            wt_mgr.reset_to(info.worker_id, &orchestrator::get_current_commit_hash(&project_root)?)?;
        }

        // 6g. Save state (orchestrator is exclusive writer)
        mem.save(&mem_path)?;
        session.save(&session_path)?;

        // 6h. Cleanup queue for next round
        queue.cleanup()?;

        round += 1;
    }

    // 7. Cleanup
    // Signal workers to shut down
    queue.shutdown()?;
    std::thread::sleep(Duration::from_secs(1));
    for handle in &handles {
        spawner.kill(handle).ok();
    }
    wt_mgr.remove_all().ok();

    Ok(())
}
```

- [ ] **Step 1: Write failing tests**

```rust
// tests/sponte_parallel_test.rs
use gido::sponte::parallel::ParallelConfig;
use gido::sponte::Track;

#[test]
fn test_parallel_config_creation() {
    let config = ParallelConfig {
        track: Track::Code,
        project: "test".to_string(),
        num_workers: 3,
        max_rounds: 5,
        strategy: false,
        timeout_secs: 60,
    };
    assert_eq!(config.num_workers, 3);
}
```

Note: Full integration tests for parallel orchestrator require a real git repo + Claude API. The unit tests focus on config creation, hypothesis distribution logic, and result aggregation. Integration testing should use mocked `agent_call`.

- [ ] **Step 2: Run tests to verify they fail**

- [ ] **Step 3: Implement `parallel.rs`**

Focus on the orchestration loop. The `generate_hypotheses` function calls Ratio once with a modified prompt requesting N hypotheses (one per worker). Parse output to extract N distinct hypotheses.

- [ ] **Step 4: Register module in `mod.rs`**

Add `pub mod parallel;` to `GIDO/src/sponte/mod.rs`.

- [ ] **Step 5: Run tests to verify they pass**

- [ ] **Step 6: Commit**

```bash
git add GIDO/src/sponte/parallel.rs GIDO/src/sponte/mod.rs GIDO/tests/sponte_parallel_test.rs
git commit -m "feat(sponte): add parallel orchestrator with multi-worker support"
```

---

## Task 7: CLI Integration (`--workers` flag)

**Files:**
- Modify: `GIDO/src/commands/sponte/run.rs`
- Modify: `GIDO/src/commands/sponte/mod.rs`

- [ ] **Step 1: Add `--workers` flag to `SponteAction::Run`**

In `commands/sponte/mod.rs`, add to the Run variant:
```rust
/// 병렬 워커 수 (기본 1 = 단일 실행)
#[arg(long, default_value = "1")]
workers: u32,
```

- [ ] **Step 2: Modify `handle_run` dispatch in `run.rs`**

At the top of `handle_run`, before existing logic:
```rust
if workers > 1 {
    return gido::sponte::parallel::run_parallel(ParallelConfig {
        track,
        project: project.to_string(),
        num_workers: workers,
        max_rounds: rounds.unwrap_or(u32::MAX),
        strategy,
        timeout_secs: 120,
    });
}
// ... existing single-worker logic unchanged
```

- [ ] **Step 3: Verify build passes**

Run: `cd GIDO && cargo check`

- [ ] **Step 4: Verify single-worker mode unchanged**

Run: `cd GIDO && cargo test --test sponte_track`
Expected: existing tests still pass

- [ ] **Step 5: Commit**

```bash
git add GIDO/src/commands/sponte/run.rs GIDO/src/commands/sponte/mod.rs
git commit -m "feat(sponte): add --workers flag for parallel execution"
```

---

## Usage

After implementation, the CLI supports:

```bash
# Single worker (backward compatible, existing behavior)
gido sponte run --track code --project myproj

# Parallel with 3 workers (auto-detect tmux/cmux/zellij/subprocess)
gido sponte run --track code --project myproj --workers 3

# Manual worker mode (user spawns in separate terminal)
gido sponte worker --id 1 --track code --project myproj
```
