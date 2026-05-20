//! Research phase for Sponte experiment framework.
//!
//! Provides a pre-hypothesis research step that classifies bottlenecks,
//! gathers relevant sources, and produces evidence-based preliminary hypotheses.
//! Consumed by `sponte:ratio` to improve hypothesis quality.

use serde::{Deserialize, Serialize};

/// Research phase output — consumed by ratio.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchOutput {
    /// Problem classification (compute/memory/IO/scheduler/misconfig).
    pub bottleneck: BottleneckClassification,
    /// Sources consulted during research.
    pub sources: Vec<ResearchSource>,
    /// Evidence-based preliminary hypothesis draft.
    pub preliminary_hypothesis: String,
    /// Tokens consumed by research phase (cost metric).
    pub tokens_used: usize,
    /// Wall-clock time for research phase (ms).
    pub duration_ms: u64,
}

/// Classification of the performance bottleneck being investigated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BottleneckClassification {
    ComputeBound,
    MemoryBandwidthBound,
    IOBound,
    SchedulerBound,
    Misconfiguration,
    Unknown,
}

impl BottleneckClassification {
    /// Parse from string (case-insensitive).
    pub fn from_str_lossy(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "compute" | "compute_bound" => Self::ComputeBound,
            "memory" | "memory_bandwidth" | "memory_bandwidth_bound" => Self::MemoryBandwidthBound,
            "io" | "io_bound" => Self::IOBound,
            "scheduler" | "scheduler_bound" => Self::SchedulerBound,
            "misconfig" | "misconfiguration" => Self::Misconfiguration,
            _ => Self::Unknown,
        }
    }

    /// Display name for reports.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ComputeBound => "Compute-Bound",
            Self::MemoryBandwidthBound => "Memory-Bandwidth-Bound",
            Self::IOBound => "IO-Bound",
            Self::SchedulerBound => "Scheduler-Bound",
            Self::Misconfiguration => "Misconfiguration",
            Self::Unknown => "Unknown",
        }
    }
}

/// A source consulted during the research phase.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchSource {
    /// Type of source.
    pub source_type: ResearchSourceType,
    /// Location identifier (file path, URL, node ID, etc.).
    pub location: String,
    /// Relevance score 0.0–1.0.
    pub relevance_score: f64,
    /// Key finding from this source.
    pub key_finding: String,
}

/// Type of research source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResearchSourceType {
    /// Project source code files.
    Codebase,
    /// GitHub/GitLab issues.
    Issue,
    /// Official documentation, README.
    Documentation,
    /// Papers, arXiv.
    Literature,
    /// Copula previous experiment cases.
    Memory,
}

impl ResearchSourceType {
    /// Parse from string (case-insensitive).
    pub fn from_str_lossy(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "codebase" | "code" => Self::Codebase,
            "issue" => Self::Issue,
            "documentation" | "docs" | "doc" => Self::Documentation,
            "literature" | "paper" => Self::Literature,
            "memory" | "copula" => Self::Memory,
            _ => Self::Codebase,
        }
    }
}

/// Configuration for the research phase, parsed from program.md `[research]` section.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResearchConfig {
    /// Whether research phase is enabled.
    pub enabled: bool,
    /// Allowed source types.
    pub allowed_sources: Vec<ResearchSourceType>,
    /// Maximum number of sources to consult.
    pub max_sources: usize,
    /// Maximum token budget for research.
    pub max_tokens: usize,
    /// Whether to use Copula memory for similar case search.
    pub use_memory: bool,
}

impl ResearchConfig {
    /// Default research configuration (enabled, all sources, conservative budget).
    pub fn enabled_default() -> Self {
        Self {
            enabled: true,
            allowed_sources: vec![
                ResearchSourceType::Codebase,
                ResearchSourceType::Issue,
                ResearchSourceType::Documentation,
                ResearchSourceType::Literature,
                ResearchSourceType::Memory,
            ],
            max_sources: 10,
            max_tokens: 4000,
            use_memory: false,
        }
    }

