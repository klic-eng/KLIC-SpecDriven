use crate::lex::types::{
    LexArtifact, LexConstraints, LexContract, LexMeta, LexTest, LexVerificationReport, LexWhitelist,
};
use crate::requirement_ids::{extract_requirement_ids_from_spec, requirement_id_regex};
use regex::Regex;
use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

const FRONTMATTER_PATTERN: &str = r"(?s)^---\s*\n(.*?)\n---";
const FRONTMATTER_FIELD_PATTERN: &str = r#"(?m)^([A-Za-z0-9_]+):\s*\"?([^\"\n]+)\"?\s*$"#;
const REQUIREMENT_HEADER_TIER_PATTERN: &str = r#"^(?:\s*(?:[-*]|\d+\.)\s*)?(?:🟢|🔵|🟡|🔴)?\s*(?:\*\*)?\[?G-(?:[A-Z0-9]+-)+\d{3,}\]?(?:\*\*)?"#;
const REQUIREMENT_INLINE_TIER_PATTERN: &str = r#"(?:^|\s)[\[(](MVP|Core|Product|RFP)[\])](?:\s|$)"#;
const RELATED_FILES_HEADER_PATTERN: &str = r"^#{2,3}\s+(Related Files|관련 파일)\s*$";
const MARKDOWN_CODE_PATH_PATTERN: &str = r"`([^`]+)`";

static FRONTMATTER_RE: OnceLock<Result<Regex, regex::Error>> = OnceLock::new();
static FRONTMATTER_FIELD_RE: OnceLock<Result<Regex, regex::Error>> = OnceLock::new();
static REQUIREMENT_HEADER_TIER_RE: OnceLock<Result<Regex, regex::Error>> = OnceLock::new();
static REQUIREMENT_INLINE_TIER_RE: OnceLock<Result<Regex, regex::Error>> = OnceLock::new();
static RELATED_FILES_HEADER_RE: OnceLock<Result<Regex, regex::Error>> = OnceLock::new();
static MARKDOWN_CODE_PATH_RE: OnceLock<Result<Regex, regex::Error>> = OnceLock::new();

fn compile_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

fn cached_regex(
    cache: &'static OnceLock<Result<Regex, regex::Error>>,
    pattern: &str,
) -> Option<&'static Regex> {
    cache.get_or_init(|| compile_regex(pattern)).as_ref().ok()
}

pub fn build_contract_from_requirements_md(
    default_spec_id: &str,
    requirements_md: &str,
) -> Result<LexContract, String> {
    let frontmatter = extract_frontmatter(requirements_md);
    let spec_id = frontmatter
        .as_deref()
        .and_then(|content| frontmatter_field(content, "spec_id"))
        .unwrap_or_else(|| default_spec_id.to_string());
    let version = frontmatter
        .as_deref()
        .and_then(|content| frontmatter_field(content, "version"))
        .unwrap_or_else(|| "1.0.0".to_string());
    let frontmatter_tier = frontmatter
        .as_deref()
        .and_then(|content| frontmatter_field(content, "tier"));

    let requirement_ids = extract_requirement_ids_from_spec(requirements_md);
    if requirement_ids.is_empty() {
        return Err("요구사항 ID를 찾을 수 없습니다".to_string());
    }

    let requirement_tiers = extract_requirement_tiers(requirements_md, &requirement_ids);
    let inferred_max_tier = infer_max_tier(&requirement_tiers);
    let effective_tier = frontmatter_tier
        .clone()
        .or_else(|| inferred_max_tier.clone())
        .unwrap_or_else(|| "mvp".to_string());
    let max_tier = inferred_max_tier.unwrap_or_else(|| effective_tier.clone());
    let related_files = extract_related_files(requirements_md);
    let artifact_paths = if related_files.is_empty() {
        requirement_ids.clone()
    } else {
        related_files
    };

    let mut artifacts = Vec::new();
    let mut tests = Vec::new();

    for requirement_id in &requirement_ids {
        let requirement_tier = requirement_tiers
            .get(requirement_id)
            .cloned()
            .unwrap_or_else(|| effective_tier.clone());

        for related_file in &artifact_paths {
            artifacts.push(LexArtifact {
                path: related_file.clone(),
                kind: format!(
                    "requirement:requirement_id={}:tier={}:max_tier={}:requirement_tier={}",
                    requirement_id, effective_tier, max_tier, requirement_tier
                ),
            });
            tests.push(LexTest {
                path: related_file.clone(),
                kind: format!(
                    "trace:requirement_id={}:tier={}:max_tier={}:requirement_tier={}",
                    requirement_id, effective_tier, max_tier, requirement_tier
                ),
            });
        }
    }

    Ok(LexContract {
        meta: LexMeta { spec_id, version },
        artifacts,
        tests,
        constraints: LexConstraints::default(),
        whitelist: LexWhitelist::default(),
        findings: Vec::new(),
        verification: LexVerificationReport {
            passed: true,
            summary: format!(
                "generated from requirements.md; tier={}; max_tier={}",
                effective_tier, max_tier
            ),
            findings: Vec::new(),
        },
    })
}

fn extract_frontmatter(requirements_md: &str) -> Option<String> {
    cached_regex(&FRONTMATTER_RE, FRONTMATTER_PATTERN)?
        .captures(requirements_md)
        .and_then(|captures| captures.get(1))
        .map(|value| value.as_str().to_string())
}

fn frontmatter_field(frontmatter: &str, field: &str) -> Option<String> {
    cached_regex(&FRONTMATTER_FIELD_RE, FRONTMATTER_FIELD_PATTERN)?
        .captures_iter(frontmatter)
        .find_map(|captures| {
            let key = captures.get(1)?.as_str();
            if key == field {
                captures
                    .get(2)
                    .map(|value| value.as_str().trim().to_string())
            } else {
                None
            }
        })
}

