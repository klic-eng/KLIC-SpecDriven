//! Periodic Quality Scanning Scheduler
//!
//! Simple cron-like scheduler for automatic quality scans.
//! Uses tokio::time::interval for background task execution.
//!
//! ## Usage
//!
//! ```rust,no_run
//! use gido::code_quality::scheduler::{Scheduler, ScanInterval};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let mut scheduler = Scheduler::new(ScanInterval::Hourly);
//!     scheduler.start().await?;
//!     Ok(())
//! }
//! ```

use crate::gido_paths;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;
use tokio::time::interval;

/// Result type for scheduler operations
pub type Result<T> = std::result::Result<T, SchedulerError>;

/// Scheduler errors
#[derive(Debug, Clone, thiserror::Error)]
pub enum SchedulerError {
    #[error("IO error: {0}")]
    Io(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Invalid schedule config: {0}")]
    InvalidConfig(String),

    #[error("Scan failed: {0}")]
    ScanFailed(String),
}

/// Scan interval configuration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScanInterval {
    /// Scan every hour
    Hourly,
    /// Scan daily (at midnight)
    Daily,
    /// Scan weekly (on Sunday)
    Weekly,
}

impl ScanInterval {
    /// Get the duration for this interval
    pub fn duration(&self) -> Duration {
        match self {
            ScanInterval::Hourly => Duration::from_secs(3600),      // 1 hour
            ScanInterval::Daily => Duration::from_secs(86400),      // 24 hours
            ScanInterval::Weekly => Duration::from_secs(604800),    // 7 days
        }
    }

    /// Get interval as string
    pub fn as_str(&self) -> &str {
        match self {
            ScanInterval::Hourly => "hourly",
            ScanInterval::Daily => "daily",
            ScanInterval::Weekly => "weekly",
        }
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "hourly" => Ok(ScanInterval::Hourly),
            "daily" => Ok(ScanInterval::Daily),
            "weekly" => Ok(ScanInterval::Weekly),
            _ => Err(SchedulerError::InvalidConfig(format!(
                "Invalid interval: {}. Must be hourly, daily, or weekly",
                s
            ))),
        }
    }
}

/// Quality snapshot for trend tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualitySnapshot {
    /// ISO 8601 timestamp
    pub timestamp: String,

    /// Overall TRUST score
    pub trust_score: f64,

    /// Test coverage
    pub test_coverage: f64,

    /// Mapping coverage
    pub mapping_coverage: f64,

    /// Violations counts
    pub critical_violations: usize,
    pub high_violations: usize,
    pub medium_violations: usize,
    pub low_violations: usize,
}

impl QualitySnapshot {
    /// Create a new snapshot from gate results
    pub fn new(
        trust_score: f64,
        test_coverage: f64,
        mapping_coverage: f64,
        critical_violations: usize,
        high_violations: usize,
        medium_violations: usize,
        low_violations: usize,
    ) -> Self {
        use chrono::Utc;

        Self {
            timestamp: Utc::now().to_rfc3339(),
            trust_score,
            test_coverage,
            mapping_coverage,
            critical_violations,
            high_violations,
            medium_violations,
            low_violations,
        }
    }

    /// Get snapshot filename (based on timestamp)
    pub fn filename(&self) -> String {
        // Extract date from timestamp and create filename
        let date_str = self.timestamp.split('T').next().unwrap_or("unknown");
        format!("quality-snapshot-{}.json", date_str)
    }
}

/// Scheduler configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleConfig {
    /// Scan interval
    pub interval: ScanInterval,

    /// Whether scheduler is enabled
    pub enabled: bool,

    /// Path to scan (default: project root)
    pub scan_path: String,

    /// Maximum age of snapshots to keep (days)
    pub max_snapshot_age_days: usize,
}

impl Default for ScheduleConfig {
    fn default() -> Self {
        Self {
            interval: ScanInterval::Daily,
            enabled: false,
            scan_path: ".".to_string(),
            max_snapshot_age_days: 90,
        }
    }
}

/// Periodic quality scan scheduler
pub struct Scheduler {
    config: ScheduleConfig,
}

impl Scheduler {
    /// Create a new scheduler with the given interval
    pub fn new(interval: ScanInterval) -> Self {
        Self {
            config: ScheduleConfig {
                interval,
                ..Default::default()
            },
        }
    }

