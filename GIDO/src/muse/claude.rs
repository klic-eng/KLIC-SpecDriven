//! Claude Code 스킬 연동
//!
//! MUSE와 Claude Code를 통합하는 스킬 로직

pub mod hooks;

use crate::muse::instincts::{Instinct, InstinctStore};
use crate::muse::memvid_store::{MemvidEntry, MuseStore};
use crate::muse::scopes::ScopeRegistry;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// MUSE Claude Code 스킬
pub struct MuseSkill {
    base_path: PathBuf,
    instincts: InstinctStore,
}

#[derive(Debug, Clone, Default)]
struct StoreStatus {
    total_observations: usize,
    total_patterns: usize,
    total_instincts: usize,
    total_suggestions: usize,
    acceptance_rate: f64,
}

#[derive(Debug, Clone)]
struct PatternSummary {
    id: String,
    description: String,
    domain: String,
    confidence: f64,
}

impl MuseSkill {
    /// 새 스킬 인스턴스 생성
    pub fn new(base_path: PathBuf) -> Result<Self> {
        let instincts_path = base_path.join("instincts");
        let instincts = InstinctStore::new(&instincts_path);

        Ok(Self {
            base_path,
            instincts,
        })
    }

    /// 스킬 실행 (Claude Code에서 호출)
    pub fn execute(&self, command: &str, args: &[String]) -> Result<String> {
        match command {
            "patterns" => self.cmd_patterns(args),
            "instincts" => self.cmd_instincts(args),
            "memory" => self.cmd_memory(args),
            "search" => self.cmd_search(args),
            "evolve" => self.cmd_evolve(args),
            "" | "status" | "dashboard" => self.cmd_dashboard(),
            _ => Err(anyhow::anyhow!("Unknown command: {}", command)),
        }
    }

    /// 대시보드 명령
    fn cmd_dashboard(&self) -> Result<String> {
        let status = self.get_status()?;

        Ok(format!(
            r#"
=== GIDO MUSE Dashboard ===

Total Observations: {}
Detected Patterns: {}
Learned Instincts: {}
Pending Suggestions: {}
Acceptance Rate: {:.1}%

Active Domains:
{}

Last Analysis: {}
"#,
            status.total_observations,
            status.total_patterns,
            status.total_instincts,
            status.total_suggestions,
            status.acceptance_rate,
            if status.active_domains.is_empty() {
                "None".to_string()
            } else {
                status.active_domains.join(", ")
            },
            status.last_analysis
        ))
    }

    /// 패턴 명령
    fn cmd_patterns(&self, _args: &[String]) -> Result<String> {
        let patterns = self.load_pattern_summaries().unwrap_or_default();
        let mut output = "=== MUSE Patterns ===\n\n".to_string();

        if patterns.is_empty() {
            output.push_str("No patterns found. Run MUSE analysis to collect patterns.\n");
            return Ok(output);
        }

        for pattern in patterns.iter().take(10) {
            output.push_str(&format!(
                "[{}] confidence: {:.2}\nPattern: {}\nDomain: {}\n\n",
                pattern.id, pattern.confidence, pattern.description, pattern.domain
            ));
        }

        if patterns.len() > 10 {
            output.push_str(&format!("... and {} more\n", patterns.len() - 10));
        }

        Ok(output)
    }

    /// 본능 명령
    fn cmd_instincts(&self, args: &[String]) -> Result<String> {
        let domain = args.first().map(|s| s.as_str());

        let instincts = if let Some(d) = domain {
            self.instincts
                .list_by_domain(d)
                .map_err(|e| anyhow::anyhow!("Failed to list instincts: {}", e))?
        } else {
            self.instincts
                .list_all()
                .map_err(|e| anyhow::anyhow!("Failed to list instincts: {}", e))?
        };

        let mut output = format!("=== MUSE Instincts: {} ===\n\n", domain.unwrap_or("all"));

        if instincts.is_empty() {
            output.push_str("No instincts found. Use MUSE to learn patterns from your work.\n");
            return Ok(output);
        }

        for instinct in instincts.iter().take(10) {
            output.push_str(&format!(
                "[{}] confidence: {:.2}\nTrigger: {}\nAction: {}\nEvidence: {}\nDomain: {}\n\n",
                instinct.id,
                instinct.confidence,
                instinct.trigger,
                instinct.action,
                instinct.evidence,
                instinct.category
            ));
        }

        if instincts.len() > 10 {
            output.push_str(&format!("... and {} more\n", instincts.len() - 10));
        }

        Ok(output)
    }

