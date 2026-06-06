use crate::discover::report::{IssueSource, ReportIssue, Verdict};

const MIN_DETAIL_LEN: usize = 30;

/// Adversarial veritas filter.
/// - Deterministic issues: always confirmed (already certain).
/// - LLM issues: confirmed only if evidence is specific (detail ≥ 30 chars AND ≥1 affected spec).
pub fn apply_veritas_filter(issues: Vec<ReportIssue>) -> Vec<ReportIssue> {
    issues
        .into_iter()
        .map(|mut issue| {
            if issue.source == IssueSource::Deterministic {
                // deterministic findings bypass filter — already certain
                issue
            } else if is_evidence_sufficient(&issue) {
                issue
            } else {
                let reason = discard_reason(&issue);
                issue.verdict = Verdict::Discarded(reason);
                issue
            }
        })
        .collect()
}

fn is_evidence_sufficient(issue: &ReportIssue) -> bool {
    !issue.affected_specs.is_empty() && issue.detail.len() >= MIN_DETAIL_LEN
}

fn discard_reason(issue: &ReportIssue) -> String {
    if issue.affected_specs.is_empty() {
        "affected_specs가 비어 있어 증거 불충분".into()
    } else {
        format!(
            "detail이 너무 짧음 ({} chars < {} 최소)",
            issue.detail.len(),
            MIN_DETAIL_LEN
        )
    }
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
            "G-SFR-AUTH-001 defined in spec_a and spec_b with different semantics",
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
        let issues = vec![issue("very detailed evidence string here clearly xyz", vec![])];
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