    /// Create scheduler from configuration file
    pub fn from_config(config: ScheduleConfig) -> Self {
        Self { config }
    }

    /// Load configuration from quality.toml
    pub fn load_config() -> Result<ScheduleConfig> {
        let config_file = gido_paths::config_dir().join("quality.toml");

        if !config_file.exists() {
            return Ok(ScheduleConfig::default());
        }

        let contents = std::fs::read_to_string(&config_file)
            .map_err(|e| SchedulerError::Io(e.to_string()))?;

        // Parse the schedule section
        let config: QualityToml = toml::from_str(&contents)
            .map_err(|e| SchedulerError::Serialization(e.to_string()))?;

        Ok(config.schedule.unwrap_or_default())
    }

    /// Save configuration to quality.toml
    pub fn save_config(config: &ScheduleConfig) -> Result<()> {
        let config_file = gido_paths::config_dir().join("quality.toml");

        // Read existing config or create new
        let mut quality_toml = if config_file.exists() {
            let contents = std::fs::read_to_string(&config_file)
                .map_err(|e| SchedulerError::Io(e.to_string()))?;
            toml::from_str(&contents)
                .map_err(|e| SchedulerError::Serialization(e.to_string()))?
        } else {
            QualityToml::default()
        };

        quality_toml.schedule = Some(config.clone());

        let toml_str = toml::to_string_pretty(&quality_toml)
            .map_err(|e| SchedulerError::Serialization(e.to_string()))?;

        // Ensure config directory exists
        std::fs::create_dir_all(gido_paths::config_dir())
            .map_err(|e| SchedulerError::Io(e.to_string()))?;

        std::fs::write(&config_file, toml_str)
            .map_err(|e| SchedulerError::Io(e.to_string()))?;

        Ok(())
    }

    /// Start the scheduler (runs indefinitely)
    pub async fn start(&self) -> Result<()> {
        if !self.config.enabled {
            return Err(SchedulerError::InvalidConfig(
                "Scheduler is not enabled".to_string()
            ));
        }

        let mut ticker = interval(self.config.interval.duration());

        println!("Scheduler started: scanning every {:?}", self.config.interval.duration());

        loop {
            ticker.tick().await;

            if let Err(e) = self.run_scan() {
                eprintln!("Scan failed: {}", e);
            }
        }
    }

    /// Run a single scan and save snapshot
    pub fn run_scan(&self) -> Result<QualitySnapshot> {
        use crate::code_quality::QualityGate;

        let gate = QualityGate::new(crate::code_quality::GateConfig::default());
        let result = gate.evaluate_project(&self.config.scan_path)
            .map_err(|e| SchedulerError::ScanFailed(e))?;

        let snapshot = QualitySnapshot::new(
            result.trust_score,
            result.test_coverage,
            result.mapping_coverage,
            result.violations.critical,
            result.violations.high,
            result.violations.medium,
            result.violations.low,
        );

        self.save_snapshot(&snapshot)?;

        println!("Scan completed: TRUST={:.2}, Coverage={:.1}%",
            snapshot.trust_score, snapshot.test_coverage * 100.0);

        // Cleanup old snapshots
        self.cleanup_old_snapshots()?;

        Ok(snapshot)
    }

    /// Save snapshot to trends directory
    fn save_snapshot(&self, snapshot: &QualitySnapshot) -> Result<()> {
        let trends_dir = gido_paths::data_dir().join("trends");

        std::fs::create_dir_all(&trends_dir)
            .map_err(|e| SchedulerError::Io(e.to_string()))?;

        let snapshot_file = trends_dir.join(&snapshot.filename());
        let json = serde_json::to_string_pretty(snapshot)
            .map_err(|e| SchedulerError::Serialization(e.to_string()))?;

        std::fs::write(snapshot_file, json)
            .map_err(|e| SchedulerError::Io(e.to_string()))?;

        Ok(())
    }

