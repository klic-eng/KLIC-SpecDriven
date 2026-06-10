use crate::discover::index::SpecIndex;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq)]
pub enum IssueKind {
    DuplicateReqId,
    ConflictingSource,
    TierInconsistency,
    DeadlineMismatch,
}

#[derive(Debug, Clone)]
pub struct DetectedIssue {
    pub kind: IssueKind,
    pub affected_specs: Vec<String>,
    pub detail: String,
}

#[derive(Debug, Clone, Copy)]
struct LocatedValue<'a> {
    value: &'a str,
    path: &'a str,
    line: Option<usize>,
}

pub fn detect_deterministic(index: &SpecIndex) -> Vec<DetectedIssue> {
    let mut issues = Vec::new();
    issues.extend(detect_duplicate_ids(index));
    issues.extend(detect_conflicting_sources(index));
    issues.extend(detect_tier_inconsistencies(index));
    issues.extend(detect_deadline_mismatches(index));
    issues
}

fn detect_duplicate_ids(index: &SpecIndex) -> Vec<DetectedIssue> {
    // Map req_id → list of spec paths that define it
    let mut id_to_specs: HashMap<&str, Vec<(&str, Option<usize>)>> = HashMap::new();
    for entry in &index.entries {
        for id in &entry.req_ids {
            if is_reusable_governance_requirement_id(id) {
                continue;
            }
            let line = entry
                .req_id_lines
                .get(id)
                .and_then(|lines| lines.first())
                .copied();
            id_to_specs
                .entry(id.as_str())
                .or_default()
                .push((entry.path.as_str(), line));
        }
    }

    id_to_specs
        .into_iter()
        .filter(|(_, specs)| specs.len() > 1)
        .map(|(id, specs)| DetectedIssue {
            kind: IssueKind::DuplicateReqId,
            affected_specs: specs.iter().map(|(path, _)| path.to_string()).collect(),
            detail: format!(
                "Requirement ID '{}' is defined in {} specs: {}",
                id,
                specs.len(),
                format_locations(&specs)
            ),
        })
        .collect()
}

fn is_reusable_governance_requirement_id(id: &str) -> bool {
    id.starts_with("G-COR-CONST-")
}

fn detect_conflicting_sources(index: &SpecIndex) -> Vec<DetectedIssue> {
    // Map key → Vec<(value, spec_path)>
    let mut key_to_values: HashMap<&str, Vec<LocatedValue<'_>>> = HashMap::new();
    for entry in &index.entries {
        for (k, v) in &entry.defined_keys {
            let line = entry.defined_key_lines.get(k).copied();
            key_to_values
                .entry(k.as_str())
                .or_default()
                .push(LocatedValue {
                    value: v.as_str(),
                    path: entry.path.as_str(),
                    line,
                });
        }
    }

    key_to_values
        .into_iter()
        .filter(|(_, vals)| {
            // conflict = same key, different values across specs
            let first = vals[0].value;
            vals.len() > 1 && vals.iter().any(|located| located.value != first)
        })
        .map(|(key, vals)| {
            let specs: Vec<String> = vals
                .iter()
                .map(|located| located.path.to_string())
                .collect();
            let value_summary: Vec<String> = vals
                .iter()
                .map(|located| {
                    format!(
                        "{} @ {}",
                        located.value,
                        format_location(located.path, located.line)
                    )
                })
                .collect();
            DetectedIssue {
                kind: IssueKind::ConflictingSource,
                affected_specs: specs,
                detail: format!(
                    "Key '{}' has conflicting values: {}",
                    key,
                    value_summary.join(" vs ")
                ),
            }
        })
        .collect()
}

fn detect_tier_inconsistencies(index: &SpecIndex) -> Vec<DetectedIssue> {
    let by_spec_id: HashMap<&str, _> = index
        .entries
        .iter()
        .map(|entry| (entry.spec_id.as_str(), entry))
        .collect();
    let mut issues = Vec::new();

    for entry in &index.entries {
        let Some(source_rank) = entry.tier.as_deref().and_then(tier_rank) else {
            continue;
        };

        for referenced in &entry.referenced_specs {
            let Some(target) = by_spec_id.get(referenced.as_str()) else {
                continue;
            };
            let Some(target_rank) = target.tier.as_deref().and_then(tier_rank) else {
                continue;
            };

            if source_rank < target_rank {
                let dependency_line = entry.referenced_spec_lines.get(referenced).copied();
                issues.push(DetectedIssue {
                    kind: IssueKind::TierInconsistency,
                    affected_specs: vec![entry.path.clone(), target.path.clone()],
                    detail: format!(
                        "Spec '{}' ({}) depends on '{}' ({}) at {}, which is a later tier",
                        entry.spec_id,
                        entry.tier.as_deref().unwrap_or("unknown"),
                        target.spec_id,
                        target.tier.as_deref().unwrap_or("unknown"),
                        format_location(&entry.path, dependency_line)
                    ),
                });
            }
        }
    }

    issues
}

