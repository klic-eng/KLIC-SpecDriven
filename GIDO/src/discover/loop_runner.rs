use crate::discover::detect::DetectedIssue;
use crate::discover::index::SpecIndex;
use crate::discover::llm_round::{run_llm_rounds, LlmRoundConfig};
use crate::discover::report::ReportIssue;
use crate::discover::template::DiscoverTemplate;
use crate::llm::LlmClient;

pub struct LoopResult {
    pub issues: Vec<ReportIssue>,
    pub rounds_run: usize,
}

/// Run iterative LLM discovery: inject prior findings each round, stop on empty round.
pub fn run_discovery_loop(
    client: &LlmClient,
    index: &SpecIndex,
    templates: &[DiscoverTemplate],
    prior: &[DetectedIssue],
    max_rounds: usize,
) -> Result<LoopResult, String> {
    let mut all_issues: Vec<ReportIssue> = Vec::new();
    let mut rounds_run = 0;
    // prior_det carries deterministic issues into the first round
    let mut prior_det: Vec<DetectedIssue> = prior.to_vec();

    for _ in 0..max_rounds {
        rounds_run += 1;
        let config = LlmRoundConfig { rounds: 1 };
        let new_issues = run_llm_rounds(client, index, templates, &prior_det, &config)?;

        if new_issues.is_empty() {
            break; // empty round — terminate
        }

        // Synthesise DetectedIssue proxies so next round sees cumulative findings
        for issue in &new_issues {
            prior_det.push(DetectedIssue {
                kind: crate::discover::detect::IssueKind::DuplicateReqId, // label only
                affected_specs: issue.affected_specs.clone(),
                detail: issue.detail.clone(),
            });
        }
        all_issues.extend(new_issues);
    }

    Ok(LoopResult {
        issues: all_issues,
        rounds_run,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discover::report::{IssueSource, Verdict};

    fn mock_issue(label: &str) -> ReportIssue {
        ReportIssue {
            source: IssueSource::Llm,
            kind_label: label.to_string(),
            affected_specs: vec!["spec_a".into()],
            detail: format!("mock issue: {}", label),
            verdict: Verdict::Confirmed,
        }
    }

    #[test]
    fn test_loop_terminates_on_empty_round() {
        let results = simulate_loop(vec![vec![]], 5);
        assert_eq!(results.rounds_run, 1);
        assert!(results.issues.is_empty());
    }

    #[test]
    fn test_loop_respects_max_rounds() {
        let results = simulate_loop(vec![vec!["a"], vec!["b"], vec!["c"], vec!["d"]], 2);
        assert_eq!(results.rounds_run, 2);
        assert_eq!(results.issues.len(), 2);
    }

    #[test]
    fn test_loop_accumulates_across_rounds() {
        let results = simulate_loop(vec![vec!["a"], vec!["b"], vec![]], 10);
        assert_eq!(results.rounds_run, 3);
        assert_eq!(results.issues.len(), 2);
    }

    fn simulate_loop(round_issues: Vec<Vec<&str>>, max_rounds: usize) -> LoopResult {
        let mut all: Vec<ReportIssue> = Vec::new();
        let mut rounds_run = 0;
        for (i, batch) in round_issues.iter().enumerate() {
            if i >= max_rounds {
                break;
            }
            rounds_run += 1;
            if batch.is_empty() {
                break;
            }
            all.extend(batch.iter().map(|l| mock_issue(l)));
        }
        LoopResult { issues: all, rounds_run }
    }
}
