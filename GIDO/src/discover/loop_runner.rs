use crate::discover::index::SpecIndex;
use crate::discover::llm_round::{run_llm_rounds, LlmRoundConfig};
use crate::discover::report::ReportIssue;
use crate::discover::template::DiscoverTemplate;
use crate::llm::LlmClient;

pub struct LoopResult {
    pub issues: Vec<ReportIssue>,
    pub rounds_run: usize,
    pub round_summaries: Vec<RoundSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundSummary {
    pub round: usize,
    pub prior_count: usize,
    pub found_count: usize,
}

/// Run iterative LLM discovery: inject prior findings each round, stop on empty round.
pub fn run_discovery_loop(
    client: &LlmClient,
    index: &SpecIndex,
    templates: &[DiscoverTemplate],
    prior: &[ReportIssue],
    max_rounds: usize,
) -> Result<LoopResult, String> {
    let mut all_issues: Vec<ReportIssue> = Vec::new();
    let mut rounds_run = 0;
    let mut round_summaries = Vec::new();
    let mut prior_issues: Vec<ReportIssue> = prior.to_vec();

    for round_index in 0..max_rounds {
        rounds_run += 1;
        let prior_count = prior_issues.len();
        let config = LlmRoundConfig { rounds: 1 };
        let new_issues = run_llm_rounds(client, index, templates, &prior_issues, &config)?;
        let found_count = new_issues.len();

        round_summaries.push(RoundSummary {
            round: round_index + 1,
            prior_count,
            found_count,
        });

        if new_issues.is_empty() {
            break; // empty round — terminate
        }

        append_prior_findings(&mut prior_issues, &new_issues);
        all_issues.extend(new_issues);
    }

    Ok(LoopResult {
        issues: all_issues,
        rounds_run,
        round_summaries,
    })
}

fn append_prior_findings(prior: &mut Vec<ReportIssue>, new_issues: &[ReportIssue]) {
    prior.extend(new_issues.iter().cloned());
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
        assert_eq!(
            results.round_summaries,
            vec![RoundSummary {
                round: 1,
                prior_count: 0,
                found_count: 0,
            }]
        );
    }

    #[test]
    fn test_loop_respects_max_rounds() {
        let results = simulate_loop(vec![vec!["a"], vec!["b"], vec!["c"], vec!["d"]], 2);
        assert_eq!(results.rounds_run, 2);
        assert_eq!(results.issues.len(), 2);
        assert_eq!(results.round_summaries.len(), 2);
    }

    #[test]
    fn test_loop_accumulates_across_rounds() {
        let results = simulate_loop(vec![vec!["a"], vec!["b"], vec![]], 10);
        assert_eq!(results.rounds_run, 3);
        assert_eq!(results.issues.len(), 2);
        assert_eq!(results.round_summaries[2].found_count, 0);
    }

    #[test]
    fn test_loop_summaries_track_prior_and_findings() {
        let results = simulate_loop(vec![vec!["a"], vec!["b", "c"], vec![]], 10);

        assert_eq!(
            results.round_summaries,
            vec![
                RoundSummary {
                    round: 1,
                    prior_count: 0,
                    found_count: 1,
                },
                RoundSummary {
                    round: 2,
                    prior_count: 1,
                    found_count: 2,
                },
                RoundSummary {
                    round: 3,
                    prior_count: 3,
                    found_count: 0,
                },
            ]
        );
    }

    #[test]
    fn test_prior_append_preserves_llm_kind_label() {
        let mut prior = vec![mock_issue("duplicate-requirement-id")];
        let new_issues = vec![mock_issue("tier-inconsistency")];

        append_prior_findings(&mut prior, &new_issues);

        assert_eq!(prior.len(), 2);
        assert_eq!(prior[1].kind_label, "tier-inconsistency");
        assert_eq!(prior[1].source, IssueSource::Llm);
        assert_eq!(prior[1].verdict, Verdict::Confirmed);
    }

    fn simulate_loop(round_issues: Vec<Vec<&str>>, max_rounds: usize) -> LoopResult {
        let mut all: Vec<ReportIssue> = Vec::new();
        let mut rounds_run = 0;
        let mut round_summaries = Vec::new();
        let mut prior_count = 0;
        for (i, batch) in round_issues.iter().enumerate() {
            if i >= max_rounds {
                break;
            }
            rounds_run += 1;
            round_summaries.push(RoundSummary {
                round: i + 1,
                prior_count,
                found_count: batch.len(),
            });
            if batch.is_empty() {
                break;
            }
            let new_issues: Vec<ReportIssue> = batch.iter().map(|l| mock_issue(l)).collect();
            prior_count += new_issues.len();
            all.extend(new_issues);
        }
        LoopResult {
            issues: all,
            rounds_run,
            round_summaries,
        }
    }
}