    /// 메모리 명령
    fn cmd_memory(&self, _args: &[String]) -> Result<String> {
        // Read MEMORY.md
        let memory_path = self.base_path.join("memory.md");
        match read_optional_text_no_follow(&memory_path, "memory.md")
            .map_err(|e| anyhow::anyhow!(e))?
        {
            Some(content) => Ok(format!("=== MUSE Memory ===\n\n{}\n", content)),
            None => Ok("=== MUSE Memory ===\n\nNo memory file found.\n".to_string()),
        }
    }

    /// 검색 명령
    fn cmd_search(&self, args: &[String]) -> Result<String> {
        if args.is_empty() {
            return Err(anyhow::anyhow!("Search query required"));
        }

        let query = args.join(" ");
        let results = self.search_store(&query).unwrap_or_default();

        Ok(format_search_results(&query, &results))
    }

    /// 진화 명령
    fn cmd_evolve(&self, args: &[String]) -> Result<String> {
        let domain = args
            .iter()
            .find(|a| a.starts_with("--domain="))
            .and_then(|a| a.strip_prefix("--domain="))
            .or_else(|| {
                args.iter()
                    .position(|a| a == "--domain")
                    .and_then(|i| args.get(i + 1).map(|s| s.as_str()))
            });

        let domain = domain.context("--domain argument required")?;

        let instincts = self
            .instincts
            .list_by_domain(domain)
            .map_err(|e| anyhow::anyhow!("Failed to list instincts: {}", e))?;

        if instincts.len() < 3 {
            return Ok(format!(
                "Domain '{}' has only {} instincts (need 3+ for evolution)",
                domain,
                instincts.len()
            ));
        }

        // 진화 제안 생성
        let suggestion = self.generate_evolution(domain, &instincts)?;

        Ok(format!(
            "=== Evolution Suggestion for {} ===\n\nType: {}\nTitle: {}\n\n{}\n\nConfidence: {:.0}%",
            domain,
            suggestion.suggestion_type,
            suggestion.title,
            suggestion.description,
            suggestion.confidence * 100.0
        ))
    }

    /// 컨텍스트 주입 (스킬 활성화 시 자동 호출)
    pub fn inject_context(&self, _current_query: Option<&str>) -> String {
        // Read SOUL.md
        let soul_path = self.base_path.join("soul.md");
        let soul = read_optional_text_no_follow(&soul_path, "soul.md")
            .ok()
            .flatten()
            .unwrap_or_else(|| "# GIDO MUSE Soul\n\nTDD Guide persona active.".to_string());

        // Read MEMORY.md
        let memory_path = self.base_path.join("memory.md");
        let memory = read_optional_text_no_follow(&memory_path, "memory.md")
            .ok()
            .flatten()
            .unwrap_or_else(|| "# GIDO MUSE Memory\n\nProject patterns and learnings.".to_string());

        format!(
            r#"
# GIDO MUSE Context

## SOUL
{}

## MEMORY
{}
"#,
            soul, memory
        )
    }

    /// 상태 조회
    fn get_status(&self) -> Result<MuseStatus> {
        let instincts = self
            .instincts
            .list_all()
            .map_err(|e| anyhow::anyhow!("Failed to list instincts: {}", e))
            .unwrap_or_default();

        // Active domains from instincts
        let mut domains = std::collections::HashSet::new();
        for instinct in &instincts {
            domains.insert(instinct.category.clone());
        }

        let store_status = self.load_store_status().unwrap_or_default();
        let total_instincts = instincts.len().max(store_status.total_instincts);

        Ok(MuseStatus {
            total_observations: store_status.total_observations,
            total_patterns: store_status.total_patterns,
            total_instincts,
            total_suggestions: store_status.total_suggestions,
            acceptance_rate: store_status.acceptance_rate,
            active_domains: domains.into_iter().collect(),
            last_analysis: {
                let heartbeat_path = self.base_path.join("heartbeat.md");
                real_file_modified_debug(&heartbeat_path).unwrap_or_else(|| "Never".to_string())
            },
        })
    }

    fn load_store_status(&self) -> Option<StoreStatus> {
        let store = self.open_store_for_sync()?;
        let runtime = tokio::runtime::Runtime::new().ok()?;

        runtime
            .block_on(async {
                let total_observations = store
                    .count_by_scope(ScopeRegistry::MUSE_OBSERVATION)
                    .await?;
                let total_patterns = store.count_by_scope(ScopeRegistry::MUSE_PATTERN).await?;
                let total_instincts = store.count_by_scope(ScopeRegistry::MUSE_INSTINCT).await?;
                let total_suggestions =
                    store.count_by_scope(ScopeRegistry::MUSE_SUGGESTION).await?;
                let feedback = store
                    .get_json_by_scope(ScopeRegistry::MUSE_FEEDBACK)
                    .await?;

                Ok::<StoreStatus, String>(StoreStatus {
                    total_observations,
                    total_patterns,
                    total_instincts,
                    total_suggestions,
                    acceptance_rate: acceptance_rate_from_feedback(&feedback),
                })
            })
            .ok()
    }

