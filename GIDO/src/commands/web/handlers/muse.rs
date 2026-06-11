//! MUSE API Handlers
//!
//! MUSE (Memory-Understanding-Skill-Evolution) REST API 핸들러

use axum::{
    extract::{Extension, Path, Query},
    http::StatusCode,
    response::{Html, Json, Response},
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path as FsPath, PathBuf};
use std::sync::Arc;

use crate::commands::web::cache::ApiCache;
use gido::muse::scopes::ScopeRegistry;
use gido::muse::{Feedback, FeedbackAction, FeedbackStore, MemvidEntry, MuseStore};

// ==================== Helpers ====================

fn unix_timestamp_seconds(time: std::time::SystemTime) -> i64 {
    let secs = time
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    i64::try_from(secs).unwrap_or(i64::MAX)
}

/// Find the project root MUSE directory
fn muse_data_dir() -> PathBuf {
    let normal_muse = crate::gido_paths::muse_dir();
    let has_memvid_data = crate::gido_paths::muse_memvid().exists();

    if normal_muse.exists() && has_memvid_data {
        return normal_muse;
    }

    let mut current = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut found_gido_dirs = Vec::new();

    for _ in 0..10 {
        let gido_path = current.join(".gido");
        if gido_path.is_dir() {
            found_gido_dirs.push(current.clone());
        }
        if !current.pop() {
            break;
        }
    }

    if let Some(project_root) = found_gido_dirs.last() {
        let muse_path = project_root.join(".gido").join("muse");
        if muse_path.exists() {
            return muse_path;
        }
    }

    normal_muse
}

/// Parse memory.md as fallback when memvid scopes are empty.
/// Returns (total_observations, total_patterns, total_instincts, active_domains).
fn parse_memory_md_stats(muse_dir: &std::path::Path) -> (i64, i64, i64, Vec<String>) {
    let memory_path = muse_dir.join("memory.md");
    let content = match fs::read_to_string(&memory_path) {
        Ok(c) => c,
        Err(_) => return (0, 0, 0, vec![]),
    };

    let mut instincts: i64 = 0;
    let mut patterns: i64 = 0;
    let mut domains = Vec::new();
    let mut in_domain_table = false;

    for line in content.lines() {
        let line = line.trim();
        // Parse instinct count: "| 직관(Instincts) | 37 |"
        if line.contains("직관") || line.contains("Instincts") {
            if let Some(count) = extract_table_number(line) {
                instincts = count;
            }
        }
        // Parse pattern counts from instinct table rows: "| instinct_003 | crate_reexport | 627 |"
        if line.starts_with("| instinct_") {
            patterns += 1;
        }
        // Detect "분석된 도메인" section header
        if line.contains("분석된 도메인") || line.contains("Analyzed Domains") {
            in_domain_table = true;
            continue;
        }
        // Stop at next section header (##)
        if in_domain_table && line.starts_with("## ") {
            in_domain_table = false;
        }
        // Parse domain table rows within "분석된 도메인" section only
        if in_domain_table
            && line.starts_with("| ")
            && !line.contains("---")
            && !line.contains("도메인")
        {
            let parts: Vec<&str> = line.split('|').filter(|p| !p.trim().is_empty()).collect();
            if let Some(domain) = parts.first() {
                let d = domain.trim();
                if !d.is_empty() {
                    domains.push(d.to_string());
                }
            }
        }
    }

    let observations = patterns * 10; // Estimate: each pattern represents ~10 observations
    (observations, patterns, instincts, domains)
}

fn extract_table_number(line: &str) -> Option<i64> {
    let parts: Vec<&str> = line.split('|').filter(|p| !p.trim().is_empty()).collect();
    for part in parts {
        if let Ok(n) = part.trim().parse::<i64>() {
            return Some(n);
        }
    }
    None
}

/// Parse instinct rows from memory.md into Pattern objects.
fn parse_memory_md_patterns(muse_dir: &std::path::Path) -> Vec<Pattern> {
    let memory_path = muse_dir.join("memory.md");
    let content = match fs::read_to_string(&memory_path) {
        Ok(c) => c,
        Err(_) => return vec![],
    };

    let mut patterns = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        // Match: "| instinct_003 | crate_reexport | 627 | 98% ✅ |"
        if !line.starts_with("| instinct_") {
            continue;
        }
        let parts: Vec<&str> = line.split('|').filter(|p| !p.trim().is_empty()).collect();
        if parts.len() < 4 {
            continue;
        }
        let id = parts[0].trim().to_string();
        let name = parts.get(1).map(|s| s.trim()).unwrap_or("").to_string();
        let count = parts
            .get(2)
            .and_then(|s| s.trim().parse::<i64>().ok())
            .unwrap_or(0);
        let confidence_str = parts.get(3).map(|s| s.trim()).unwrap_or("0%");
        let confidence = confidence_str
            .replace("✅", "")
            .replace('%', "")
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0)
            / 100.0;

        patterns.push(Pattern {
            id,
            pattern: name,
            confidence,
            count,
            domain: "auto_discovered".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
        });
    }
    patterns
}

async fn load_patterns_from_store(store: &MuseStore) -> Result<Vec<Pattern>, StatusCode> {
    let values: Vec<serde_json::Value> = store
        .get_json_by_scope(ScopeRegistry::MUSE_PATTERN)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let md_patterns = parse_memory_md_patterns(&muse_data_dir());
    if values.is_empty() {
        return Ok(md_patterns);
    }

    let confidence_map: HashMap<String, f64> = md_patterns
        .iter()
        .map(|p| (p.id.clone(), p.confidence))
        .collect();

    Ok(values
        .into_iter()
        .map(|val| pattern_from_value(val, &confidence_map))
        .collect())
}

fn pattern_from_value(val: serde_json::Value, confidence_map: &HashMap<String, f64>) -> Pattern {
    let id = val
        .get("id")
        .and_then(|i| i.as_str())
        .unwrap_or("")
        .to_string();
    let raw_confidence = val
        .get("confidence")
        .and_then(|c| c.as_f64())
        .unwrap_or(0.0);
    let confidence = if raw_confidence == 0.0 {
        *confidence_map.get(&id).unwrap_or(&0.0)
    } else {
        raw_confidence
    };

    Pattern {
        id,
        pattern: val
            .get("description")
            .and_then(|d| d.as_str())
            .unwrap_or("")
            .to_string(),
        confidence,
        count: val.get("occurrences").and_then(|o| o.as_i64()).unwrap_or(0),
        domain: val
            .get("domain")
            .and_then(|d| d.as_str())
            .unwrap_or("")
            .to_string(),
        created_at: val
            .get("created_at")
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string(),
    }
}

async fn load_suggestions_from_store(store: &MuseStore) -> Result<Vec<Suggestion>, StatusCode> {
    let values: Vec<serde_json::Value> = store
        .get_json_by_scope(ScopeRegistry::MUSE_SUGGESTION)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(values.into_iter().map(suggestion_from_value).collect())
}

