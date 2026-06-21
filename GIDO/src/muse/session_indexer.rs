//! Session History Search Indexer
//!
//! Indexes Sponte experiment outcomes for cross-session search.
//! Uses QMD when available, falls back to in-memory substring search.

use super::search::qmd_client::{QmdClient, QmdConfig};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Summary of a single Sponte experiment round, suitable for search indexing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentSummary {
    /// Format: "{project}/{track}"
    pub session_id: String,
    pub round: u32,
    /// "keep", "discard", or "crash"
    pub verdict: String,
    pub metric_value: Option<f64>,
    pub hypothesis: String,
    pub timestamp: String,
    /// Extracted from belief update descriptions.
    pub key_insights: Vec<String>,
}

/// Indexes experiment summaries for search across past Sponte sessions.
pub struct SessionIndexer {
    qmd: QmdClient,
    collection: String,
    summaries: Vec<ExperimentSummary>,
    index_dir: PathBuf,
}

fn safe_index_file_stem(value: &str, fallback: &str) -> String {
    let mut stem = String::new();
    let mut last_was_dash = false;

    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            stem.push(ch.to_ascii_lowercase());
            last_was_dash = false;
        } else if !last_was_dash {
            stem.push('-');
            last_was_dash = true;
        }

        if stem.len() >= 96 {
            break;
        }
    }

    let stem = stem.trim_matches('-');
    if stem.is_empty() {
        fallback.to_string()
    } else {
        stem.to_string()
    }
}

impl SessionIndexer {
    /// Creates a new indexer with default QMD config.
    pub fn new(project: &str) -> Self {
        let project_key = safe_index_file_stem(project, "project");
        let index_dir = std::env::temp_dir()
            .join("gido-session-index")
            .join(&project_key);
        Self {
            qmd: QmdClient::new(QmdConfig::default()),
            collection: format!("sponte-sessions-{project_key}"),
            summaries: Vec::new(),
            index_dir,
        }
    }

    /// Adds a summary to QMD collection and in-memory cache.
    /// On QMD failure, only the in-memory cache is updated.
    pub fn index_experiment(&mut self, summary: ExperimentSummary) -> Result<(), String> {
        let doc = serde_json::to_string_pretty(&summary)
            .map_err(|e| format!("serialize ExperimentSummary: {e}"))?;
        ensure_real_dir(&self.index_dir)?;
        let session_key = safe_index_file_stem(&summary.session_id, "session");
        let filename = format!("{}_R{}.json", session_key, summary.round);
        write_index_file_no_follow(&self.index_dir.join(&filename), &doc)?;
        if self.qmd.is_available() {
            let dir = self.index_dir.to_str().unwrap_or("/tmp/gido-session-index");
            if let Err(e) = self.qmd.add_collection(&self.collection, dir) {
                eprintln!("  [session_indexer] QMD add_collection failed: {e}");
            }
        }
        self.summaries.push(summary);
        Ok(())
    }