    fn load_pattern_summaries(&self) -> Option<Vec<PatternSummary>> {
        let store = self.open_store_for_sync()?;
        let runtime = tokio::runtime::Runtime::new().ok()?;

        runtime
            .block_on(async {
                let values = store.get_json_by_scope(ScopeRegistry::MUSE_PATTERN).await?;
                Ok::<Vec<PatternSummary>, String>(
                    values
                        .iter()
                        .filter_map(pattern_summary_from_value)
                        .collect(),
                )
            })
            .ok()
    }

    fn search_store(&self, query: &str) -> Option<Vec<MemvidEntry>> {
        let store = self.open_store_for_sync()?;
        let runtime = tokio::runtime::Runtime::new().ok()?;

        runtime
            .block_on(async { store.search(query, 10, None, 200).await })
            .ok()
    }

    fn open_store_for_sync(&self) -> Option<MuseStore> {
        let memvid_path = self.base_path.join("knowledge.muse");
        if !memvid_path.exists() || tokio::runtime::Handle::try_current().is_ok() {
            return None;
        }

        MuseStore::open(memvid_path).ok()
    }

    /// 진화 제안 생성
    fn generate_evolution(
        &self,
        domain: &str,
        instincts: &[Instinct],
    ) -> Result<EvolutionSuggestion> {
        // 본능 클러스터링 기반 제안 생성
        let suggestion_type = match domain {
            "testing" => ClaudeSuggestionType::Skill,
            "code-style" => ClaudeSuggestionType::Rule,
            "git" => ClaudeSuggestionType::Hook,
            _ => ClaudeSuggestionType::Skill,
        };

        let confidence = if instincts.is_empty() {
            0.0
        } else {
            instincts.iter().map(|i| i.confidence).sum::<f64>() / instincts.len() as f64
        };

        Ok(EvolutionSuggestion {
            suggestion_type,
            title: format!("Evolve {} domain", domain),
            description: format!(
                "Based on {} instincts in {} domain, consider creating a {}",
                instincts.len(),
                domain,
                match suggestion_type {
                    ClaudeSuggestionType::Skill => "skill",
                    ClaudeSuggestionType::Rule => "rule",
                    ClaudeSuggestionType::Hook => "hook",
                }
            ),
            confidence,
        })
    }
}

/// MUSE 상태 정보
#[derive(Debug)]
pub struct MuseStatus {
    pub total_observations: usize,
    pub total_patterns: usize,
    pub total_instincts: usize,
    pub total_suggestions: usize,
    pub acceptance_rate: f64,
    pub active_domains: Vec<String>,
    pub last_analysis: String,
}

/// 제안 타입
#[derive(Debug, Clone, Copy)]
pub enum ClaudeSuggestionType {
    Skill,
    Rule,
    Hook,
}

impl std::fmt::Display for ClaudeSuggestionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Skill => write!(f, "skill"),
            Self::Rule => write!(f, "rule"),
            Self::Hook => write!(f, "hook"),
        }
    }
}

/// 진화 제안
#[derive(Debug)]
pub struct EvolutionSuggestion {
    pub suggestion_type: ClaudeSuggestionType,
    pub title: String,
    pub description: String,
    pub confidence: f64,
}

fn acceptance_rate_from_feedback(feedback: &[serde_json::Value]) -> f64 {
    if feedback.is_empty() {
        return 0.0;
    }

    let accepted = feedback
        .iter()
        .filter(|entry| entry.get("action").and_then(|action| action.as_str()) == Some("Accept"))
        .count();

    (accepted as f64 / feedback.len() as f64) * 100.0
}

