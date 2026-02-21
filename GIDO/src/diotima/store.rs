use super::types::*;
use std::fs;
use std::io::{BufRead, Write};
use std::path::PathBuf;

/// Maximum number of Eros cycles before suggesting maintenance mode.
const MAX_CYCLES: u32 = 5;

/// Event-sourced store for deficiency tracking.
///
/// Manages `.gido/data/deficiency/history.jsonl` as an append-only log.
/// Current state is always rebuilt from the full event history (Source of Truth).
pub struct DeficiencyStore {
    base_dir: PathBuf,
}

impl DeficiencyStore {
    /// Creates a new store rooted at the given directory.
    pub fn new(base_dir: PathBuf) -> Self {
        fs::create_dir_all(&base_dir).ok();
        Self { base_dir }
    }

    /// Creates a store using the project's standard data directory.
    pub fn from_project() -> Self {
        let dir = crate::gido_paths::data_dir().join("deficiency");
        Self::new(dir)
    }

    fn history_path(&self) -> PathBuf {
        self.base_dir.join("history.jsonl")
    }

    /// Appends a single event to the history log.
    pub fn append_event(&self, event: &StoredDeficiencyEvent) -> Result<(), String> {
        let line = serde_json::to_string(event).map_err(|e| e.to_string())?;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.history_path())
            .map_err(|e| e.to_string())?;
        writeln!(file, "{}", line).map_err(|e| e.to_string())
    }

    /// Loads all events for a specific spec.
    pub fn load_events(&self, spec_name: &str) -> Result<Vec<StoredDeficiencyEvent>, String> {
        let path = self.history_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let file = fs::File::open(&path).map_err(|e| e.to_string())?;
        let reader = std::io::BufReader::new(file);
        let mut events = Vec::new();
        for line in reader.lines() {
            let line = line.map_err(|e| e.to_string())?;
            if line.trim().is_empty() {
                continue;
            }
            let event: StoredDeficiencyEvent =
                serde_json::from_str(&line).map_err(|e| e.to_string())?;
            if event.spec_name == spec_name {
                events.push(event);
            }
        }
        Ok(events)
    }

    /// Loads all events across all specs.
    pub fn load_all_events(&self) -> Result<Vec<StoredDeficiencyEvent>, String> {
        let path = self.history_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let file = fs::File::open(&path).map_err(|e| e.to_string())?;
        let reader = std::io::BufReader::new(file);
        let mut events = Vec::new();
        for line in reader.lines() {
            let line = line.map_err(|e| e.to_string())?;
            if line.trim().is_empty() {
                continue;
            }
            let event: StoredDeficiencyEvent =
                serde_json::from_str(&line).map_err(|e| e.to_string())?;
            events.push(event);
        }
        Ok(events)
    }

    /// Rebuilds the list of currently open deficiencies from event history.
    ///
    /// Discovered and Escalated events add/update a deficiency in the open set.
    /// Resolved events remove a deficiency from the open set.
    pub fn rebuild_current(&self, spec_name: &str) -> Result<Vec<Deficiency>, String> {
        let events = self.load_events(spec_name)?;
        let mut open: std::collections::HashMap<String, Deficiency> =
            std::collections::HashMap::new();
        for event in &events {
            match event.event_type {
                DeficiencyEventType::Discovered | DeficiencyEventType::Escalated => {
                    open.insert(event.deficiency.id.clone(), event.deficiency.clone());
                }
                DeficiencyEventType::Resolved => {
                    open.remove(&event.deficiency.id);
                }
            }
        }
        Ok(open.into_values().collect())
    }

    /// Returns a summary of the current (latest) Eros cycle for a spec.
    pub fn get_current_cycle(&self, spec_name: &str) -> Result<ErosCycleSummary, String> {
        let events = self.load_events(spec_name)?;
        let max_cycle = events.iter().map(|e| e.cycle).max().unwrap_or(1);
        let cycle_events: Vec<_> = events.iter().filter(|e| e.cycle == max_cycle).collect();
        let resolved = cycle_events
            .iter()
            .filter(|e| matches!(e.event_type, DeficiencyEventType::Resolved))
            .count();
        let escalated = cycle_events
            .iter()
            .filter(|e| matches!(e.event_type, DeficiencyEventType::Escalated))
            .count();
        Ok(ErosCycleSummary {
            spec_name: spec_name.into(),
            cycle_number: max_cycle,
            started_at: cycle_events
                .first()
                .map(|e| e.timestamp)
                .unwrap_or_else(chrono::Utc::now),
            current_layer: cycle_events
                .last()
                .map(|e| e.layer)
                .unwrap_or(DiotimaLayer::Functional),
            resolved_count: resolved,
            escalated_count: escalated,
            total_deficiencies: cycle_events.len(),
        })
    }

    /// Detects diminishing returns: three consecutive cycles where resolved
    /// count keeps decreasing (newest <= middle <= oldest).
    pub fn should_suggest_maintenance(cycles: &[ErosCycleSummary]) -> bool {
        if cycles.len() < 3 {
            return false;
        }
        let recent: Vec<_> = cycles.iter().rev().take(3).collect();
        // recent[0] = newest, recent[2] = oldest
        recent[0].resolved_count <= recent[1].resolved_count
            && recent[1].resolved_count <= recent[2].resolved_count
    }

    /// Returns true if the cycle number has reached or exceeded the maximum.
    pub fn max_cycles_reached(cycle_number: u32) -> bool {
        cycle_number >= MAX_CYCLES
    }
}
