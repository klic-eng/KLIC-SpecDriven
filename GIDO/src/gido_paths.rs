//! Central path resolution for .gido directory
//!
//! Like `.git`, this module discovers the `.gido/` directory by traversing
//! upward from CWD, caching the result for the process lifetime.

use std::path::PathBuf;
use std::sync::LazyLock;

/// Cached project root (the directory containing `.gido/`)
static GIDO_ROOT: LazyLock<PathBuf> = LazyLock::new(|| {
    find_gido_root().unwrap_or_else(|| {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    })
});

/// Find the project root containing `.gido/`.
/// Priority: GIDO_HOME env → CWD upward traversal (max 10 levels).
fn find_gido_root() -> Option<PathBuf> {
    // 1. GIDO_HOME environment variable
    if let Ok(home) = std::env::var("GIDO_HOME") {
        let p = PathBuf::from(&home);
        if p.join(".gido").is_dir() {
            return Some(p);
        }
        // GIDO_HOME might point to .gido itself
        if p.is_dir() && p.file_name().map(|n| n == ".gido").unwrap_or(false) {
            return p.parent().map(|p| p.to_path_buf());
        }
    }

    // 2. Traverse upward from CWD
    let mut current = std::env::current_dir().ok()?;
    for _ in 0..10 {
        if current.join(".gido").is_dir() {
            return Some(current);
        }
        if !current.pop() {
            break;
        }
    }
    None
}

// === Public path accessors ===

/// The project root directory containing `.gido/`
pub fn project_root() -> PathBuf {
    GIDO_ROOT.clone()
}

/// The `.gido/` directory absolute path
pub fn gido_dir() -> PathBuf {
    GIDO_ROOT.join(".gido")
}

/// Specs directory: `.gido/specs/`
pub fn specs_dir() -> PathBuf {
    gido_dir().join("specs")
}

/// Config directory: `.gido/config/`
pub fn config_dir() -> PathBuf {
    gido_dir().join("config")
}

/// Mappings directory: `.gido/mappings/`
pub fn mappings_dir() -> PathBuf {
    gido_dir().join("mappings")
}

/// Data directory: `.gido/data/`
pub fn data_dir() -> PathBuf {
    gido_dir().join("data")
}

/// Plugins directory: `.gido/plugins/`
pub fn plugins_dir() -> PathBuf {
    gido_dir().join("plugins")
}

/// Sub-modules directory: `.gido/sub-modules/`
pub fn submodules_dir() -> PathBuf {
    gido_dir().join("sub-modules")
}

/// Templates directory: `.gido/templates/`
pub fn templates_dir() -> PathBuf {
    gido_dir().join("templates")
}

/// Reports directory: `.gido/reports/`
pub fn reports_dir() -> PathBuf {
    gido_dir().join("reports")
}

/// Changes directory: `.gido/changes/`
pub fn changes_dir() -> PathBuf {
    gido_dir().join("changes")
}

/// Archive directory: `.gido/archive/`
pub fn archive_dir() -> PathBuf {
    gido_dir().join("archive")
}

/// Sessions directory: `.gido/sessions/`
pub fn sessions_dir() -> PathBuf {
    gido_dir().join("sessions")
}

/// Methodology directory: `.gido/methodology/`
pub fn methodology_dir() -> PathBuf {
    gido_dir().join("methodology")
}

/// Schemas directory: `.gido/schemas/`
pub fn schemas_dir() -> PathBuf {
    gido_dir().join("schemas")
}

/// Modules directory: `.gido/modules/`
pub fn modules_dir() -> PathBuf {
    gido_dir().join("modules")
}

/// Token optimization directory: `.gido/token-optimization/`
pub fn token_optimization_dir() -> PathBuf {
    gido_dir().join("token-optimization")
}

/// Web PID file: `.gido/web.pid`
pub fn web_pid_file() -> PathBuf {
    gido_dir().join("web.pid")
}

/// API PID file: `.gido/api.pid`
pub fn api_pid_file() -> PathBuf {
    gido_dir().join("api.pid")
}

/// Web log file: `.gido/web.log`
pub fn web_log_file() -> PathBuf {
    gido_dir().join("web.log")
}

/// Skills config: `.gido/skills.toml`
pub fn skills_toml() -> PathBuf {
    gido_dir().join("skills.toml")
}

/// Plugins config: `.gido/plugins.toml`
pub fn plugins_toml() -> PathBuf {
    gido_dir().join("plugins.toml")
}

/// Changelog: `.gido/CHANGELOG.md`
pub fn changelog_file() -> PathBuf {
    gido_dir().join("CHANGELOG.md")
}

/// Constitution config: `.gido/config/constitution.toml`
pub fn constitution_toml() -> PathBuf {
    config_dir().join("constitution.toml")
}

/// Hooks directory: `.gido/hooks/`
pub fn hooks_dir() -> PathBuf {
    gido_dir().join("hooks")
}

/// Hooks config JSON: `.gido/hooks/hooks.json`
pub fn hooks_json() -> PathBuf {
    hooks_dir().join("hooks.json")
}

/// Hooks config TOML: `.gido/hooks/hooks.toml`
pub fn hooks_toml() -> PathBuf {
    hooks_dir().join("hooks.toml")
}

/// Hooks scripts directory: `.gido/hooks/scripts/`
pub fn hooks_scripts_dir() -> PathBuf {
    hooks_dir().join("scripts")
}

/// Hooks logs directory: `.gido/hooks/logs/`
pub fn hooks_logs_dir() -> PathBuf {
    hooks_dir().join("logs")
}

/// HADA 검토 결과 디렉토리
pub fn hada_reviews_dir() -> PathBuf {
    data_dir().join("hada/reviews")
}

/// Trends directory: `.gido/data/trends/`
pub fn trends_dir() -> PathBuf {
    data_dir().join("trends")
}

/// MUSE 데이터 디렉토리 반환
pub fn muse_dir() -> PathBuf {
    gido_dir().join("muse")
}

/// SOUL.md 경로 반환
pub fn soul_md() -> PathBuf {
    muse_dir().join("soul.md")
}

/// MEMORY.md 경로 반환
pub fn memory_md() -> PathBuf {
    muse_dir().join("memory.md")
}

/// HEARTBEAT.md 경로 반환
pub fn heartbeat_md() -> PathBuf {
    muse_dir().join("heartbeat.md")
}

