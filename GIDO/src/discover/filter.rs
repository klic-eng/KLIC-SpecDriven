use crate::discover::report::{IssueSource, ReportIssue, Verdict};
use crate::sponte::veritas_spec::{evaluate_discovery_evidence, DiscoveryEvidenceVerdict};

/// Adversarial veritas filter.
/// - Deterministic issues: always confirmed (already certain).
/// - LLM issues: confirmed only through `sponte::veritas_spec` evidence gating.
pub fn apply_veritas_filter(issues: Vec<ReportIssue>) -> Vec<ReportIssue> {
    issues
        .into_iter()
        .map(|mut issue| {
            if issue.source == IssueSource::Deterministic {
                // deterministic findings bypass filter — already certain
                issue
            } else {
                match evaluate_discovery_evidence(
                    &issue.kind_label,
                    &issue.affected_specs,
                    &issue.detail,
                ) {
                    DiscoveryEvidenceVerdict::Confirmed => {}
                    DiscoveryEvidenceVerdict::Discarded(reason) => {
                        issue.verdict = Verdict::Discarded(reason);
                    }
                }
                issue
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discover::report::{IssueSource, Verdict};

    fn issue(detail: &str, specs: Vec<&str>) -> ReportIssue {
        ReportIssue {
            source: IssueSource::Llm,
            kind_label: "test-kind".into(),
            affected_specs: specs.into_iter().map(String::from).collect(),
            detail: detail.into(),
            verdict: Verdict::Confirmed,
        }
    }

    #[test]
    fn test_sufficient_evidence_confirmed() {
        let issues = vec![issue(
            "G-SFR-AUTH-001 defined in spec_a and spec_b at spec_a/requirements.md:15",
            vec!["spec_a", "spec_b"],
        )];
        let filtered = apply_veritas_filter(issues);
        assert_eq!(filtered[0].verdict, Verdict::Confirmed);
    }

    #[test]
    fn test_vague_detail_discarded() {
        let issues = vec![issue("maybe issue", vec!["spec_a"])];
        let filtered = apply_veritas_filter(issues);
        assert!(matches!(filtered[0].verdict, Verdict::Discarded(_)));
    }

    #[test]
    fn test_no_specs_discarded() {
        let issues = vec![issue(
            "very detailed evidence string here clearly at spec_a/requirements.md:15",
            vec![],
        )];
        let filtered = apply_veritas_filter(issues);
        assert!(matches!(filtered[0].verdict, Verdict::Discarded(_)));
    }

    #[test]
    fn test_deterministic_issues_always_confirmed() {
        let mut det_issue = issue("short", vec!["spec_a"]);
        det_issue.source = IssueSource::Deterministic;
        let filtered = apply_veritas_filter(vec![det_issue]);
        assert_eq!(filtered[0].verdict, Verdict::Confirmed);
    }
}