    /// Disabled research configuration (baseline comparison group).
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            allowed_sources: vec![],
            max_sources: 0,
            max_tokens: 0,
            use_memory: false,
        }
    }
}

/// Parse ResearchConfig from program.md content.
/// Looks for `## Research` section with key-value pairs.
pub fn parse_research_config(program_md: &str) -> ResearchConfig {
    let mut config = ResearchConfig::default();

    let mut in_section = false;
    for line in program_md.lines() {
        let trimmed = line.trim();

        if trimmed == "## Research" || trimmed == "## research" {
            in_section = true;
            continue;
        }
        if in_section && trimmed.starts_with("## ") {
            break;
        }
        if !in_section {
            continue;
        }

        if let Some(val) = parse_bool_field(trimmed, "enabled") {
            config.enabled = val;
        } else if let Some(val) = parse_bool_field(trimmed, "use_memory") {
            config.use_memory = val;
        } else if let Some(val) = parse_usize_field(trimmed, "max_sources") {
            config.max_sources = val;
        } else if let Some(val) = parse_usize_field(trimmed, "max_tokens") {
            config.max_tokens = val;
        } else if let Some(sources_str) = parse_str_field(trimmed, "allowed_sources") {
            config.allowed_sources = sources_str
                .split(',')
                .map(|s| ResearchSourceType::from_str_lossy(s.trim()))
                .collect();
        }
    }

    config
}

fn parse_bool_field(line: &str, key: &str) -> Option<bool> {
    let prefix = format!("{key}:");
    line.strip_prefix(&prefix)
        .and_then(|v| v.trim().parse::<bool>().ok())
}

fn parse_usize_field(line: &str, key: &str) -> Option<usize> {
    let prefix = format!("{key}:");
    line.strip_prefix(&prefix)
        .and_then(|v| v.trim().parse::<usize>().ok())
}

fn parse_str_field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let prefix = format!("{key}:");
    line.strip_prefix(&prefix).map(|v| v.trim())
}