fn pattern_summary_from_value(value: &serde_json::Value) -> Option<PatternSummary> {
    let id = value.get("id")?.as_str()?.to_string();
    let description = value
        .get("description")
        .or_else(|| value.get("pattern"))
        .and_then(|field| field.as_str())
        .unwrap_or("")
        .to_string();
    let domain = value
        .get("domain")
        .or_else(|| value.get("category"))
        .and_then(|field| field.as_str())
        .unwrap_or("unknown")
        .to_string();
    let confidence = value
        .get("confidence")
        .and_then(|field| field.as_f64())
        .unwrap_or(0.0);

    Some(PatternSummary {
        id,
        description,
        domain,
        confidence,
    })
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn read_optional_text_no_follow(
    path: &Path,
    label: &str,
) -> std::result::Result<Option<String>, String> {
    if !path_exists_no_follow(path) {
        return Ok(None);
    }
    if !is_real_file(path) {
        return Err(format!("{} is not a real file: {}", label, path.display()));
    }
    std::fs::read_to_string(path)
        .map(Some)
        .map_err(|e| format!("Failed to read {}: {}", label, e))
}

fn real_file_modified_debug(path: &Path) -> Option<String> {
    if !is_real_file(path) {
        return None;
    }
    path.symlink_metadata()
        .ok()
        .and_then(|metadata| metadata.modified().ok())
        .map(|time| format!("{:?}", time))
}

fn format_search_results(query: &str, results: &[MemvidEntry]) -> String {
    let mut output = format!("=== MUSE Search: {} ===\n\n", query);

    if results.is_empty() {
        output.push_str("No matching MUSE memories found.\n");
        return output;
    }

    for result in results {
        output.push_str(&format!(
            "[{}] score: {:.2}\n{}\n\n",
            result.uri,
            result.score.unwrap_or(0.0),
            result.text
        ));
    }

    output
}

// Re-export from hooks module for convenience
pub use hooks::SessionSummary;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acceptance_rate_from_feedback_counts_accept_actions() {
        let feedback = vec![
            serde_json::json!({"action": "Accept"}),
            serde_json::json!({"action": "Reject"}),
            serde_json::json!({"action": "Accept"}),
        ];

        let rate = acceptance_rate_from_feedback(&feedback);

        assert!((rate - (200.0 / 3.0)).abs() < 1e-9);
    }

    #[test]
    fn acceptance_rate_from_feedback_returns_zero_for_empty_feedback() {
        assert_eq!(acceptance_rate_from_feedback(&[]), 0.0);
    }

    #[test]
    fn pattern_summary_from_value_reads_pattern_fields() {
        let value = serde_json::json!({
            "id": "pattern_1",
            "pattern": "use Result",
            "category": "rust",
            "confidence": 0.82
        });

        let summary = pattern_summary_from_value(&value).expect("pattern summary");

        assert_eq!(summary.id, "pattern_1");
        assert_eq!(summary.description, "use Result");
        assert_eq!(summary.domain, "rust");
        assert_eq!(summary.confidence, 0.82);
    }

    #[test]
    fn pattern_summary_from_value_requires_id() {
        let value = serde_json::json!({"description": "missing id"});

        assert!(pattern_summary_from_value(&value).is_none());
    }

    #[test]
    fn format_search_results_lists_entries() {
        let mut entry = MemvidEntry::new(
            1,
            "gido://muse/pattern/1".to_string(),
            "Use Result for fallible code".to_string(),
        );
        entry.score = Some(0.91);

        let output = format_search_results("Result", &[entry]);

        assert!(output.contains("=== MUSE Search: Result ==="));
        assert!(output.contains("gido://muse/pattern/1"));
        assert!(output.contains("score: 0.91"));
    }

    #[test]
    fn format_search_results_handles_empty_results() {
        let output = format_search_results("missing", &[]);

        assert!(output.contains("No matching MUSE memories found."));
    }

    #[cfg(unix)]
    #[test]
    fn cmd_memory_rejects_symlinked_memory_file() {
        let dir = tempfile::TempDir::new().expect("temp dir");
        let outside = tempfile::NamedTempFile::new().expect("outside memory");
        std::fs::write(outside.path(), "outside memory").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("memory.md")).unwrap();
        let skill = MuseSkill::new(dir.path().to_path_buf()).expect("skill");

        assert!(skill.cmd_memory(&[]).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn inject_context_ignores_symlinked_memory_files() {
        let dir = tempfile::TempDir::new().expect("temp dir");
        let outside = tempfile::NamedTempFile::new().expect("outside memory");
        std::fs::write(outside.path(), "outside memory").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("memory.md")).unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("soul.md")).unwrap();
        let skill = MuseSkill::new(dir.path().to_path_buf()).expect("skill");

        let context = skill.inject_context(None);

        assert!(!context.contains("outside memory"));
        assert!(context.contains("GIDO MUSE Soul"));
        assert!(context.contains("GIDO MUSE Memory"));
    }

    #[cfg(unix)]
    #[test]
    fn get_status_ignores_symlinked_heartbeat_file() {
        let dir = tempfile::TempDir::new().expect("temp dir");
        let outside = tempfile::NamedTempFile::new().expect("outside heartbeat");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("heartbeat.md")).unwrap();
        let skill = MuseSkill::new(dir.path().to_path_buf()).expect("skill");

        let status = skill.get_status().expect("status");

        assert_eq!(status.last_analysis, "Never");
    }
}