    /// Clean up snapshots older than max_snapshot_age_days
    fn cleanup_old_snapshots(&self) -> Result<()> {
        let trends_dir = gido_paths::data_dir().join("trends");

        if !trends_dir.exists() {
            return Ok(());
        }

        let max_age = chrono::Duration::days(self.config.max_snapshot_age_days as i64);
        let cutoff = chrono::Utc::now() - max_age;

        let entries = std::fs::read_dir(&trends_dir)
            .map_err(|e| SchedulerError::Io(e.to_string()))?;

        for entry in entries.flatten() {
            let path = entry.path();

            if !path.is_file() {
                continue;
            }

            // Extract date from filename
            let filename = path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");

            if let Some(date_str) = filename.strip_prefix("quality-snapshot-") {
                if let Some(date_str) = date_str.strip_suffix(".json") {
                    if let Ok(snapshot_date) = chrono::DateTime::parse_from_rfc3339(&format!("{}T00:00:00Z", date_str)) {
                        if snapshot_date <= cutoff {
                            // Delete old snapshot
                            let _ = std::fs::remove_file(&path);
                            println!("Removed old snapshot: {}", filename);
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Load historical snapshots
    pub fn load_snapshots() -> Result<Vec<QualitySnapshot>> {
        let trends_dir = gido_paths::data_dir().join("trends");

        if !trends_dir.exists() {
            return Ok(Vec::new());
        }

        let mut snapshots = Vec::new();
        let entries = std::fs::read_dir(&trends_dir)
            .map_err(|e| SchedulerError::Io(e.to_string()))?;

        for entry in entries.flatten() {
            let path = entry.path();

            if !path.is_file() {
                continue;
            }

            if let Ok(json) = std::fs::read_to_string(&path) {
                if let Ok(snapshot) = serde_json::from_str::<QualitySnapshot>(&json) {
                    snapshots.push(snapshot);
                }
            }
        }

        // Sort by timestamp
        snapshots.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        Ok(snapshots)
    }
}

/// Quality.toml configuration structure
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct QualityToml {
    schedule: Option<ScheduleConfig>,
}

/// Git hook types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitHook {
    PreCommit,
    PrePush,
}

impl GitHook {
    /// Get the hook filename
    pub fn filename(&self) -> &str {
        match self {
            GitHook::PreCommit => "pre-commit",
            GitHook::PrePush => "pre-push",
        }
    }

    /// Get the hook script content
    pub fn script_content(&self) -> &'static str {
        match self {
            GitHook::PreCommit => r#"#!/bin/sh
# GIDO Pre-Commit Hook - Quick quality check (secrets only)
# Installed by GIDO quality scheduler

gido check gate check --max-critical 0 --continue-on-fail || {
    echo "⚠️  Critical issues found (secrets, etc.)"
    echo "Run 'gido check gate check' for details"
    exit 1
}
"#,
            GitHook::PrePush => r#"#!/bin/sh
# GIDO Pre-Push Hook - Full quality gate
# Installed by GIDO quality scheduler

echo "Running quality gate before push..."

gido check gate check || {
    echo "❌ Quality gate failed"
    echo "Push aborted. Fix issues or use --no-verify to bypass"
    exit 1
}

echo "✓ Quality gate passed"
"#,
        }
    }
}

/// Install git hooks for quality checks
pub fn install_git_hooks(hooks: &[GitHook]) -> Result<()> {
    let git_dir = find_git_dir()?;

    for hook in hooks {
        let hook_file = git_dir.join("hooks").join(hook.filename());

        let content = hook.script_content();

        std::fs::write(&hook_file, content)
            .map_err(|e| SchedulerError::Io(format!("Failed to write {}: {}", hook.filename(), e)))?;

        // Make hook executable on Unix
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&hook_file)
                .map_err(|e| SchedulerError::Io(e.to_string()))?
                .permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&hook_file, perms)
                .map_err(|e| SchedulerError::Io(e.to_string()))?;
        }

        println!("Installed git hook: {}", hook.filename());
    }

    Ok(())
}

/// Find the .git directory
fn find_git_dir() -> Result<PathBuf> {
    let mut current = std::env::current_dir()
        .map_err(|e| SchedulerError::Io(e.to_string()))?;

    loop {
        let git_dir = current.join(".git");

        if git_dir.exists() {
            return Ok(git_dir);
        }

        if !current.pop() {
            return Err(SchedulerError::Io(
                "Git repository not found".to_string()
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scan_interval_duration() {
        assert_eq!(ScanInterval::Hourly.duration(), Duration::from_secs(3600));
        assert_eq!(ScanInterval::Daily.duration(), Duration::from_secs(86400));
        assert_eq!(ScanInterval::Weekly.duration(), Duration::from_secs(604800));
    }

    #[test]
    fn test_scan_interval_from_str() {
        assert_eq!(ScanInterval::from_str("hourly").unwrap(), ScanInterval::Hourly);
        assert_eq!(ScanInterval::from_str("DAILY").unwrap(), ScanInterval::Daily);
        assert_eq!(ScanInterval::from_str("Weekly").unwrap(), ScanInterval::Weekly);
        assert!(ScanInterval::from_str("invalid").is_err());
    }

    #[test]
    fn test_scan_interval_as_str() {
        assert_eq!(ScanInterval::Hourly.as_str(), "hourly");
        assert_eq!(ScanInterval::Daily.as_str(), "daily");
        assert_eq!(ScanInterval::Weekly.as_str(), "weekly");
    }

    #[test]
    fn test_quality_snapshot_new() {
        let snapshot = QualitySnapshot::new(0.8, 0.75, 0.9, 0, 1, 2, 3);

        assert_eq!(snapshot.trust_score, 0.8);
        assert_eq!(snapshot.test_coverage, 0.75);
        assert_eq!(snapshot.mapping_coverage, 0.9);
        assert_eq!(snapshot.critical_violations, 0);
        assert_eq!(snapshot.high_violations, 1);
        assert!(snapshot.timestamp.len() > 0);
    }

    #[test]
    fn test_quality_snapshot_filename() {
        let snapshot = QualitySnapshot::new(0.8, 0.75, 0.9, 0, 1, 2, 3);
        let filename = snapshot.filename();
        assert!(filename.starts_with("quality-snapshot-"));
        assert!(filename.ends_with(".json"));
    }

    #[test]
    fn test_schedule_config_default() {
        let config = ScheduleConfig::default();
        assert_eq!(config.interval, ScanInterval::Daily);
        assert_eq!(config.enabled, false);
        assert_eq!(config.scan_path, ".");
        assert_eq!(config.max_snapshot_age_days, 90);
    }

    #[test]
    fn test_scheduler_creation() {
        let scheduler = Scheduler::new(ScanInterval::Hourly);
        assert_eq!(scheduler.config.interval, ScanInterval::Hourly);
        assert_eq!(scheduler.config.enabled, false);
    }

    #[test]
    fn test_scheduler_from_config() {
        let config = ScheduleConfig {
            interval: ScanInterval::Weekly,
            enabled: true,
            scan_path: "./src".to_string(),
            max_snapshot_age_days: 30,
        };

        let scheduler = Scheduler::from_config(config.clone());
        assert_eq!(scheduler.config.interval, ScanInterval::Weekly);
        assert_eq!(scheduler.config.enabled, true);
        assert_eq!(scheduler.config.scan_path, "./src");
        assert_eq!(scheduler.config.max_snapshot_age_days, 30);
    }

    #[test]
    fn test_git_hook_filenames() {
        assert_eq!(GitHook::PreCommit.filename(), "pre-commit");
        assert_eq!(GitHook::PrePush.filename(), "pre-push");
    }

    #[test]
    fn test_git_hook_script_content() {
        let pre_commit = GitHook::PreCommit.script_content();
        assert!(pre_commit.contains("gido check gate check"));
        assert!(pre_commit.contains("Pre-Commit Hook"));

        let pre_push = GitHook::PrePush.script_content();
        assert!(pre_push.contains("gido check gate check"));
        assert!(pre_push.contains("Pre-Push Hook"));
    }

    #[test]
    fn test_snapshot_serialization() {
        let snapshot = QualitySnapshot::new(0.8, 0.75, 0.9, 0, 1, 2, 3);

        let json = serde_json::to_string(&snapshot).unwrap();
        assert!(json.contains("\"trust_score\":0.8"));
        assert!(json.contains("\"test_coverage\":0.75"));

        let deserialized: QualitySnapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.trust_score, snapshot.trust_score);
        assert_eq!(deserialized.test_coverage, snapshot.test_coverage);
    }

    #[test]
    fn test_config_serialization() {
        let config = ScheduleConfig::default();

        let json = serde_json::to_string(&config).unwrap();
        assert!(json.contains("\"daily\""));

        let deserialized: ScheduleConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.interval, ScanInterval::Daily);
    }
}