    /// Searches QMD if available, falls back to in-memory substring search.
    pub async fn search_sessions(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<ExperimentSummary>, String> {
        if self.qmd.is_available() {
            if let Ok(results) = self.qmd.search(query, Some(&self.collection)).await {
                let mut found: Vec<ExperimentSummary> = results
                    .into_iter()
                    .filter_map(|r| serde_json::from_str(&r.snippet).ok())
                    .collect();
                found.truncate(limit);
                return Ok(found);
            }
        }
        let q = query.to_lowercase();
        let mut matches: Vec<&ExperimentSummary> = self
            .summaries
            .iter()
            .filter(|s| {
                format!(
                    "{} {} {} {:?}",
                    s.session_id, s.hypothesis, s.verdict, s.key_insights
                )
                .to_lowercase()
                .contains(&q)
            })
            .collect();
        matches.truncate(limit);
        Ok(matches.into_iter().cloned().collect())
    }

    /// Returns the last N summaries from the in-memory cache (zero cost).
    pub fn recent_summaries(&self, count: usize) -> Vec<ExperimentSummary> {
        let start = self.summaries.len().saturating_sub(count);
        self.summaries[start..].to_vec()
    }

    /// Reads an experiments.jsonl file and converts entries to ExperimentSummary.
    pub fn load_from_disk(path: &Path) -> Result<Vec<ExperimentSummary>, String> {
        if !path_exists_no_follow(path) {
            return Ok(Vec::new());
        }
        if !is_real_file(path) {
            return Err(format!(
                "experiments.jsonl is not a real file: {}",
                path.display()
            ));
        }
        let content =
            std::fs::read_to_string(path).map_err(|e| format!("experiments.jsonl read: {e}"))?;
        content
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(parse_jsonl_to_summary)
            .collect()
    }

    /// Number of cached summaries.
    pub fn summaries_count(&self) -> usize {
        self.summaries.len()
    }
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn ensure_real_dir(path: &Path) -> Result<(), String> {
    if path_exists_no_follow(path) {
        if is_real_dir(path) {
            return Ok(());
        }
        return Err(format!(
            "index path is not a real directory: {}",
            path.display()
        ));
    }

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        ensure_real_dir(parent)?;
    }
    match std::fs::create_dir(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists && is_real_dir(path) => Ok(()),
        Err(err) => Err(format!("create index dir: {err}")),
    }
}

fn write_index_file_no_follow(path: &Path, content: &str) -> Result<(), String> {
    if path_exists_no_follow(path) && !is_real_file(path) {
        return Err(format!("index path is not a real file: {}", path.display()));
    }
    if let Some(parent) = path.parent() {
        ensure_real_dir(parent)?;
    }
    std::fs::write(path, content).map_err(|e| format!("write index file: {e}"))
}

fn parse_jsonl_to_summary(line: &str) -> Result<ExperimentSummary, String> {
    #[derive(Deserialize)]
    struct Raw {
        experiment_id: String,
        track: String,
        #[serde(default)]
        timestamp: String,
        #[serde(default)]
        description: String,
        #[serde(default)]
        metric_value: f64,
        status: String,
    }
    let r: Raw = serde_json::from_str(line).map_err(|e| format!("JSONL parse: {e}"))?;
    Ok(ExperimentSummary {
        session_id: r.track,
        round: extract_round_number(&r.experiment_id),
        verdict: r.status.to_lowercase(),
        metric_value: Some(r.metric_value),
        hypothesis: r.description,
        timestamp: r.timestamp,
        key_insights: Vec::new(),
    })
}

fn extract_round_number(id: &str) -> u32 {
    id.strip_prefix('R')
        .and_then(|rest| {
            rest.split(|c: char| !c.is_ascii_digit())
                .next()?
                .parse()
                .ok()
        })
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk(round: u32, v: &str, h: &str) -> ExperimentSummary {
        ExperimentSummary {
            session_id: "t/c".into(),
            round,
            verdict: v.into(),
            metric_value: Some(42.0 + round as f64),
            hypothesis: h.into(),
            timestamp: "2026-04-06T00:00:00Z".into(),
            key_insights: vec!["i".into()],
        }
    }

    #[test]
    fn test_creation_and_recent() {
        let mut idx = SessionIndexer::new("p");
        for i in 0..5u32 {
            idx.summaries.push(mk(i, "keep", "h"));
        }
        let s = &idx.summaries[3];
        assert_eq!(s.round, 3);
        assert_eq!(&s.verdict, "keep");
        assert_eq!(s.metric_value, Some(45.0));
        assert_eq!(idx.summaries_count(), 5);
        let r = idx.recent_summaries(3);
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].round, 2);
        assert_eq!(r[2].round, 4);
        assert_eq!(idx.recent_summaries(100).len(), 5);
    }

    #[test]
    fn test_indexer_sanitizes_project_path_component() {
        let idx = SessionIndexer::new("../outside");

        assert!(idx.index_dir.ends_with("outside"));
        assert_eq!(idx.collection, "sponte-sessions-outside");
    }

    #[test]
    fn test_index_experiment_sanitizes_session_filename() {
        let mut idx = SessionIndexer::new("session-index-test");
        let mut summary = mk(7, "keep", "h");
        summary.session_id = "../outside".to_string();

        idx.index_experiment(summary).unwrap();

        let expected = idx.index_dir.join("outside_R7.json");
        assert!(expected.exists());
        assert!(!idx
            .index_dir
            .parent()
            .unwrap()
            .join("outside_R7.json")
            .exists());

        let _ = std::fs::remove_file(expected);
    }

    #[test]
    fn test_concurrent_indexers_share_project_dir_without_race() {
        let project = format!(
            "session-index-race-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let base_dir = std::env::temp_dir()
            .join("gido-session-index")
            .join(&project);
        let _ = std::fs::remove_dir_all(&base_dir);

        let mut handles = Vec::new();
        for i in 0..16u32 {
            let project = project.clone();
            handles.push(std::thread::spawn(move || {
                let mut idx = SessionIndexer::new(&project);
                let mut summary = mk(i, "keep", "h");
                summary.session_id = format!("race/{i}");
                idx.index_experiment(summary)
            }));
        }

        let results: Vec<Result<(), String>> = handles
            .into_iter()
            .map(|handle| handle.join().expect("thread join"))
            .collect();
        assert!(
            results.iter().all(Result::is_ok),
            "concurrent index writes failed: {results:?}"
        );

        let _ = std::fs::remove_dir_all(base_dir);
    }

    #[test]
    fn test_in_memory_search() {
        let mut idx = SessionIndexer::new("p");
        idx.summaries.push(mk(1, "keep", "add error handling"));
        idx.summaries.push(mk(2, "discard", "buffer size"));
        idx.summaries
            .push(mk(3, "crash", "refactor error pipeline"));
        let rt = tokio::runtime::Runtime::new().unwrap();
        let res = rt.block_on(idx.search_sessions("error", 10)).unwrap();
        assert_eq!((res.len(), res[0].round, res[1].round), (2, 1, 3));
    }

    #[test]
    fn test_search_limit() {
        let mut idx = SessionIndexer::new("p");
        for i in 0..10u32 {
            idx.summaries.push(mk(i, "keep", "kw"));
        }
        let rt = tokio::runtime::Runtime::new().unwrap();
        assert_eq!(rt.block_on(idx.search_sessions("kw", 3)).unwrap().len(), 3);
    }

    #[test]
    fn test_load_from_disk() {
        let dir = std::env::temp_dir().join("gido_si_test");
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("e.jsonl");
        std::fs::write(&p, concat!(
            r#"{"experiment_id":"R1W1","track":"p/s","timestamp":"t","description":"h1","metric_value":85.5,"status":"KEEP"}"#,
            "\n",
            r#"{"experiment_id":"R2W1","track":"p/s","timestamp":"t","description":"h2","metric_value":72.0,"status":"DISCARD"}"#,
        )).unwrap();
        let r = SessionIndexer::load_from_disk(&p).unwrap();
        assert_eq!(r.len(), 2);
        assert_eq!(&r[0].verdict, "keep");
        assert_eq!(r[0].metric_value, Some(85.5));
        assert_eq!(r[1].round, 2);
        assert_eq!(&r[1].verdict, "discard");
    }

    #[test]
    fn test_load_missing_and_rounds() {
        assert!(SessionIndexer::load_from_disk(Path::new("/no/file"))
            .unwrap()
            .is_empty());
        assert_eq!(extract_round_number("R3W1"), 3);
        assert_eq!(extract_round_number("R10W2"), 10);
        assert_eq!(extract_round_number("x"), 0);
    }

    #[cfg(unix)]
    #[test]
    fn load_from_disk_rejects_symlinked_jsonl() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(
            outside.path(),
            r#"{"experiment_id":"R1W1","track":"p/s","status":"KEEP"}"#,
        )
        .unwrap();
        let link = dir.path().join("experiments.jsonl");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();

        assert!(SessionIndexer::load_from_disk(&link).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn index_experiment_rejects_symlinked_index_dir() {
        let root = tempfile::TempDir::new().unwrap();
        let outside = tempfile::TempDir::new().unwrap();
        let index_dir = root.path().join("index");
        std::os::unix::fs::symlink(outside.path(), &index_dir).unwrap();
        let mut indexer = SessionIndexer {
            qmd: QmdClient::new(QmdConfig::default()),
            collection: "test".to_string(),
            summaries: Vec::new(),
            index_dir,
        };

        assert!(indexer
            .index_experiment(mk(1, "keep", "hypothesis"))
            .is_err());
        assert_eq!(indexer.summaries_count(), 0);
        assert!(!outside.path().join("t-c_R1.json").exists());
    }
}