fn detect_deadline_mismatches(index: &SpecIndex) -> Vec<DetectedIssue> {
    let mut key_to_values: HashMap<&str, Vec<LocatedValue<'_>>> = HashMap::new();
    for entry in &index.entries {
        for (key, value) in &entry.schedule_values {
            let line = entry.schedule_value_lines.get(key).copied();
            key_to_values
                .entry(key.as_str())
                .or_default()
                .push(LocatedValue {
                    value: value.as_str(),
                    path: entry.path.as_str(),
                    line,
                });
        }
    }

    key_to_values
        .into_iter()
        .filter(|(_, vals)| {
            let unique_values: HashSet<&str> = vals.iter().map(|located| located.value).collect();
            vals.len() > 1 && unique_values.len() > 1
        })
        .map(|(key, vals)| {
            let specs: Vec<String> = vals
                .iter()
                .map(|located| located.path.to_string())
                .collect();
            let value_summary: Vec<String> = vals
                .iter()
                .map(|located| {
                    format!(
                        "{} @ {}",
                        located.value,
                        format_location(located.path, located.line)
                    )
                })
                .collect();
            DetectedIssue {
                kind: IssueKind::DeadlineMismatch,
                affected_specs: specs,
                detail: format!(
                    "Schedule key '{}' has conflicting dates: {}",
                    key,
                    value_summary.join(" vs ")
                ),
            }
        })
        .collect()
}

fn format_locations(locations: &[(&str, Option<usize>)]) -> String {
    locations
        .iter()
        .map(|(path, line)| format_location(path, *line))
        .collect::<Vec<_>>()
        .join(", ")
}

fn format_location(path: &str, line: Option<usize>) -> String {
    match line {
        Some(line) => format!("{path}:{line}"),
        None => path.to_string(),
    }
}

fn tier_rank(tier: &str) -> Option<u8> {
    match tier.to_ascii_lowercase().as_str() {
        "mvp" => Some(0),
        "core" => Some(1),
        "product" => Some(2),
        "rfp" => Some(3),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discover::index::SpecIndex;
    use std::path::PathBuf;

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/discover")
            .join(name)
    }

    #[test]
    fn test_detects_duplicate_req_id() {
        let idx = SpecIndex::build(&fixture("duplicate_id")).unwrap();
        let issues = detect_deterministic(&idx);
        let dup = issues.iter().find(|i| i.kind == IssueKind::DuplicateReqId);
        assert!(dup.is_some(), "should detect duplicate G-SFR-AUTH-001");
        assert!(
            dup.unwrap().detail.contains("G-SFR-AUTH-001"),
            "detail should mention the ID"
        );
        assert!(
            dup.unwrap().detail.contains("requirements.md:15"),
            "detail should include line references: {}",
            dup.unwrap().detail
        );
    }

    #[test]
    fn test_ignores_reusable_governance_req_ids() {
        let idx = SpecIndex::build(&fixture("governance_reuse")).unwrap();
        let issues = detect_deterministic(&idx);
        assert!(
            !issues.iter().any(|i| i.kind == IssueKind::DuplicateReqId),
            "G-COR-CONST reusable governance IDs should not be duplicate-ID issues: {:?}",
            issues.iter().map(|i| &i.detail).collect::<Vec<_>>()
        );
    }

    #[test]
    fn test_detects_conflicting_source() {
        let idx = SpecIndex::build(&fixture("conflict_source")).unwrap();
        let issues = detect_deterministic(&idx);
        let conflict = issues
            .iter()
            .find(|i| i.kind == IssueKind::ConflictingSource);
        assert!(conflict.is_some(), "should detect DATABASE_URL conflict");
        assert!(
            conflict.unwrap().detail.contains("DATABASE_URL"),
            "detail should mention key name"
        );
        assert!(
            conflict.unwrap().detail.contains("requirements.md:17"),
            "detail should include line references: {}",
            conflict.unwrap().detail
        );
    }

    #[test]
    fn test_no_issues_on_clean_specs() {
        let idx = SpecIndex::build(&fixture("duplicate_id/spec_c")).unwrap();
        let issues = detect_deterministic(&idx);
        assert!(
            issues.is_empty(),
            "single spec should have no cross-spec issues, got: {:?}",
            issues.iter().map(|i| &i.detail).collect::<Vec<_>>()
        );
    }

    #[test]
    fn test_detects_tier_inconsistency() {
        let idx = SpecIndex::build(&fixture("tier_inconsistency")).unwrap();
        let issues = detect_deterministic(&idx);
        let tier_issue = issues
            .iter()
            .find(|i| i.kind == IssueKind::TierInconsistency);
        assert!(
            tier_issue.is_some(),
            "should detect MVP dependency on RFP spec"
        );
        assert!(
            tier_issue.unwrap().detail.contains("checkout-core")
                && tier_issue.unwrap().detail.contains("future-identity"),
            "detail should mention both specs"
        );
        assert!(
            tier_issue.unwrap().detail.contains("requirements.md:13"),
            "detail should include dependency line reference: {}",
            tier_issue.unwrap().detail
        );
    }

    #[test]
    fn test_detects_deadline_mismatch() {
        let idx = SpecIndex::build(&fixture("deadline_mismatch")).unwrap();
        let issues = detect_deterministic(&idx);
        let deadline_issue = issues
            .iter()
            .find(|i| i.kind == IssueKind::DeadlineMismatch);
        assert!(
            deadline_issue.is_some(),
            "should detect release_m1_deadline conflict"
        );
        assert!(
            deadline_issue
                .unwrap()
                .detail
                .contains("release_m1_deadline"),
            "detail should mention schedule key"
        );
        assert!(
            deadline_issue
                .unwrap()
                .detail
                .contains("requirements.md:13"),
            "detail should include line references: {}",
            deadline_issue.unwrap().detail
        );
    }
}