fn extract_related_files(requirements_md: &str) -> Vec<String> {
    let mut in_related_files = false;
    let mut files = BTreeSet::new();

    for line in requirements_md.lines() {
        let trimmed = line.trim();

        if is_related_files_header(trimmed) {
            in_related_files = true;
            continue;
        }

        if in_related_files && trimmed.starts_with("### ") {
            break;
        }

        if !in_related_files || trimmed.is_empty() || trimmed.starts_with('>') {
            continue;
        }

        if trimmed.starts_with('|') {
            let cells = trimmed
                .split('|')
                .map(str::trim)
                .filter(|cell| !cell.is_empty())
                .collect::<Vec<_>>();
            if let Some(first_cell) = cells.first() {
                if let Some(path) = normalize_related_file_path(first_cell) {
                    files.insert(path);
                }
            }
            continue;
        }

        if let Some(path) =
            normalize_related_file_path(trimmed.trim_start_matches(['-', '*', '+']).trim())
        {
            files.insert(path);
        }
    }

    files.into_iter().collect()
}

fn is_related_files_header(line: &str) -> bool {
    cached_regex(&RELATED_FILES_HEADER_RE, RELATED_FILES_HEADER_PATTERN)
        .is_some_and(|regex| regex.is_match(line))
}

fn normalize_related_file_path(value: &str) -> Option<String> {
    let cleaned = value.trim();
    if cleaned.is_empty() {
        return None;
    }

    let candidate = cached_regex(&MARKDOWN_CODE_PATH_RE, MARKDOWN_CODE_PATH_PATTERN)
        .and_then(|regex| regex.captures(cleaned))
        .and_then(|captures| {
            captures
                .get(1)
                .map(|value| value.as_str().trim().to_string())
        })
        .unwrap_or_else(|| cleaned.to_string());

    let candidate = candidate.trim_matches('|').trim();
    if candidate.eq_ignore_ascii_case("file")
        || candidate.eq_ignore_ascii_case("file path")
        || candidate
            .chars()
            .all(|ch| ch == '-' || ch == ':' || ch == ' ')
    {
        return None;
    }

    (candidate.contains('/') || std::path::Path::new(candidate).extension().is_some())
        .then_some(candidate.to_string())
}

fn extract_requirement_tiers(
    requirements_md: &str,
    requirement_ids: &[String],
) -> HashMap<String, String> {
    let lines: Vec<&str> = requirements_md.lines().collect();
    let mut tiers = HashMap::new();
    let Ok(requirement_regex) = requirement_id_regex() else {
        return tiers;
    };

    for line in &lines {
        let Some(requirement_id) = requirement_regex
            .find(line)
            .map(|capture| capture.as_str().to_string())
        else {
            continue;
        };

        if !requirement_ids.contains(&requirement_id) {
            continue;
        }

        if let Some(tier) = detect_requirement_header_tier(line) {
            tiers.insert(requirement_id, tier);
        }
    }

    tiers
}

fn infer_max_tier(requirement_tiers: &HashMap<String, String>) -> Option<String> {
    let tier_rank = |tier: &str| match tier {
        "mvp" => 0,
        "core" => 1,
        "product" => 2,
        "rfp" => 3,
        _ => -1,
    };

    requirement_tiers
        .values()
        .max_by_key(|tier| tier_rank(tier.as_str()))
        .cloned()
}

fn detect_requirement_header_tier(line: &str) -> Option<String> {
    [
        ("🔴", "rfp"),
        ("🟡", "product"),
        ("🔵", "core"),
        ("🟢", "mvp"),
    ]
    .iter()
    .find_map(|(icon, tier)| line.contains(icon).then(|| (*tier).to_string()))
    .or_else(|| {
        let is_requirement_header =
            cached_regex(&REQUIREMENT_HEADER_TIER_RE, REQUIREMENT_HEADER_TIER_PATTERN)?
                .is_match(line);

        if !is_requirement_header {
            return None;
        }

        cached_regex(&REQUIREMENT_INLINE_TIER_RE, REQUIREMENT_INLINE_TIER_PATTERN)?
            .captures(line)
            .and_then(|captures: regex::Captures<'_>| captures.get(1))
            .map(|value| value.as_str().to_lowercase())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_regex_reports_invalid_patterns() {
        let err = compile_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn builds_contract_from_frontmatter_requirements_and_related_files() {
        let requirements_md = r#"---
spec_id: "checkout-flow"
version: "2.0.0"
tier: "core"
---

### Related Files
- `src/checkout.rs`

### Requirements

🟢 **[G-SFR-CHECKOUT-001]** MVP
WHEN 사용자가 결제를 요청하면 시스템은 MUST 주문을 생성한다.

🔵 **[G-SFR-CHECKOUT-002]** [Core]
WHEN 결제가 승인되면 시스템은 SHOULD 영수증을 저장한다.
"#;

        let contract =
            build_contract_from_requirements_md("fallback-spec", requirements_md).unwrap();

        assert_eq!(contract.meta.spec_id, "checkout-flow");
        assert_eq!(contract.meta.version, "2.0.0");
        assert_eq!(contract.artifacts.len(), 2);
        assert!(contract
            .artifacts
            .iter()
            .all(|artifact| artifact.path == "src/checkout.rs"));
        assert!(contract
            .artifacts
            .iter()
            .any(|artifact| artifact.kind.contains("requirement_tier=mvp")));
        assert!(contract
            .artifacts
            .iter()
            .any(|artifact| artifact.kind.contains("requirement_tier=core")));
    }
}
