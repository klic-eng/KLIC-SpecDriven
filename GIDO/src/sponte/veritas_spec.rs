//! Spec track verification module
//!
//! Evaluates spec quality using Structure, Clarity, Completeness, EARS+RFC2119 criteria.
//! Scoring rubric (100 points total):
//!   - Structure (30): frontmatter, name, description, arguments, options, examples, workflows, steps, gates
//!   - Clarity (25): flow diagram, tables, code blocks, conditional logic, prohibitions
//!   - Completeness (25): error handling, edge cases, output format, related commands, agent details
//!   - EARS-RFC (20): RFC keywords, WHEN patterns, requirement IDs, tier markers

use std::path::Path;

use regex::Regex;

use super::metric::SpecWeights;

const DISCOVERY_MIN_DETAIL_LEN: usize = 30;
const LINE_EVIDENCE_PATTERN: &str =
    r"(?:requirements\.md|design\.md|tasks\.md|acceptance\.md):\d+\b";
const PROHIBITION_PATTERN: &str = r"(?i)금지|하지 않|절대|NEVER|HARD-GATE";
const ERROR_HANDLING_PATTERN: &str = r"실패|오류|에러|fallback|폴백|재시도";
const EDGE_CASE_PATTERN: &str = r"(?i)엣지|edge.case|세트|대안|변경.*요청|예외|경계";
const AGENT_DETAIL_PATTERN: &str = r"에이전트.*호출|Agent.*도구|에이전트.*실행";
const RFC_KEYWORD_PATTERN: &str = r"(?i)\bMUST\b|\bSHALL\b|\bSHOULD\b|\bMAY\b|반드시|해야 한다";
const WHEN_PATTERN: &str = r"(?i)\bWHEN\b|경우|시$|때$";
const REQUIREMENT_ID_PATTERN: &str = r"G-[A-Z]+-[A-Z]+-\d+";
const TIER_MARKER_PATTERN: &str = r"🟢|🔵|🟡|🔴|MVP|Core|Product";

fn compile_veritas_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

fn regex_is_match(pattern: &str, content: &str) -> bool {
    compile_veritas_regex(pattern)
        .map(|re| re.is_match(content))
        .unwrap_or(false)
}