/// Build the research agent prompt.
///
/// Called when `research.enabled == true`. Instructs the agent to:
/// 1. Classify the bottleneck type
/// 2. Consult allowed sources (codebase, issues, docs, literature, memory)
/// 3. Produce a preliminary hypothesis with evidence
///
/// Leakage prevention is embedded in the prompt.
pub fn build_research_prompt(
    program_md: &str,
    mem_summary: &str,
    _track: &str,
    recent_hypothesis: Option<&str>,
    config: &ResearchConfig,
) -> String {
    let allowed_list = config
        .allowed_sources
        .iter()
        .map(|s| {
            format!(
                "- {}",
                match s {
                    ResearchSourceType::Codebase => "codebase (project source code)",
                    ResearchSourceType::Issue => "issues (GitHub/GitLab issues)",
                    ResearchSourceType::Documentation => "documentation (README, official docs)",
                    ResearchSourceType::Literature => "literature (papers, arXiv)",
                    ResearchSourceType::Memory => "memory (Copula previous experiments)",
                }
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let recent_section = match recent_hypothesis {
        Some(h) => format!(
            "\n## Recently Failed Hypothesis\n{}\n\
            → This approach failed. Your research should explain WHY and propose a different direction.\n",
            h
        ),
        None => String::new(),
    };

    format!(
        r#"# Sponte Research — Pre-Hypothesis Investigation

You are the `sponte:research` agent. Before ratio generates a hypothesis, you investigate the problem.

## goal.md
{program_md}

## memory.md Summary
{mem_summary}
{recent_section}
## Your Task

### Step 1: Classify Bottleneck
Determine what type of bottleneck this optimization problem faces:
- **Compute-Bound**: CPU/GPU utilization is the limiting factor
- **Memory-Bandwidth-Bound**: Memory access patterns limit throughput
- **IO-Bound**: Disk/network I/O is the bottleneck
- **Scheduler-Bound**: Task scheduling, concurrency, or parallelism issues
- **Misconfiguration**: Wrong settings, flags, or parameters

Output: `Bottleneck: <type>`

### Step 2: Consult Sources
You may consult these sources (max {max_sources} sources):
{allowed_list}

For each source, record:
- Location (file path, URL, or identifier)
- Relevance score (0.0-1.0)
- Key finding (1 sentence)

### Step 3: Preliminary Hypothesis
Based on your research, draft a preliminary hypothesis:
- What specific change to make (file paths included)
- Why this change should work (cite sources)
- Expected outcome
- Risk assessment

## Leakage Prevention (CRITICAL)
You MUST NOT:
- Look up benchmark answers or expected scores
- Search for solutions to the specific benchmark/problem being optimized
- Read any LLM-generated solutions or writeups about this exact problem
- Use external AI to generate solutions

You MAY:
- Read project source code to understand architecture
- Consult documentation for APIs, libraries, configuration options
- Review GitHub issues for known bugs or performance discussions
- Reference general performance optimization principles from papers/literature
- Search Copula memory for similar patterns from OTHER projects

## Budget
Aim to complete in 15-20 tool calls.

## Output Format

### Bottleneck Classification
Bottleneck: <type>

### Sources Consulted
| # | Type | Location | Relevance | Key Finding |
|---|------|----------|-----------|-------------|

### Preliminary Hypothesis
- What:
- Why:
- Expected:
- Risk:
"#,
        max_sources = config.max_sources,
    )
}

/// Parse research output from agent response text.
/// Extracts bottleneck, sources, and preliminary hypothesis.
pub fn parse_research_output(output: &str) -> Result<ResearchOutput, String> {
    // Extract bottleneck
    let bottleneck = extract_bottleneck(output)?;

    // Extract sources table
    let sources = extract_sources(output)?;

    // Extract preliminary hypothesis
    let preliminary_hypothesis = extract_preliminary_hypothesis(output)?;

    Ok(ResearchOutput {
        bottleneck,
        sources,
        preliminary_hypothesis,
        tokens_used: 0, // filled by caller
        duration_ms: 0, // filled by caller
    })
}

fn extract_bottleneck(output: &str) -> Result<BottleneckClassification, String> {
    let marker = "Bottleneck:";
    let line = output
        .lines()
        .find(|l| l.contains(marker))
        .ok_or("Research output missing 'Bottleneck:' line")?;
    let value = line.split(marker).nth(1).map(|s| s.trim()).unwrap_or("");
    Ok(BottleneckClassification::from_str_lossy(value))
}

fn extract_sources(output: &str) -> Result<Vec<ResearchSource>, String> {
    let mut sources = Vec::new();
    let mut in_table = false;

    for line in output.lines() {
        if line.contains("### Sources Consulted") || line.contains("Sources Consulted") {
            in_table = true;
            continue;
        }
        if in_table && (line.starts_with("### ") || line.starts_with("## ")) {
            break;
        }
        if in_table && line.starts_with('|') && !line.contains("---") {
            // Skip header row
            if line.contains("Type") && line.contains("Location") {
                continue;
            }
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() >= 6 {
                let source_type = ResearchSourceType::from_str_lossy(parts[2].trim());
                let location = parts[3].trim().to_string();
                let relevance = parts[4].trim().parse::<f64>().unwrap_or(0.5);
                let finding = parts[5].trim().to_string();
                if !location.is_empty() || !finding.is_empty() {
                    sources.push(ResearchSource {
                        source_type,
                        location,
                        relevance_score: relevance,
                        key_finding: finding,
                    });
                }
            }
        }
    }

    Ok(sources)
}

fn extract_preliminary_hypothesis(output: &str) -> Result<String, String> {
    let marker = "### Preliminary Hypothesis";
    let start = output
        .find(marker)
        .ok_or("Research output missing '### Preliminary Hypothesis' section")?;
    let section = &output[start + marker.len()..];
    let end = section.find("\n### ").unwrap_or(section.len());
    let text = section[..end].trim().to_string();
    if text.is_empty() {
        return Err("Preliminary hypothesis is empty".to_string());
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bottleneck_from_str_lossy() {
        assert_eq!(
            BottleneckClassification::from_str_lossy("compute_bound"),
            BottleneckClassification::ComputeBound
        );
        assert_eq!(
            BottleneckClassification::from_str_lossy("IO"),
            BottleneckClassification::IOBound
        );
        assert_eq!(
            BottleneckClassification::from_str_lossy("misconfig"),
            BottleneckClassification::Misconfiguration
        );
        assert_eq!(
            BottleneckClassification::from_str_lossy("scheduler"),
            BottleneckClassification::SchedulerBound
        );
        assert_eq!(
            BottleneckClassification::from_str_lossy("unknown"),
            BottleneckClassification::Unknown
        );
    }

    #[test]
    fn source_type_from_str_lossy() {
        assert_eq!(
            ResearchSourceType::from_str_lossy("codebase"),
            ResearchSourceType::Codebase
        );
        assert_eq!(
            ResearchSourceType::from_str_lossy("paper"),
            ResearchSourceType::Literature
        );
        assert_eq!(
            ResearchSourceType::from_str_lossy("copula"),
            ResearchSourceType::Memory
        );
    }

    #[test]
    fn parse_research_config_from_md() {
        let md = r#"# 연구 디렉티브

## Research
enabled: true
max_sources: 5
max_tokens: 2000
allowed_sources: codebase,documentation
use_memory: false

## 목표
메트릭을 최적화한다.
"#;
        let config = parse_research_config(md);
        assert!(config.enabled);
        assert_eq!(config.max_sources, 5);
        assert_eq!(config.max_tokens, 2000);
        assert!(!config.use_memory);
        assert_eq!(config.allowed_sources.len(), 2);
    }

    #[test]
    fn parse_research_config_missing_section() {
        let md = "# 연구 디렉티브\n## 목표\n최적화";
        let config = parse_research_config(md);
        assert!(!config.enabled); // default
    }

    #[test]
    fn test_parse_research_output() {
        let output = r#"### Bottleneck Classification
Bottleneck: compute_bound

### Sources Consulted
| # | Type | Location | Relevance | Key Finding |
|---|------|----------|-----------|-------------|
| 1 | codebase | src/hotpath.rs | 0.9 | Nested loop with O(n²) complexity |

### Preliminary Hypothesis
- What: Replace nested loop with HashMap lookup in src/hotpath.rs
- Why: Profiling shows 80% CPU time in the inner loop (source: src/hotpath.rs)
- Expected: 3-5x throughput improvement
- Risk: May increase memory usage slightly
"#;
        let result = parse_research_output(output).unwrap();
        assert_eq!(result.bottleneck, BottleneckClassification::ComputeBound);
        assert_eq!(result.sources.len(), 1);
        assert_eq!(result.sources[0].location, "src/hotpath.rs");
        assert!(result.preliminary_hypothesis.contains("HashMap lookup"));
    }

    #[test]
    fn build_research_prompt_contains_leakage_prevention() {
        let prompt = build_research_prompt(
            "## goal\noptimize",
            "mem summary",
            "code",
            None,
            &ResearchConfig::enabled_default(),
        );
        assert!(prompt.contains("Leakage Prevention"));
        assert!(prompt.contains("MUST NOT"));
    }

    #[test]
    fn build_research_prompt_with_recent_failure() {
        let prompt = build_research_prompt(
            "## goal\noptimize",
            "mem summary",
            "code",
            Some("Changed algorithm but no improvement"),
            &ResearchConfig::enabled_default(),
        );
        assert!(prompt.contains("Recently Failed Hypothesis"));
    }

    #[test]
    fn research_config_enabled_default() {
        let config = ResearchConfig::enabled_default();
        assert!(config.enabled);
        assert_eq!(config.allowed_sources.len(), 5);
        assert_eq!(config.max_sources, 10);
    }

    #[test]
    fn research_config_disabled() {
        let config = ResearchConfig::disabled();
        assert!(!config.enabled);
        assert!(config.allowed_sources.is_empty());
    }
}
