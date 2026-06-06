use crate::discover::index::SpecIndex;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum IssueKind {
    DuplicateReqId,
    ConflictingSource,
}

#[derive(Debug, Clone)]
pub struct DetectedIssue {
    pub kind: IssueKind,
    pub affected_specs: Vec<String>,
    pub detail: String,
}

pub fn detect_deterministic(index: &SpecIndex) -> Vec<DetectedIssue> {
    let mut issues = Vec::new();
    issues.extend(detect_duplicate_ids(index));
    issues.extend(detect_conflicting_sources(index));
    issues
}

fn detect_duplicate_ids(index: &SpecIndex) -> Vec<DetectedIssue> {
    // Map req_id → list of spec paths that define it
    let mut id_to_specs: HashMap<&str, Vec<&str>> = HashMap::new();
    for entry in &index.entries {
        for id in &entry.req_ids {
            id_to_specs.entry(id.as_str()).or_default().push(&entry.path);
        }
    }

    id_to_specs
        .into_iter()
        .filter(|(_, specs)| specs.len() > 1)
        .map(|(id, specs)| DetectedIssue {
            kind: IssueKind::DuplicateReqId,
            affected_specs: specs.iter().map(|s| s.to_string()).collect(),
            detail: format!(
                "Requirement ID '{}' is defined in {} specs: {}",
                id,
                specs.len(),
                specs.join(", ")
            ),
        })
        .collect()
}

fn detect_conflicting_sources(index: &SpecIndex) -> Vec<DetectedIssue> {
    // Map key → Vec<(value, spec_path)>
    let mut key_to_values: HashMap<&str, Vec<(&str, &str)>> = HashMap::new();
    for entry in &index.entries {
        for (k, v) in &entry.defined_keys {
            key_to_values
                .entry(k.as_str())
                .or_default()
                .push((v.as_str(), entry.path.as_str()));
        }
    }

    key_to_values
        .into_iter()
        .filter(|(_, vals)| {
            // conflict = same key, different values across specs
            let first = vals[0].0;
            vals.len() > 1 && vals.iter().any(|(v, _)| *v != first)
        })
        .map(|(key, vals)| {
            let specs: Vec<String> = vals.iter().map(|(_, p)| p.to_string()).collect();
            let value_summary: Vec<String> =
                vals.iter().map(|(v, _)| v.to_string()).collect();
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
    }

    #[test]
    fn test_detects_conflicting_source() {
        let idx = SpecIndex::build(&fixture("conflict_source")).unwrap();
        let issues = detect_deterministic(&idx);
        let conflict = issues.iter().find(|i| i.kind == IssueKind::ConflictingSource);
        assert!(conflict.is_some(), "should detect DATABASE_URL conflict");
        assert!(
            conflict.unwrap().detail.contains("DATABASE_URL"),
            "detail should mention key name"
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
}