fn regex_match_count(pattern: &str, content: &str) -> usize {
    compile_veritas_regex(pattern)
        .map(|re| re.find_iter(content).count())
        .unwrap_or(0)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscoveryEvidenceVerdict {
    Confirmed,
    Discarded(String),
}

/// Evaluate spec quality for the spec track.
///
/// If weights are provided, they scale the four category scores.
/// Otherwise uses default weights (0.30, 0.25, 0.25, 0.20).
pub fn evaluate_spec(
    target: &Path,
    weights: &SpecWeights,
    project_root: &Path,
) -> Result<f64, String> {
    let resolved = if target.is_absolute() {
        target.to_path_buf()
    } else {
        project_root.join(target)
    };

    let content = std::fs::read_to_string(&resolved).map_err(|e| {
        format!(
            "Spec file not found: {} (resolved: {}, err: {e})",
            target.display(),
            resolved.display()
        )
    })?;

    let structure = score_structure(&content);
    let clarity = score_clarity(&content);
    let completeness = score_completeness(&content);
    let ears_rfc = score_ears_rfc(&content);

    // Normalize each category to 0.0-1.0, then apply weights
    let total_weight =
        weights.trust_plus + weights.ears_compliance + weights.completeness + weights.constitution;
    if total_weight == 0.0 {
        return Ok(0.0);
    }

    // Map weights to categories: trust_plus→structure, ears_compliance→ears_rfc, completeness→completeness, constitution→clarity
    let weighted = (structure as f64 / 30.0) * weights.trust_plus
        + (ears_rfc as f64 / 20.0) * weights.ears_compliance
        + (completeness as f64 / 25.0) * weights.completeness
        + (clarity as f64 / 25.0) * weights.constitution;

    let score = (weighted / total_weight) * 100.0;
    Ok(score.min(100.0))
}

/// Adversarial evidence gate for spec cross-discovery LLM findings.
///
/// Discovery findings are accepted only when they name a template/kind, point
/// to affected specs, include enough concrete detail, and cite a line-level
/// evidence location such as `requirements.md:42`.
pub fn evaluate_discovery_evidence(
    kind_label: &str,
    affected_specs: &[String],
    detail: &str,
) -> DiscoveryEvidenceVerdict {
    if kind_label.trim().is_empty() {
        return DiscoveryEvidenceVerdict::Discarded(
            "kind_label이 비어 있어 템플릿 판정 불가".into(),
        );
    }

    if affected_specs.is_empty() {
        return DiscoveryEvidenceVerdict::Discarded(
            "affected_specs가 비어 있어 증거 불충분".into(),
        );
    }

    if detail.trim().len() < DISCOVERY_MIN_DETAIL_LEN {
        return DiscoveryEvidenceVerdict::Discarded(format!(
            "detail이 너무 짧음 ({} chars < {} 최소)",
            detail.trim().len(),
            DISCOVERY_MIN_DETAIL_LEN
        ));
    }

    if !has_line_evidence(detail) {
        return DiscoveryEvidenceVerdict::Discarded(
            "관련 라인 증거가 없음 (requirements.md:<line> 필요)".into(),
        );
    }

    DiscoveryEvidenceVerdict::Confirmed
}

fn has_line_evidence(detail: &str) -> bool {
    regex_is_match(LINE_EVIDENCE_PATTERN, detail)
}

fn score_structure(content: &str) -> u32 {
    let mut score = 0u32;

    // YAML frontmatter
    if content.starts_with("---") {
        score += 5;
    }
    // name field
    if content.contains("\nname:") || content.starts_with("name:") {
        score += 3;
    }
    // description
    if content.contains("\ndescription:") {
        score += 2;
    }
    // arguments
    if content.contains("\narguments:") {
        score += 3;
    }
    // options
    if content.contains("\noptions:") {
        score += 3;
    }
    // examples
    if content.contains("\nexamples:") {
        score += 3;
    }
    // workflows
    if content.contains("\nworkflows:") {
        score += 2;
    }
    // Step sections (### Step)
    let step_count = content.matches("### Step").count();
    if step_count >= 3 {
        score += 5;
    }
    // Gate references
    let gate_count = content.matches("[Gate").count();
    if gate_count >= 3 {
        score += 4;
    }

    score.min(30)
}

fn score_clarity(content: &str) -> u32 {
    let mut score = 0u32;

    // Flow diagram with arrows
    if content.contains('↓') {
        score += 5;
    }
    // Tables (| rows)
    let table_rows = content.lines().filter(|l| l.starts_with('|')).count();
    if table_rows >= 5 {
        score += 5;
    }
    // Code blocks
    let code_blocks = content.matches("```").count();
    if code_blocks >= 4 {
        score += 5;
    }
    // Conditional logic (--flag references)
    let flag_refs = content.matches("--").count();
    if flag_refs >= 3 {
        score += 5;
    }
    // Prohibitions
    let prohib_count = regex_match_count(PROHIBITION_PATTERN, content);
    if prohib_count >= 3 {
        score += 5;
    }

    score.min(25)
}

fn score_completeness(content: &str) -> u32 {
    let mut score = 0u32;

    // Error handling
    if regex_is_match(ERROR_HANDLING_PATTERN, content) {
        score += 5;
    }
    // Edge cases
    let edge_count = regex_match_count(EDGE_CASE_PATTERN, content);
    if edge_count >= 3 {
        score += 5;
    }
    // Output format
    if content.contains("## 최종 출력") || content.contains("## Output") {
        score += 5;
    }
    // Related commands
    if content.contains("related:") {
        score += 5;
    }
    // Agent details
    let agent_count = regex_match_count(AGENT_DETAIL_PATTERN, content);
    if agent_count >= 3 {
        score += 5;
    }

    score.min(25)
}

fn score_ears_rfc(content: &str) -> u32 {
    let mut score = 0u32;

    // RFC 2119 keywords
    let rfc_count = regex_match_count(RFC_KEYWORD_PATTERN, content);
    if rfc_count >= 5 {
        score += 5;
    }
    if rfc_count >= 10 {
        score += 3;
    }
    // WHEN/IF conditional patterns
    let when_count = regex_match_count(WHEN_PATTERN, content);
    if when_count >= 3 {
        score += 4;
    }
    // Requirement IDs (G-XXX-XXX-NNN)
    if regex_is_match(REQUIREMENT_ID_PATTERN, content) {
        score += 4;
    }
    // Tier markers
    if regex_is_match(TIER_MARKER_PATTERN, content) {
        score += 4;
    }

    score.min(20)
}

#[cfg(test)]
mod tests {
    use super::super::metric::SpecWeights;
    use super::*;
    use std::io::Write;

    fn default_weights() -> SpecWeights {
        SpecWeights {
            trust_plus: 0.40,
            ears_compliance: 0.30,
            completeness: 0.20,
            constitution: 0.10,
        }
    }

    #[test]
    fn compile_veritas_regex_reports_invalid_patterns() {
        let err = compile_veritas_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn test_evaluate_missing_file() {
        let w = default_weights();
        let result = evaluate_spec(Path::new("nonexistent.md"), &w, Path::new("/tmp"));
        assert!(result.is_err());
    }

    #[test]
    fn test_evaluate_minimal_spec() {
        let mut tmp = tempfile::NamedTempFile::new().unwrap();
        write!(tmp, "---\nname: test\n---\n# Test\nHello").unwrap();
        let w = default_weights();
        let result = evaluate_spec(tmp.path(), &w, Path::new("/tmp"));
        assert!(result.is_ok());
        let score = result.unwrap();
        assert!(score > 0.0, "minimal spec should score > 0");
        assert!(score < 50.0, "minimal spec should score < 50");
    }

    #[test]
    fn test_evaluate_rich_spec() {
        let mut tmp = tempfile::NamedTempFile::new().unwrap();
        write!(
            tmp,
            r#"---
name: test
description: Test command
arguments:
  - name: foo
options:
  - name: --bar
examples:
  - command: test
workflows:
  - name: w1
---

## 요구사항

🟢 **[G-SFR-TEST-001]** MVP
WHEN user runs command,
system **MUST** do something.

🔵 **[G-SFR-TEST-002]** Core
IF --bar flag is set,
system **SHOULD** do another thing.

WHEN error occurs, system **MUST** report.
WHEN timeout, system **MUST** retry.

### Step 1: Validate
[Gate 1] Check input

### Step 2: Execute
[Gate 2] Verify output

### Step 3: Complete
[Gate 3] Final check

```
start
    ↓
validate
    ↓
execute
```

| Col1 | Col2 |
|------|------|
| a | b |
| c | d |
| e | f |
| g | h |
| i | j |

절대 금지: 하지 않는다. NEVER do this.

실패 시 에러를 보고한다.
에이전트 호출 도구로 실행한다.
에이전트를 호출하여 결과를 확인한다.
Agent 도구로 검증한다.

엣지 케이스: 빈 입력, 예외 상황, 경계값

## 최종 출력
Output format here

related:
  - other:command
"#
        )
        .unwrap();
        let w = default_weights();
        let result = evaluate_spec(tmp.path(), &w, Path::new("/tmp"));
        assert!(result.is_ok());
        let score = result.unwrap();
        assert!(score > 80.0, "rich spec should score > 80, got {score}");
    }

    #[test]
    fn test_score_structure() {
        let content = "---\nname: x\ndescription: y\narguments:\noptions:\nexamples:\nworkflows:\n---\n### Step 1\n### Step 2\n### Step 3\n[Gate 1] [Gate 2] [Gate 3]";
        assert_eq!(score_structure(content), 30);
    }

    #[test]
    fn test_score_ears_rfc_empty() {
        assert_eq!(score_ears_rfc("just plain text"), 0);
    }

    #[test]
    fn test_score_ears_rfc_full() {
        let content = "MUST MUST MUST SHALL SHALL SHOULD SHOULD MAY MAY MAY 반드시\nWHEN x WHEN y WHEN z\nG-SFR-TEST-001\n🟢 MVP";
        assert_eq!(score_ears_rfc(content), 20);
    }

    #[test]
    fn test_discovery_evidence_confirms_line_level_detail() {
        let specs = vec!["spec_a".to_string(), "spec_b".to_string()];
        let verdict = evaluate_discovery_evidence(
            "tier-inconsistency",
            &specs,
            "spec_a MVP depends on spec_b RFP at spec_a/requirements.md:13",
        );

        assert_eq!(verdict, DiscoveryEvidenceVerdict::Confirmed);
    }

    #[test]
    fn test_discovery_evidence_discards_missing_line_reference() {
        let specs = vec!["spec_a".to_string(), "spec_b".to_string()];
        let verdict = evaluate_discovery_evidence(
            "tier-inconsistency",
            &specs,
            "spec_a MVP depends on spec_b RFP without a line reference",
        );

        assert!(matches!(verdict, DiscoveryEvidenceVerdict::Discarded(_)));
    }

    #[test]
    fn test_discovery_evidence_discards_missing_specs() {
        let verdict = evaluate_discovery_evidence(
            "conflicting-source-of-truth",
            &[],
            "DATABASE_URL differs between specs at spec_a/requirements.md:17",
        );

        assert!(matches!(verdict, DiscoveryEvidenceVerdict::Discarded(_)));
    }
}
