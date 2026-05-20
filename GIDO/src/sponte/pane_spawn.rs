use std::process::Command;

pub struct PaneHandle {
    pub worker_id: u32,
    pub backend: String,
    pub pid: Option<u32>,
}

pub trait PaneSpawner {
    fn spawn(&self, worker_id: u32, command: &str) -> Result<PaneHandle, String>;
    fn kill(&self, handle: &PaneHandle) -> Result<(), String>;
    fn is_available(&self) -> bool;
    fn name(&self) -> &'static str;
}

fn which_exists(name: &str) -> bool {
    Command::new("sh")
        .args(["-c", &format!("command -v {name}")])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

// --- TmuxSpawner ---

pub struct TmuxSpawner;

impl PaneSpawner for TmuxSpawner {
    fn is_available(&self) -> bool {
        std::env::var("TMUX").is_ok()
    }

    fn name(&self) -> &'static str {
        "tmux"
    }

    fn spawn(&self, worker_id: u32, command: &str) -> Result<PaneHandle, String> {
        let status = Command::new("tmux")
            .args(["split-window", "-d", "-h", command])
            .status()
            .map_err(|e| format!("tmux spawn failed: {e}"))?;

        if !status.success() {
            return Err(format!(
                "tmux split-window returned non-zero for worker {worker_id}"
            ));
        }

        Ok(PaneHandle {
            worker_id,
            backend: "tmux".to_string(),
            pid: None,
        })
    }

    fn kill(&self, _handle: &PaneHandle) -> Result<(), String> {
        // tmux manages pane lifecycle; no-op here
        Ok(())
    }
}

// --- CmuxSpawner ---

pub struct CmuxSpawner;

impl PaneSpawner for CmuxSpawner {
    fn is_available(&self) -> bool {
        std::env::var("CMUX").is_ok() || which_exists("cmux")
    }

    fn name(&self) -> &'static str {
        "cmux"
    }

    fn spawn(&self, worker_id: u32, command: &str) -> Result<PaneHandle, String> {
        let status = Command::new("cmux")
            .args(["run", command])
            .status()
            .map_err(|e| format!("cmux spawn failed: {e}"))?;

        if !status.success() {
            return Err(format!("cmux run returned non-zero for worker {worker_id}"));
        }

        Ok(PaneHandle {
            worker_id,
            backend: "cmux".to_string(),
            pid: None,
        })
    }

    fn kill(&self, _handle: &PaneHandle) -> Result<(), String> {
        Ok(())
    }
}

// --- ZellijSpawner ---

pub struct ZellijSpawner;

impl PaneSpawner for ZellijSpawner {
    fn is_available(&self) -> bool {
        std::env::var("ZELLIJ").is_ok()
    }

    fn name(&self) -> &'static str {
        "zellij"
    }

    fn spawn(&self, worker_id: u32, command: &str) -> Result<PaneHandle, String> {
        let status = Command::new("zellij")
            .args(["run", "--", "sh", "-c", command])
            .status()
            .map_err(|e| format!("zellij spawn failed: {e}"))?;

        if !status.success() {
            return Err(format!(
                "zellij run returned non-zero for worker {worker_id}"
            ));
        }

        Ok(PaneHandle {
            worker_id,
            backend: "zellij".to_string(),
            pid: None,
        })
    }

    fn kill(&self, _handle: &PaneHandle) -> Result<(), String> {
        Ok(())
    }
}

// --- GhosttySpawner ---

pub struct GhosttySpawner;

impl PaneSpawner for GhosttySpawner {
    fn is_available(&self) -> bool {
        std::env::var("GHOSTTY_RESOURCES_DIR").is_ok()
    }

    fn name(&self) -> &'static str {
        "ghostty"
    }

    fn spawn(&self, worker_id: u32, command: &str) -> Result<PaneHandle, String> {
        let status = Command::new("ghostty")
            .args(["+new-split", "--", "sh", "-c", command])
            .status()
            .map_err(|e| format!("ghostty spawn failed: {e}"))?;

        if !status.success() {
            return Err(format!(
                "ghostty +new-split returned non-zero for worker {worker_id}"
            ));
        }

        Ok(PaneHandle {
            worker_id,
            backend: "ghostty".to_string(),
            pid: None,
        })
    }

    fn kill(&self, _handle: &PaneHandle) -> Result<(), String> {
        Ok(())
    }
}

// --- ResttySpawner ---

pub struct ResttySpawner;

impl PaneSpawner for ResttySpawner {
    fn is_available(&self) -> bool {
        std::env::var("RESTTY").is_ok() || which_exists("restty")
    }

    fn name(&self) -> &'static str {
        "restty"
    }

    fn spawn(&self, worker_id: u32, command: &str) -> Result<PaneHandle, String> {
        let status = Command::new("restty")
            .args(["split", "--", "sh", "-c", command])
            .status()
            .map_err(|e| format!("restty spawn failed: {e}"))?;

        if !status.success() {
            return Err(format!(
                "restty split returned non-zero for worker {worker_id}"
            ));
        }

        Ok(PaneHandle {
            worker_id,
            backend: "restty".to_string(),
            pid: None,
        })
    }

    fn kill(&self, _handle: &PaneHandle) -> Result<(), String> {
        Ok(())
    }
}

// --- SubprocessSpawner ---

pub struct SubprocessSpawner;

impl PaneSpawner for SubprocessSpawner {
    fn is_available(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "subprocess"
    }

    fn spawn(&self, worker_id: u32, command: &str) -> Result<PaneHandle, String> {
        let mut child = Command::new("sh")
            .args(["-c", command])
            .spawn()
            .map_err(|e| format!("subprocess spawn failed: {e}"))?;

        let pid = child.id();
        // Spawn a reaper thread to avoid zombie processes
        std::thread::spawn(move || {
            let _ = child.wait();
        });

        Ok(PaneHandle {
            worker_id,
            backend: "subprocess".to_string(),
            pid: Some(pid),
        })
    }

    fn kill(&self, handle: &PaneHandle) -> Result<(), String> {
        if let Some(pid) = handle.pid {
            // Ignore errors: process may have already exited
            let _ = Command::new("kill").arg(pid.to_string()).status();
        }
        Ok(())
    }
}

// --- detect_spawner ---

pub fn detect_spawner() -> Box<dyn PaneSpawner> {
    let ghostty = GhosttySpawner;
    if ghostty.is_available() {
        return Box::new(ghostty);
    }

    let restty = ResttySpawner;
    if restty.is_available() {
        return Box::new(restty);
    }

    let tmux = TmuxSpawner;
    if tmux.is_available() {
        return Box::new(tmux);
    }

    let cmux = CmuxSpawner;
    if cmux.is_available() {
        return Box::new(cmux);
    }

    let zellij = ZellijSpawner;
    if zellij.is_available() {
        return Box::new(zellij);
    }

    Box::new(SubprocessSpawner)
}