fn suggestion_from_value(val: serde_json::Value) -> Suggestion {
    Suggestion {
        id: val
            .get("id")
            .and_then(|i| i.as_str())
            .unwrap_or("")
            .to_string(),
        suggestion_type: val
            .get("type")
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string(),
        title: val
            .get("title")
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string(),
        description: val
            .get("description")
            .and_then(|d| d.as_str())
            .unwrap_or("")
            .to_string(),
        confidence: val
            .get("confidence")
            .and_then(|c| c.as_f64())
            .unwrap_or(0.0),
        created_at: val
            .get("created")
            .or_else(|| val.get("created_at"))
            .and_then(|c| c.as_str())
            .unwrap_or("")
            .to_string(),
    }
}

async fn save_suggestion_feedback(
    store: Arc<MuseStore>,
    id: String,
    action: FeedbackAction,
) -> Result<StatusCode, StatusCode> {
    let suggestion_exists = load_suggestions_from_store(&store)
        .await?
        .into_iter()
        .any(|suggestion| suggestion.id == id);

    if !suggestion_exists {
        return Err(StatusCode::NOT_FOUND);
    }

    let feedback = Feedback::new(id, action, None);
    FeedbackStore::from_arc(store)
        .save(&feedback)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}

fn domain_counts_from_records(patterns: &[Pattern], instincts: &[Instinct]) -> Vec<DomainInfo> {
    let mut counts: HashMap<String, i64> = HashMap::new();

    for pattern in patterns {
        increment_domain_count(&mut counts, &pattern.domain);
    }

    for instinct in instincts {
        increment_domain_count(&mut counts, &instinct.domain);
    }

    let mut domains: Vec<DomainInfo> = counts
        .into_iter()
        .map(|(name, count)| DomainInfo { name, count })
        .collect();
    domains.sort_by(|a, b| a.name.cmp(&b.name));
    domains
}

fn increment_domain_count(counts: &mut HashMap<String, i64>, domain: &str) {
    let domain = domain.trim();
    if domain.is_empty() {
        return;
    }

    *counts.entry(domain.to_string()).or_default() += 1;
}

fn load_rules_from_muse_dir(muse_dir: &FsPath) -> Vec<Rule> {
    let mut paths = Vec::new();
    collect_rule_files(&muse_dir.join("rules"), &mut paths);
    collect_rule_files(&muse_dir.join("generated").join("rules"), &mut paths);

    let mut rules: Vec<Rule> = paths
        .into_iter()
        .flat_map(|path| parse_rule_file(&path))
        .collect();
    rules.sort_by(|a, b| a.id.cmp(&b.id));
    rules.dedup_by(|a, b| a.id == b.id);
    rules
}

fn collect_rule_files(dir: &FsPath, paths: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };

        if file_type.is_dir() {
            collect_rule_files(&path, paths);
            continue;
        }
        if !file_type.is_file() {
            continue;
        }

        let Some(ext) = path.extension().and_then(|ext| ext.to_str()) else {
            continue;
        };

        if matches!(ext, "md" | "toml") {
            paths.push(path);
        }
    }
}

fn parse_rule_file(path: &FsPath) -> Vec<Rule> {
    match fs::read_to_string(path) {
        Ok(content) => parse_rules_from_content(&content),
        Err(_) => vec![],
    }
}

fn parse_rules_from_content(content: &str) -> Vec<Rule> {
    let blocks = extract_toml_code_blocks(content);
    if blocks.is_empty() {
        return parse_toml_rules(content);
    }

    blocks
        .into_iter()
        .flat_map(|block| parse_toml_rules(&block))
        .collect()
}

fn extract_toml_code_blocks(content: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current = Vec::new();
    let mut in_toml_block = false;

    for line in content.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            if in_toml_block {
                blocks.push(current.join("\n"));
                current.clear();
                in_toml_block = false;
            } else {
                let language = trimmed.trim_start_matches("```").trim();
                in_toml_block = language.eq_ignore_ascii_case("toml");
            }
            continue;
        }

        if in_toml_block {
            current.push(line);
        }
    }

    blocks
}

fn parse_toml_rules(content: &str) -> Vec<Rule> {
    let Ok(value) = content.parse::<toml::Value>() else {
        return vec![];
    };

    let mut rules = Vec::new();
    if let Some(array) = value.get("rule").and_then(|rule| rule.as_array()) {
        rules.extend(array.iter().filter_map(rule_from_toml));
    }

    if let Some(array) = value
        .get("rules")
        .and_then(|rules| rules.get("rule"))
        .and_then(|rule| rule.as_array())
    {
        rules.extend(array.iter().filter_map(rule_from_toml));
    }

    if value.get("id").is_some() {
        rules.extend(rule_from_toml(&value));
    }

    rules
}

fn rule_from_toml(value: &toml::Value) -> Option<Rule> {
    let table = value.as_table()?;
    let id = toml_field(table, &["id"])?;
    let rule = toml_field(table, &["name", "description", "rule"]).unwrap_or(id);
    let event = toml_field(table, &["event", "severity"]).unwrap_or("muse");
    let matcher = toml_field(table, &["matcher", "check", "pattern"]).unwrap_or("");
    let action = toml_field(table, &["action", "description"]).unwrap_or("");
    let enabled = table
        .get("enabled")
        .and_then(|value| value.as_bool())
        .unwrap_or(true);

    Some(Rule {
        id: id.to_string(),
        rule: rule.to_string(),
        event: event.to_string(),
        matcher: matcher.to_string(),
        action: action.to_string(),
        enabled,
    })
}

fn toml_field<'a>(table: &'a toml::Table, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|key| table.get(*key)?.as_str())
}

fn managed_rules_path(muse_dir: &FsPath) -> PathBuf {
    muse_dir.join("rules").join("web-rules.toml")
}

fn load_managed_rules(muse_dir: &FsPath) -> Result<Vec<Rule>, StatusCode> {
    let path = managed_rules_path(muse_dir);
    if !path.exists() {
        return Ok(vec![]);
    }

    let content = fs::read_to_string(&path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let file: ManagedRulesFile =
        toml::from_str(&content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(file.rule)
}

fn save_managed_rules(muse_dir: &FsPath, rules: &[Rule]) -> Result<(), StatusCode> {
    let path = managed_rules_path(muse_dir);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }

    let content = toml::to_string_pretty(&ManagedRulesFile {
        rule: rules.to_vec(),
    })
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    fs::write(path, content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn rule_from_add_request(request: AddRuleRequest, id: String) -> Option<Rule> {
    let rule_text = request.rule.trim();
    if rule_text.is_empty() {
        return None;
    }

    Some(Rule {
        id,
        rule: rule_text.to_string(),
        event: request
            .event
            .map(|event| event.trim().to_string())
            .filter(|event| !event.is_empty())
            .unwrap_or_else(|| "manual".to_string()),
        matcher: request
            .matcher
            .map(|matcher| matcher.trim().to_string())
            .unwrap_or_default(),
        action: request
            .action
            .map(|action| action.trim().to_string())
            .filter(|action| !action.is_empty())
            .unwrap_or_else(|| rule_text.to_string()),
        enabled: request.enabled.unwrap_or(true),
    })
}

fn remove_managed_rule(rules: &mut Vec<Rule>, id: &str) -> bool {
    let len_before = rules.len();
    rules.retain(|rule| rule.id != id);
    rules.len() != len_before
}

fn set_managed_rule_enabled(rules: &mut [Rule], id: &str, enabled: bool) -> bool {
    if let Some(rule) = rules.iter_mut().find(|rule| rule.id == id) {
        rule.enabled = enabled;
        return true;
    }

    false
}

fn evolve_domain_from_records(
    domain: &str,
    patterns: &[Pattern],
    instincts: &[Instinct],
) -> Option<Suggestion> {
    let domain = domain.trim();
    if domain.is_empty() {
        return None;
    }

    let matching_patterns: Vec<&Pattern> = patterns
        .iter()
        .filter(|pattern| same_domain(&pattern.domain, domain))
        .collect();
    let matching_instincts: Vec<&Instinct> = instincts
        .iter()
        .filter(|instinct| same_domain(&instinct.domain, domain))
        .collect();

    if matching_patterns.is_empty() && matching_instincts.is_empty() {
        return None;
    }

    let confidence = domain_evolution_confidence(&matching_patterns, &matching_instincts);
    let primary_signal = primary_domain_signal(&matching_patterns, &matching_instincts);

    Some(Suggestion {
        id: format!("evolve-{}", domain_slug(domain)),
        suggestion_type: "skill".to_string(),
        title: format!("Evolve {} domain", domain),
        description: format!(
            "Domain `{}` has {} patterns and {} instincts. Next step: convert `{}` into a reusable MUSE skill or rule.",
            domain,
            matching_patterns.len(),
            matching_instincts.len(),
            primary_signal
        ),
        confidence,
        created_at: Utc::now().to_rfc3339(),
    })
}

fn same_domain(left: &str, right: &str) -> bool {
    left.trim().eq_ignore_ascii_case(right.trim())
}

fn domain_evolution_confidence(patterns: &[&Pattern], instincts: &[&Instinct]) -> f64 {
    let mut total = 0.0;
    let mut count = 0.0;

    for pattern in patterns {
        total += pattern.confidence;
        count += 1.0;
    }

    for instinct in instincts {
        total += instinct.confidence;
        count += 1.0;
    }

    if count == 0.0 {
        0.0
    } else {
        total / count
    }
}

fn primary_domain_signal(patterns: &[&Pattern], instincts: &[&Instinct]) -> String {
    patterns
        .iter()
        .max_by(|left, right| left.confidence.total_cmp(&right.confidence))
        .map(|pattern| pattern.pattern.as_str())
        .or_else(|| {
            instincts
                .iter()
                .max_by(|left, right| left.confidence.total_cmp(&right.confidence))
                .map(|instinct| instinct.trigger.as_str())
        })
        .unwrap_or("the strongest observed behavior")
        .to_string()
}

fn domain_slug(domain: &str) -> String {
    let slug = domain
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    if slug.is_empty() {
        "domain".to_string()
    } else {
        slug
    }
}

/// Parse instinct rows from memory.md into Instinct objects.
fn parse_memory_md_instincts(muse_dir: &std::path::Path) -> Vec<Instinct> {
    let memory_path = muse_dir.join("memory.md");
    let content = match fs::read_to_string(&memory_path) {
        Ok(c) => c,
        Err(_) => return vec![],
    };

    let mut instincts = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        if !line.starts_with("| instinct_") {
            continue;
        }
        let parts: Vec<&str> = line.split('|').filter(|p| !p.trim().is_empty()).collect();
        if parts.len() < 4 {
            continue;
        }
        let id = parts[0].trim().to_string();
        let trigger = parts.get(1).map(|s| s.trim()).unwrap_or("").to_string();
        let count = parts
            .get(2)
            .and_then(|s| s.trim().parse::<i64>().ok())
            .unwrap_or(0);
        let confidence_str = parts.get(3).map(|s| s.trim()).unwrap_or("0%");
        let confidence = confidence_str
            .replace("✅", "")
            .replace('%', "")
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0)
            / 100.0;

        instincts.push(Instinct {
            id,
            trigger: trigger.clone(),
            confidence,
            domain: "auto_discovered".to_string(),
            action: format!("Apply pattern: {}", trigger),
            evidence: format!("{} occurrences in codebase", count),
            created_at: chrono::Utc::now().to_rfc3339(),
            source: "auto_discovered".to_string(),
        });
    }
    instincts
}

async fn load_instincts_from_store(store: &MuseStore) -> Result<Vec<Instinct>, StatusCode> {
    let values: Vec<serde_json::Value> = store
        .get_json_by_scope(ScopeRegistry::MUSE_INSTINCT)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let md_instincts = parse_memory_md_instincts(&muse_data_dir());
    if values.is_empty() {
        return Ok(md_instincts);
    }

    let confidence_map: HashMap<String, f64> = md_instincts
        .iter()
        .map(|i| (i.id.clone(), i.confidence))
        .collect();

    Ok(values
        .into_iter()
        .map(|val| instinct_from_value(val, &confidence_map))
        .collect())
}

fn instinct_from_value(val: serde_json::Value, confidence_map: &HashMap<String, f64>) -> Instinct {
    let id = val
        .get("id")
        .and_then(|i| i.as_str())
        .unwrap_or("")
        .to_string();
    let raw_confidence = val
        .get("confidence")
        .and_then(|c| c.as_f64())
        .unwrap_or(0.0);
    let confidence = if raw_confidence == 0.0 {
        *confidence_map.get(&id).unwrap_or(&0.0)
    } else {
        raw_confidence
    };

    Instinct {
        id,
        trigger: val
            .get("trigger")
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string(),
        confidence,
        domain: val
            .get("domain")
            .and_then(|d| d.as_str())
            .unwrap_or("")
            .to_string(),
        action: val
            .get("action")
            .and_then(|a| a.as_str())
            .unwrap_or("")
            .to_string(),
        evidence: val
            .get("evidence")
            .and_then(|e| e.as_str())
            .unwrap_or("")
            .to_string(),
        created_at: val
            .get("created_at")
            .and_then(|t| t.as_str())
            .map(str::to_string)
            .unwrap_or_else(|| Utc::now().to_rfc3339()),
        source: val
            .get("source")
            .and_then(|s| s.as_str())
            .unwrap_or("auto_discovered")
            .to_string(),
    }
}

// ==================== Types ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MuseStatus {
    pub total_observations: i64,
    pub total_patterns: i64,
    pub total_instincts: i64,
    pub total_suggestions: i64,
    pub acceptance_rate: f64,
    pub active_domains: Vec<String>,
    pub last_analysis: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    pub id: String,
    pub pattern: String,
    pub confidence: f64,
    pub count: i64,
    pub domain: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instinct {
    pub id: String,
    pub trigger: String,
    pub confidence: f64,
    pub domain: String,
    pub action: String,
    pub evidence: String,
    pub created_at: String,
    pub source: String, // 'manual' | 'auto_discovered'
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Suggestion {
    pub id: String,
    #[serde(rename = "type")]
    pub suggestion_type: String, // 'skill' | 'rule' | 'hook'
    pub title: String,
    pub description: String,
    pub confidence: f64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub rule: String,
    pub event: String,
    pub matcher: String,
    pub action: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct AddRuleRequest {
    rule: String,
    event: Option<String>,
    matcher: Option<String>,
    action: Option<String>,
    enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct ManagedRulesFile {
    #[serde(default)]
    rule: Vec<Rule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorEntry {
    pub id: String,
    pub pattern: String,
    pub count: i64,
    pub resolution: String,
    pub hook_generated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorySummary {
    pub total_sessions: i64,
    pub recent_sessions: Vec<SessionSummary>,
    pub memory_size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub date: String,
    pub tasks: Vec<String>,
    pub problems_solved: Vec<String>,
    pub learnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextSearchResult {
    pub items: Vec<ContextItem>,
    pub total_found: i64,
    pub search_time_ms: i64,
    pub layers_queried: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextItem {
    pub id: String,
    pub layer: String,
    pub content: String,
    pub source: String,
    pub confidence: f64,
    pub tags: Vec<String>,
    pub metadata: ContextItemMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextItemMetadata {
    #[serde(rename = "itemType")]
    pub item_type: String, // 'Knowledge' | 'Learning' | 'Observation'
    pub validated: bool,
    pub domain: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainInfo {
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub imported: i64,
}

#[derive(Debug, Deserialize)]
pub struct PatternFilter {
    pub domain: Option<String>,
    pub min_confidence: Option<f64>,
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct InstinctFilter {
    pub domain: Option<String>,
    pub min_confidence: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct ContextSearchParams {
    pub query: String,
    pub layers: Option<String>,
    pub limit: Option<usize>,
}

// ==================== Handlers ====================

// ==================== Observation Types ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub id: String,
    pub timestamp: String,
    #[serde(rename = "event_type")]
    pub event_type: String,
    #[serde(rename = "session_id")]
    pub session_id: Option<String>,
    pub data: serde_json::Value,
}

// ==================== Handlers ====================

/// 관찰 데이터 목록 조회
pub async fn get_observations(
    Query(params): Query<HashMap<String, String>>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<Vec<Observation>>, StatusCode> {
    // Parse limit parameter
    let limit = params
        .get("limit")
        .and_then(|l| l.parse::<usize>().ok())
        .unwrap_or(100);

    // Parse event_type filter
    let filter_event_type = params.get("event_type").map(|s| s.as_str());

    let values: Vec<serde_json::Value> = store
        .get_json_by_scope(ScopeRegistry::MUSE_OBSERVATION)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let observations: Vec<Observation> = values
        .into_iter()
        .filter_map(|val| {
            let event_type = val.get("event_type").and_then(|t| t.as_str())?;

            // Apply event_type filter if specified
            if let Some(filter) = filter_event_type {
                if event_type != filter {
                    return None;
                }
            }

            Some(Observation {
                id: val
                    .get("id")
                    .and_then(|i| i.as_str())
                    .unwrap_or("")
                    .to_string(),
                timestamp: val
                    .get("timestamp")
                    .and_then(|t| t.as_str())
                    .unwrap_or("")
                    .to_string(),
                event_type: event_type.to_string(),
                session_id: val
                    .get("session_id")
                    .and_then(|s| s.as_str())
                    .map(|s| s.to_string()),
                data: val.get("data").cloned().unwrap_or(serde_json::json!({})),
            })
        })
        .rev() // Most recent first
        .take(limit)
        .collect();

    Ok(Json(observations))
}

/// 관찰 데이터 통계 조회
pub async fn get_observations_stats(
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // Get total count
    let total = store
        .count_by_scope(ScopeRegistry::MUSE_OBSERVATION)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? as i64;

    // Get event type counts
    let by_event_type: std::collections::HashMap<String, i64> = store
        .get_field_counts(ScopeRegistry::MUSE_OBSERVATION, "event_type")
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .map(|(k, v)| (k, v as i64))
        .collect();

    // Get session counts
    let by_session: std::collections::HashMap<String, i64> = store
        .get_field_counts(ScopeRegistry::MUSE_OBSERVATION, "session_id")
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .map(|(k, v)| (k, v as i64))
        .collect();

    // Get latest timestamp
    let values: Vec<serde_json::Value> = store
        .get_json_by_scope(ScopeRegistry::MUSE_OBSERVATION)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let latest = values
        .into_iter()
        .filter_map(|val| {
            val.get("timestamp")
                .and_then(|t| t.as_str())
                .map(String::from)
        })
        .max();

    Ok(Json(serde_json::json!({
        "total": total,
        "by_event_type": by_event_type,
        "by_session": by_session,
        "latest": latest,
        "unique_sessions": by_session.len()
    })))
}

/// MUSE 상태 조회
pub async fn get_muse_status(
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<MuseStatus>, StatusCode> {
    let muse_dir = muse_data_dir();

    // Count entries using MuseStore
    let total_observations = store
        .count_by_scope(ScopeRegistry::MUSE_OBSERVATION)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? as i64;
    let total_patterns = store
        .count_by_scope(ScopeRegistry::MUSE_PATTERN)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? as i64;
    let total_instincts = store
        .count_by_scope(ScopeRegistry::MUSE_INSTINCT)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? as i64;
    let total_suggestions = store
        .count_by_scope(ScopeRegistry::MUSE_SUGGESTION)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? as i64;

    // 도메인 추출
    let mut domains = std::collections::HashSet::new();
    let pattern_values: Vec<serde_json::Value> = store
        .get_json_by_scope(ScopeRegistry::MUSE_PATTERN)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    for val in pattern_values {
        if let Some(domain) = val
            .get("category")
            .or_else(|| val.get("domain"))
            .and_then(|d| d.as_str())
        {
            domains.insert(domain.to_string());
        }
    }

    // Fallback: if memvid scopes are empty, parse memory.md
    let (total_observations, total_patterns, total_instincts, active_domains) =
        if total_observations == 0 && total_patterns == 0 && total_instincts == 0 {
            let (obs, pat, inst, dom) = parse_memory_md_stats(&muse_dir);
            (obs, pat, inst, dom)
        } else {
            (
                total_observations,
                total_patterns,
                total_instincts,
                domains.into_iter().collect(),
            )
        };

    // acceptance_rate 계산 — 실제 FeedbackStore 기반
    let acceptance_rate = {
        let fb_result = gido::muse::feedback::FeedbackStore::new().await;
        match fb_result {
            Ok(fb_store) => match fb_store.load_all().await {
                Ok(feedbacks) if !feedbacks.is_empty() => {
                    let accept_count = feedbacks
                        .iter()
                        .filter(|f| f.action == gido::muse::feedback::FeedbackAction::Accept)
                        .count();
                    (accept_count as f64 / feedbacks.len() as f64) * 100.0
                }
                _ => 0.0,
            },
            Err(_) => 0.0,
        }
    };

    // Get last analysis time from memvid file modification time
    let memvid_path = crate::gido_paths::muse_memvid();
    let last_analysis = if memvid_path.exists() {
        if let Ok(modified) = fs::metadata(&memvid_path).and_then(|m| m.modified()) {
            let file_time = unix_timestamp_seconds(modified);
            chrono::DateTime::<chrono::Utc>::from_timestamp(file_time, 0)
                .map(|dt| dt.to_rfc3339())
                .unwrap_or(chrono::Utc::now().to_rfc3339())
        } else {
            chrono::Utc::now().to_rfc3339()
        }
    } else {
        chrono::Utc::now().to_rfc3339()
    };

    let status = MuseStatus {
        total_observations,
        total_patterns,
        total_instincts,
        total_suggestions,
        acceptance_rate,
        active_domains,
        last_analysis,
    };

    Ok(Json(status))
}

/// 패턴 목록 조회
pub async fn get_patterns(
    Query(filter): Query<PatternFilter>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<Vec<Pattern>>, StatusCode> {
    let mut patterns = load_patterns_from_store(&store).await?;

    // Apply domain filter
    if let Some(ref domain) = filter.domain {
        if !domain.is_empty() {
            patterns.retain(|p| p.domain == *domain);
        }
    }

    // Apply min_confidence filter
    if let Some(min_conf) = filter.min_confidence {
        patterns.retain(|p| p.confidence >= min_conf);
    }

    // Apply limit
    if let Some(limit) = filter.limit {
        patterns.truncate(limit);
    }

    Ok(Json(patterns))
}

/// 패턴 상세 조회
pub async fn get_pattern(
    Path(id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<Pattern>, StatusCode> {
    load_patterns_from_store(&store)
        .await?
        .into_iter()
        .find(|pattern| pattern.id == id)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

/// 본능 목록 조회
pub async fn get_instincts(
    Query(filter): Query<InstinctFilter>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<Vec<Instinct>>, StatusCode> {
    let mut instincts = load_instincts_from_store(&store).await?;

    // Apply domain filter
    if let Some(ref domain) = filter.domain {
        if !domain.is_empty() {
            instincts.retain(|i| i.domain == *domain);
        }
    }

    // Apply min_confidence filter
    if let Some(min_conf) = filter.min_confidence {
        instincts.retain(|i| i.confidence >= min_conf);
    }

    Ok(Json(instincts))
}

/// 본능 상세 조회
pub async fn get_instinct(
    Path(id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<Instinct>, StatusCode> {
    load_instincts_from_store(&store)
        .await?
        .into_iter()
        .find(|instinct| instinct.id == id)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

/// 본능 내보내기
pub async fn export_instincts(
    Query(_params): Query<HashMap<String, String>>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Response, StatusCode> {
    let values: Vec<serde_json::Value> = store
        .get_json_by_scope(ScopeRegistry::MUSE_INSTINCT)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let json_bytes =
        serde_json::to_vec_pretty(&values).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .header(
            "Content-Disposition",
            "attachment; filename=\"instincts.json\"",
        )
        .body(axum::body::Body::from(json_bytes))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

/// 본능 가져오기
pub async fn import_instincts(
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
    body: String,
) -> Result<Json<ImportResult>, StatusCode> {
    let entries: Vec<serde_json::Value> =
        serde_json::from_str(&body).map_err(|_| StatusCode::BAD_REQUEST)?;

    let mut imported = 0i64;
    for entry in entries {
        if let Ok(json_bytes) = serde_json::to_vec(&entry) {
            let id = entry
                .get("id")
                .and_then(|i| i.as_str())
                .unwrap_or("unknown");
            let uri = format!("{}imported-{}", ScopeRegistry::MUSE_INSTINCT, imported);
            if store
                .put_and_commit(
                    &uri,
                    id,
                    &json_bytes,
                    vec![("type", "instinct"), ("source", "imported")],
                )
                .await
                .is_ok()
            {
                imported += 1;
            }
        }
    }

    Ok(Json(ImportResult { imported }))
}

/// 제안 목록 조회
pub async fn get_suggestions(
    Query(_params): Query<HashMap<String, String>>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<Vec<Suggestion>>, StatusCode> {
    Ok(Json(load_suggestions_from_store(&store).await?))
}

/// 제안 수락
pub async fn accept_suggestion(
    Path(id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<StatusCode, StatusCode> {
    save_suggestion_feedback(store, id, FeedbackAction::Accept).await
}

/// 제안 거부
pub async fn reject_suggestion(
    Path(id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<StatusCode, StatusCode> {
    save_suggestion_feedback(store, id, FeedbackAction::Reject).await
}

/// 규칙 목록 조회
pub async fn get_rules(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Vec<Rule>>, StatusCode> {
    Ok(Json(load_rules_from_muse_dir(&muse_data_dir())))
}

/// 규칙 추가
pub async fn add_rule(
    Extension(_cache): Extension<Arc<ApiCache>>,
    body: String,
) -> Result<Json<Rule>, StatusCode> {
    let request: AddRuleRequest =
        serde_json::from_str(&body).map_err(|_| StatusCode::BAD_REQUEST)?;
    let rule = rule_from_add_request(request, format!("web-{}", uuid::Uuid::new_v4()))
        .ok_or(StatusCode::BAD_REQUEST)?;

    let muse_dir = muse_data_dir();
    let mut rules = load_managed_rules(&muse_dir)?;
    rules.push(rule.clone());
    save_managed_rules(&muse_dir, &rules)?;

    Ok(Json(rule))
}

/// 규칙 삭제
pub async fn remove_rule(
    Path(id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<StatusCode, StatusCode> {
    let muse_dir = muse_data_dir();
    let mut rules = load_managed_rules(&muse_dir)?;
    if !remove_managed_rule(&mut rules, &id) {
        return Err(StatusCode::NOT_FOUND);
    }

    save_managed_rules(&muse_dir, &rules)?;
    Ok(StatusCode::OK)
}

/// 규칙 활성화
pub async fn enable_rule(
    Path(id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<StatusCode, StatusCode> {
    let muse_dir = muse_data_dir();
    let mut rules = load_managed_rules(&muse_dir)?;
    if !set_managed_rule_enabled(&mut rules, &id, true) {
        return Err(StatusCode::NOT_FOUND);
    }

    save_managed_rules(&muse_dir, &rules)?;
    Ok(StatusCode::OK)
}

/// 규칙 비활성화
pub async fn disable_rule(
    Path(id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<StatusCode, StatusCode> {
    let muse_dir = muse_data_dir();
    let mut rules = load_managed_rules(&muse_dir)?;
    if !set_managed_rule_enabled(&mut rules, &id, false) {
        return Err(StatusCode::NOT_FOUND);
    }

    save_managed_rules(&muse_dir, &rules)?;
    Ok(StatusCode::OK)
}

/// 에러 목록 조회
pub async fn get_errors(
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<Vec<ErrorEntry>>, StatusCode> {
    let values: Vec<serde_json::Value> = store
        .get_json_by_scope(ScopeRegistry::MUSE_ERROR)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let errors: Vec<ErrorEntry> = values
        .into_iter()
        .map(|val| ErrorEntry {
            id: val
                .get("id")
                .and_then(|i| i.as_str())
                .unwrap_or("")
                .to_string(),
            pattern: val
                .get("error_message")
                .and_then(|m| m.as_str())
                .map(|m| m.chars().take(100).collect::<String>())
                .unwrap_or_default(),
            count: val.get("occurrences").and_then(|o| o.as_i64()).unwrap_or(1),
            resolution: val
                .get("resolution")
                .and_then(|r| r.as_str())
                .unwrap_or("")
                .to_string(),
            hook_generated: val
                .get("hook_generated")
                .and_then(|h| h.as_bool())
                .unwrap_or(false),
        })
        .collect();

    Ok(Json(errors))
}

/// 에러 상세 조회
pub async fn get_error(
    Path(id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<ErrorEntry>, StatusCode> {
    let values: Vec<serde_json::Value> = store
        .get_json_by_scope(ScopeRegistry::MUSE_ERROR)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let val = values
        .into_iter()
        .find(|v| v.get("id").and_then(|i| i.as_str()) == Some(&id))
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(ErrorEntry {
        id: val
            .get("id")
            .and_then(|i| i.as_str())
            .unwrap_or("")
            .to_string(),
        pattern: val
            .get("error_message")
            .and_then(|m| m.as_str())
            .map(|m| m.chars().take(100).collect::<String>())
            .unwrap_or_default(),
        count: val.get("occurrences").and_then(|o| o.as_i64()).unwrap_or(1),
        resolution: val
            .get("resolution")
            .and_then(|r| r.as_str())
            .unwrap_or("")
            .to_string(),
        hook_generated: val
            .get("hook_generated")
            .and_then(|h| h.as_bool())
            .unwrap_or(false),
    }))
}

/// 에러 훅 생성
pub async fn generate_error_hook(
    Path(id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<Rule>, StatusCode> {
    let values: Vec<serde_json::Value> = store
        .get_json_by_scope(ScopeRegistry::MUSE_ERROR)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let val = values
        .into_iter()
        .find(|v| v.get("id").and_then(|i| i.as_str()) == Some(&id))
        .ok_or(StatusCode::NOT_FOUND)?;

    let error_msg = val
        .get("error_message")
        .and_then(|m| m.as_str())
        .unwrap_or("unknown");
    let error_type = val
        .get("error_type")
        .and_then(|t| t.as_str())
        .unwrap_or("generic");

    Ok(Json(Rule {
        id: uuid::Uuid::new_v4().to_string(),
        rule: format!(
            "Detect and prevent: {}",
            error_msg.chars().take(200).collect::<String>()
        ),
        event: error_type.to_string(),
        matcher: error_msg.chars().take(100).collect::<String>(),
        action: format!("Suggest fix for {} error", error_type),
        enabled: false,
    }))
}

/// 메모리 요약 조회
pub async fn get_memory_summary(
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<MemorySummary>, StatusCode> {
    let muse_dir = muse_data_dir();

    // Count items using MuseStore
    let total_sessions = store
        .count_by_scope(ScopeRegistry::MUSE_CONTEXT)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? as i64;

    // Get memory size from memvid file
    let memory_size = store.file_size() as i64;

    // Extract recent sessions
    let values: Vec<serde_json::Value> = store
        .get_json_by_scope(ScopeRegistry::MUSE_CONTEXT)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut recent_sessions: Vec<SessionSummary> = values
        .into_iter()
        .take(10)
        .map(|val| {
            let date = val
                .get("created_at")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            let layer = val
                .get("layer")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            SessionSummary {
                date,
                tasks: vec![layer],
                problems_solved: vec![],
                learnings: vec![],
            }
        })
        .collect();

    // Sort recent_sessions by date descending
    recent_sessions.sort_by(|a, b| b.date.cmp(&a.date));
    recent_sessions.truncate(5);

    // Add memory.md file size if exists
    let mut total_memory_size = memory_size;
    let memory_md = muse_dir.join("memory.md");
    if memory_md.exists() {
        if let Ok(metadata) = fs::metadata(&memory_md) {
            total_memory_size += metadata.len() as i64;
        }
    }

    Ok(Json(MemorySummary {
        total_sessions,
        recent_sessions,
        memory_size: total_memory_size,
    }))
}

/// Markdown 내용 조회
pub async fn get_markdown(
    Path(memory_type): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Html<String>, StatusCode> {
    let muse_dir = muse_data_dir();

    let filename = match memory_type.as_str() {
        "soul" => "SOUL.md",
        "memory" => "MEMORY.md",
        "heartbeat" => "HEARTBEAT.md",
        _ => return Err(StatusCode::NOT_FOUND),
    };

    let file_path = muse_dir.join(filename);

    if !file_path.exists() {
        // 파일이 없으면 기본 콘텐츠 반환
        let default_content = match memory_type.as_str() {
            "soul" => "# SOUL.md\n\n## 정체성\n\n이 프로젝트의 핵심 가치와 원칙을 정의합니다.\n\n",
            "memory" => "# MEMORY.md\n\n## 기억\n\n세션 간 지속되는 학습 내용을 기록합니다.\n\n",
            "heartbeat" => {
                "# HEARTBEAT.md\n\n## 활동 로그\n\n최근 활동과 변경사항을 추적합니다.\n\n"
            }
            _ => return Err(StatusCode::NOT_FOUND),
        };
        return Ok(Html(default_content.to_string()));
    }

    match fs::read_to_string(&file_path) {
        Ok(content) => Ok(Html(content)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Markdown 업데이트
pub async fn update_markdown(
    Path(memory_type): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    body: String,
) -> Result<StatusCode, StatusCode> {
    let muse_dir = muse_data_dir();

    let filename = match memory_type.as_str() {
        "soul" => "SOUL.md",
        "memory" => "MEMORY.md",
        "heartbeat" => "HEARTBEAT.md",
        _ => return Err(StatusCode::NOT_FOUND),
    };

    let file_path = muse_dir.join(filename);

    // Parse JSON body to extract content
    #[derive(serde::Deserialize)]
    struct UpdateRequest {
        content: String,
    }

    let update: UpdateRequest = serde_json::from_str(&body).map_err(|_| StatusCode::BAD_REQUEST)?;

    // Ensure parent directory exists
    if let Some(parent) = file_path.parent() {
        if !parent.exists() {
            let _ = fs::create_dir_all(parent);
        }
    }

    match fs::write(&file_path, &update.content) {
        Ok(_) => Ok(StatusCode::OK),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// 메모리 검색
pub async fn search_memory(
    Query(params): Query<HashMap<String, String>>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<ContextSearchResult>, StatusCode> {
    let query = params
        .get("q")
        .or(params.get("query"))
        .map(|s| s.as_str())
        .unwrap_or("");
    let limit = params
        .get("limit")
        .and_then(|l| l.parse::<usize>().ok())
        .unwrap_or(20);

    if query.is_empty() {
        return Ok(Json(ContextSearchResult {
            items: vec![],
            total_found: 0,
            search_time_ms: 0,
            layers_queried: vec![],
        }));
    }

    let start = std::time::Instant::now();

    // Search across all MUSE scopes
    let scopes = vec![
        ScopeRegistry::MUSE_OBSERVATION,
        ScopeRegistry::MUSE_PATTERN,
        ScopeRegistry::MUSE_INSTINCT,
        ScopeRegistry::MUSE_SUGGESTION,
        ScopeRegistry::MUSE_CONTEXT,
    ];

    let mut all_items = Vec::new();
    let mut total_found = 0;

    for scope in &scopes {
        let results: Vec<MemvidEntry> = store
            .search(query, limit, Some(scope), 200)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        total_found += results.len();

        for entry in results {
            let layer = scope.split('/').nth(2).unwrap_or("unknown").to_string();
            all_items.push(ContextItem {
                id: entry.frame_id.to_string(),
                layer: layer.clone(),
                content: entry.text,
                source: entry.uri,
                confidence: entry.score.unwrap_or(0.0) as f64,
                tags: vec![],
                metadata: ContextItemMetadata {
                    item_type: if layer.contains("observation") {
                        "Observation".to_string()
                    } else if layer.contains("pattern") {
                        "Knowledge".to_string()
                    } else if layer.contains("instinct") {
                        "Learning".to_string()
                    } else {
                        "Knowledge".to_string()
                    },
                    validated: false,
                    domain: None,
                },
            });
        }
    }

    let elapsed = start.elapsed().as_millis() as i64;

    Ok(Json(ContextSearchResult {
        items: all_items,
        total_found: total_found as i64,
        search_time_ms: elapsed,
        layers_queried: scopes.iter().map(|s| s.to_string()).collect(),
    }))
}

/// 컨텍스트 검색
pub async fn search_context(
    Query(params): Query<ContextSearchParams>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<ContextSearchResult>, StatusCode> {
    let query = params.query.as_str();
    let limit = params.limit.unwrap_or(20);

    if query.is_empty() {
        return Ok(Json(ContextSearchResult {
            items: vec![],
            total_found: 0,
            search_time_ms: 0,
            layers_queried: vec![],
        }));
    }

    let start = std::time::Instant::now();

    // Search in context scope
    let results: Vec<MemvidEntry> = store
        .search(query, limit, Some(ScopeRegistry::MUSE_CONTEXT), 200)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let items: Vec<ContextItem> = results
        .into_iter()
        .map(|entry| ContextItem {
            id: entry.frame_id.to_string(),
            layer: "context".to_string(),
            content: entry.text,
            source: entry.uri,
            confidence: entry.score.unwrap_or(0.0) as f64,
            tags: vec![],
            metadata: ContextItemMetadata {
                item_type: "Knowledge".to_string(),
                validated: false,
                domain: None,
            },
        })
        .collect();

    let elapsed = start.elapsed().as_millis() as i64;
    let total_found = items.len() as i64;

    Ok(Json(ContextSearchResult {
        items,
        total_found,
        search_time_ms: elapsed,
        layers_queried: vec![ScopeRegistry::MUSE_CONTEXT.to_string()],
    }))
}

/// 도메인 목록 조회
pub async fn get_domains(
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<Vec<DomainInfo>>, StatusCode> {
    let patterns = load_patterns_from_store(&store).await?;
    let instincts = load_instincts_from_store(&store).await?;

    Ok(Json(domain_counts_from_records(&patterns, &instincts)))
}

/// 도메인 진화
pub async fn evolve_domain(
    Path(domain): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<Suggestion>, StatusCode> {
    let patterns = load_patterns_from_store(&store).await?;
    let instincts = load_instincts_from_store(&store).await?;

    evolve_domain_from_records(&domain, &patterns, &instincts)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn unix_timestamp_seconds_handles_times_before_epoch() {
        let before_epoch = UNIX_EPOCH - Duration::from_secs(1);

        assert_eq!(unix_timestamp_seconds(before_epoch), 0);
    }

    #[test]
    fn unix_timestamp_seconds_converts_epoch_offset() {
        let time = UNIX_EPOCH + Duration::from_secs(42);

        assert_eq!(unix_timestamp_seconds(time), 42);
    }

    #[test]
    fn pattern_from_value_uses_memory_confidence_fallback() {
        let mut confidence_map = HashMap::new();
        confidence_map.insert("pattern_auth".to_string(), 0.91);
        let value = serde_json::json!({
            "id": "pattern_auth",
            "description": "auth checks repeat",
            "domain": "security",
            "occurrences": 5,
            "created_at": "2026-01-01T00:00:00Z"
        });

        let pattern = pattern_from_value(value, &confidence_map);

        assert_eq!(pattern.id, "pattern_auth");
        assert_eq!(pattern.confidence, 0.91);
        assert_eq!(pattern.count, 5);
    }

    #[test]
    fn pattern_from_value_prefers_explicit_confidence() {
        let mut confidence_map = HashMap::new();
        confidence_map.insert("pattern_auth".to_string(), 0.91);
        let value = serde_json::json!({
            "id": "pattern_auth",
            "confidence": 0.51
        });

        let pattern = pattern_from_value(value, &confidence_map);

        assert_eq!(pattern.confidence, 0.51);
    }

    #[test]
    fn suggestion_from_value_uses_created_alias() {
        let value = serde_json::json!({
            "id": "sug_auth",
            "type": "skill",
            "title": "Auth skill",
            "description": "Generate an auth skill",
            "confidence": 0.73,
            "created": "2026-01-01T00:00:00Z"
        });

        let suggestion = suggestion_from_value(value);

        assert_eq!(suggestion.id, "sug_auth");
        assert_eq!(suggestion.suggestion_type, "skill");
        assert_eq!(suggestion.confidence, 0.73);
        assert_eq!(suggestion.created_at, "2026-01-01T00:00:00Z");
    }

    #[test]
    fn suggestion_from_value_falls_back_to_created_at() {
        let value = serde_json::json!({
            "id": "sug_rule",
            "created_at": "2026-01-02T00:00:00Z"
        });

        let suggestion = suggestion_from_value(value);

        assert_eq!(suggestion.id, "sug_rule");
        assert_eq!(suggestion.created_at, "2026-01-02T00:00:00Z");
    }

    #[test]
    fn domain_counts_from_records_counts_non_empty_domains() {
        let patterns = vec![
            Pattern {
                id: "pattern_1".to_string(),
                pattern: "fmt".to_string(),
                confidence: 0.8,
                count: 3,
                domain: "code-style".to_string(),
                created_at: String::new(),
            },
            Pattern {
                id: "pattern_2".to_string(),
                pattern: "test".to_string(),
                confidence: 0.7,
                count: 2,
                domain: "testing".to_string(),
                created_at: String::new(),
            },
        ];
        let instincts = vec![
            Instinct {
                id: "instinct_1".to_string(),
                trigger: "fmt".to_string(),
                confidence: 0.9,
                domain: "code-style".to_string(),
                action: String::new(),
                evidence: String::new(),
                created_at: String::new(),
                source: "auto_discovered".to_string(),
            },
            Instinct {
                id: "instinct_2".to_string(),
                trigger: "empty".to_string(),
                confidence: 0.1,
                domain: " ".to_string(),
                action: String::new(),
                evidence: String::new(),
                created_at: String::new(),
                source: "auto_discovered".to_string(),
            },
        ];

        let domains = domain_counts_from_records(&patterns, &instincts);

        assert_eq!(domains.len(), 2);
        assert_eq!(domains[0].name, "code-style");
        assert_eq!(domains[0].count, 2);
        assert_eq!(domains[1].name, "testing");
        assert_eq!(domains[1].count, 1);
    }

    #[test]
    fn parse_rules_from_content_reads_markdown_toml_blocks() {
        let content = r#"
# Rules

```toml
[[rule]]
id = "G-API-001"
name = "Use async handlers"
severity = "high"
check = "handler_not_async"
enabled = false
```

```toml
id = invalid"
```

```bash
echo ignored
```
"#;

        let rules = parse_rules_from_content(content);

        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].id, "G-API-001");
        assert_eq!(rules[0].rule, "Use async handlers");
        assert_eq!(rules[0].event, "high");
        assert_eq!(rules[0].matcher, "handler_not_async");
        assert!(!rules[0].enabled);
    }

    #[cfg(unix)]
    #[test]
    fn collect_rule_files_does_not_follow_symlinked_dirs() {
        let dir = tempfile::tempdir().expect("rules dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::fs::write(dir.path().join("local.md"), "# Local").expect("local rule");
        std::fs::write(outside.path().join("outside.md"), "# Outside").expect("outside rule");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("linked")).expect("linked dir");

        let mut paths = Vec::new();
        collect_rule_files(dir.path(), &mut paths);

        assert_eq!(paths, vec![dir.path().join("local.md")]);
    }

    #[test]
    fn parse_rules_from_content_reads_nested_rules_table() {
        let content = r#"
[[rules.rule]]
id = "K-PATH-001"
description = "Always use gido_paths"
pattern = 'PathBuf::from\("\.gido'
action = "Replace direct .gido access"
"#;

        let rules = parse_rules_from_content(content);

        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].id, "K-PATH-001");
        assert_eq!(rules[0].rule, "Always use gido_paths");
        assert_eq!(rules[0].matcher, r#"PathBuf::from\("\.gido"#);
        assert_eq!(rules[0].action, "Replace direct .gido access");
        assert!(rules[0].enabled);
    }

    #[test]
    fn rule_from_add_request_trims_and_defaults_fields() {
        let request = AddRuleRequest {
            rule: "  Use structured parsers  ".to_string(),
            event: Some(" ".to_string()),
            matcher: None,
            action: None,
            enabled: None,
        };

        let rule = rule_from_add_request(request, "web-test".to_string()).unwrap();

        assert_eq!(rule.id, "web-test");
        assert_eq!(rule.rule, "Use structured parsers");
        assert_eq!(rule.event, "manual");
        assert_eq!(rule.matcher, "");
        assert_eq!(rule.action, "Use structured parsers");
        assert!(rule.enabled);
    }

    #[test]
    fn rule_from_add_request_rejects_empty_rule() {
        let request = AddRuleRequest {
            rule: " ".to_string(),
            event: None,
            matcher: None,
            action: None,
            enabled: None,
        };

        assert!(rule_from_add_request(request, "web-test".to_string()).is_none());
    }

    #[test]
    fn managed_rule_mutators_update_only_matching_rules() {
        let mut rules = vec![
            Rule {
                id: "rule-1".to_string(),
                rule: "First".to_string(),
                event: "manual".to_string(),
                matcher: String::new(),
                action: String::new(),
                enabled: true,
            },
            Rule {
                id: "rule-2".to_string(),
                rule: "Second".to_string(),
                event: "manual".to_string(),
                matcher: String::new(),
                action: String::new(),
                enabled: true,
            },
        ];

        assert!(set_managed_rule_enabled(&mut rules, "rule-2", false));
        assert!(!rules[1].enabled);
        assert!(!set_managed_rule_enabled(&mut rules, "missing", true));
        assert!(remove_managed_rule(&mut rules, "rule-1"));
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].id, "rule-2");
        assert!(!remove_managed_rule(&mut rules, "missing"));
    }

    #[test]
    fn evolve_domain_from_records_builds_suggestion_from_domain_records() {
        let patterns = vec![Pattern {
            id: "pattern_1".to_string(),
            pattern: "prefer Result returns".to_string(),
            confidence: 0.9,
            count: 3,
            domain: "Rust".to_string(),
            created_at: String::new(),
        }];
        let instincts = vec![Instinct {
            id: "instinct_1".to_string(),
            trigger: "avoid unwrap".to_string(),
            confidence: 0.7,
            domain: "rust".to_string(),
            action: String::new(),
            evidence: String::new(),
            created_at: String::new(),
            source: "auto_discovered".to_string(),
        }];

        let suggestion = evolve_domain_from_records("RUST", &patterns, &instincts).unwrap();

        assert_eq!(suggestion.id, "evolve-rust");
        assert_eq!(suggestion.suggestion_type, "skill");
        assert_eq!(suggestion.confidence, 0.8);
        assert!(suggestion.description.contains("prefer Result returns"));
    }

    #[test]
    fn evolve_domain_from_records_returns_none_for_empty_domain() {
        assert!(evolve_domain_from_records(" ", &[], &[]).is_none());
    }

    #[test]
    fn domain_slug_collapses_non_ascii_and_separators() {
        assert_eq!(domain_slug("Rust / API!!"), "rust-api");
        assert_eq!(domain_slug("규칙"), "domain");
    }

    #[test]
    fn instinct_from_value_uses_memory_confidence_fallback() {
        let mut confidence_map = HashMap::new();
        confidence_map.insert("instinct_auth".to_string(), 0.87);
        let value = serde_json::json!({
            "id": "instinct_auth",
            "trigger": "auth failure",
            "domain": "security",
            "action": "check auth flow",
            "evidence": "3 occurrences",
            "created_at": "2026-01-01T00:00:00Z",
            "source": "imported"
        });

        let instinct = instinct_from_value(value, &confidence_map);

        assert_eq!(instinct.id, "instinct_auth");
        assert_eq!(instinct.confidence, 0.87);
        assert_eq!(instinct.domain, "security");
    }

    #[test]
    fn instinct_from_value_prefers_explicit_confidence() {
        let mut confidence_map = HashMap::new();
        confidence_map.insert("instinct_auth".to_string(), 0.87);
        let value = serde_json::json!({
            "id": "instinct_auth",
            "confidence": 0.42
        });

        let instinct = instinct_from_value(value, &confidence_map);

        assert_eq!(instinct.confidence, 0.42);
    }
}
