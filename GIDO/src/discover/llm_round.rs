use crate::discover::index::SpecIndex;
use crate::discover::report::{IssueSource, ReportIssue, Verdict};
use crate::discover::template::DiscoverTemplate;
use crate::llm::LlmClient;

pub struct LlmRoundConfig {
    pub rounds: usize,
}

impl Default for LlmRoundConfig {
    fn default() -> Self {
        Self { rounds: 1 }
    }
}

pub fn run_llm_rounds(
    client: &LlmClient,
    index: &SpecIndex,
    templates: &[DiscoverTemplate],
    prior: &[ReportIssue],
    config: &LlmRoundConfig,
) -> Result<Vec<ReportIssue>, String> {
    let mut all_issues = Vec::new();
    let mut prior_summary = format_prior(prior);

    for round in 0..config.rounds {
        let prompt = build_prompt(index, templates, &prior_summary, round);
        let response = client
            .send_message(&prompt)
            .map_err(|e| format!("LLM call failed: {}", e))?;

        let new_issues = parse_llm_response(&response);
        if new_issues.is_empty() {
            break; // empty round — terminate early
        }
        prior_summary = format!(
            "{}\n\nRound {} findings:\n{}",
            prior_summary,
            round + 1,
            new_issues
                .iter()
                .map(|i| format!("- {}: {}", i.kind_label, i.detail))
                .collect::<Vec<_>>()
                .join("\n")
        );
        all_issues.extend(new_issues);
    }

    Ok(all_issues)
}

fn format_prior(prior: &[ReportIssue]) -> String {
    if prior.is_empty() {
        return "사전 탐지 결과: 없음".into();
    }
    // Cap at 10 most recent to avoid bloating the prompt
    let shown: Vec<String> = prior
        .iter()
        .take(10)
        .map(|i| format!("- [{}:{}] {}", i.source.as_str(), i.kind_label, i.detail))
        .collect();
    let more = if prior.len() > 10 {
        format!("\n... 외 {}개", prior.len() - 10)
    } else {
        String::new()
    };
    format!("이전 발견 결과 (상위 10개):\n{}{}", shown.join("\n"), more)
}

fn build_prompt(
    index: &SpecIndex,
    templates: &[DiscoverTemplate],
    prior_summary: &str,
    round: usize,
) -> String {
    // Compact summary to stay within proxy token limits:
    // - req_ids: first 10 only (representative sample)
    // - defined_keys: key names only (no values, avoid PII in transit per G-SER-DISC-001)
    let spec_summaries: Vec<String> = index
        .entries
        .iter()
        .map(|e| {
            let req_sample: Vec<String> = e
                .req_ids
                .iter()
                .take(10)
                .map(|id| {
                    let line = e.req_id_lines.get(id).and_then(|lines| lines.first());
                    format_line_ref(id, line.copied())
                })
                .collect();
            let more = if e.req_ids.len() > 10 {
                format!(" ... (+{}개)", e.req_ids.len() - 10)
            } else {
                String::new()
            };
            let mut key_names: Vec<String> = e
                .defined_keys
                .keys()
                .map(|key| format_line_ref(key, e.defined_key_lines.get(key).copied()))
                .collect();
            key_names.sort();
            let mut dependencies: Vec<String> = e
                .referenced_specs
                .iter()
                .map(|spec| format_line_ref(spec, e.referenced_spec_lines.get(spec).copied()))
                .collect();
            dependencies.sort();
            format!(
                "스펙: {} (tier: {})\n  IDs({}개): {}{}\n  정의 키: {}\n  의존 스펙: {}",
                e.spec_id,
                e.tier.as_deref().unwrap_or("unknown"),
                e.req_ids.len(),
                req_sample.join(", "),
                more,
                if key_names.is_empty() {
                    "없음".into()
                } else {
                    key_names.join(", ")
                },
                if dependencies.is_empty() {
                    "없음".into()
                } else {
                    dependencies.join(", ")
                },
            )
        })
        .collect();

    let template_descriptions: Vec<String> = templates
        .iter()
        .map(|t| {
            format!(
                "템플릿: {}\n  패턴: {}\n  탐지 절차:\n{}",
                t.name,
                t.pattern,
                t.evidence_flow
                    .lines()
                    .map(|l| format!("    {}", l))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        })
        .collect();

    format!(
        r#"[AI 생성 — GIDO spec-cross-discovery, round {}]

당신은 스펙 교차 이슈를 발견하는 분석가입니다.
아래 스펙들과 탐지 템플릿을 분석하여 이전에 발견되지 않은 새로운 교차 이슈를 찾으세요.

## 분석 대상 스펙
{}

## 탐지 템플릿
{}

## 이전 발견 결과 (이미 발견된 것은 제외)
{}

## 출력 형식 (각 이슈를 아래 형식으로 출력)
ISSUE: <이슈 종류>
SPECS: <관련 스펙 spec_id, 쉼표 구분>
DETAIL: <구체적 증거 — 어떤 값/ID가 어느 스펙에서 충돌하는지, 반드시 requirements.md:<line> 형식의 관련 라인 포함>
---

이전에 발견된 이슈와 중복되는 이슈는 출력하지 마세요.
새로운 이슈가 없으면 "NO_NEW_ISSUES"만 출력하세요.
"#,
        round + 1,
        spec_summaries.join("\n\n"),
        template_descriptions.join("\n\n"),
        prior_summary,
    )
}

fn format_line_ref(label: &str, line: Option<usize>) -> String {
    match line {
        Some(line) => format!("{label}@requirements.md:{line}"),
        None => label.to_string(),
    }
}

fn parse_llm_response(response: &str) -> Vec<ReportIssue> {
    if response.trim() == "NO_NEW_ISSUES" || response.trim().is_empty() {
        return Vec::new();
    }

    let mut issues = Vec::new();
    let blocks: Vec<&str> = response.split("---").collect();

    for block in blocks {
        let kind_label = extract_field(block, "ISSUE").unwrap_or_default();
        let specs_raw = extract_field(block, "SPECS").unwrap_or_default();
        let detail = extract_field(block, "DETAIL").unwrap_or_default();

        if kind_label.is_empty() || detail.is_empty() {
            continue;
        }

        let affected_specs = specs_raw
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        issues.push(ReportIssue {
            source: IssueSource::Llm,
            kind_label,
            affected_specs,
            detail,
            verdict: Verdict::Confirmed,
        });
    }

    issues
}

fn extract_field(block: &str, key: &str) -> Option<String> {
    for line in block.lines() {
        if let Some(rest) = line.strip_prefix(&format!("{}:", key)) {
            let val = rest.trim().to_string();
            if !val.is_empty() {
                return Some(val);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_llm_response_no_new_issues() {
        let issues = parse_llm_response("NO_NEW_ISSUES");
        assert!(issues.is_empty());
    }

    #[test]
    fn test_parse_llm_response_single_issue() {
        let response = "ISSUE: conflicting-source-of-truth\nSPECS: spec_a, spec_b\nDETAIL: DATABASE_URL conflicts between specs\n---";
        let issues = parse_llm_response(response);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].kind_label, "conflicting-source-of-truth");
        assert!(issues[0].detail.contains("DATABASE_URL"));
        assert_eq!(issues[0].source, IssueSource::Llm);
    }

    #[test]
    fn test_parse_llm_response_empty_is_empty() {
        let issues = parse_llm_response("");
        assert!(issues.is_empty());
    }

    #[test]
    fn test_build_prompt_contains_prior() {
        let index = crate::discover::index::SpecIndex { entries: vec![] };
        let prompt = build_prompt(&index, &[], "prior findings here", 0);
        assert!(prompt.contains("prior findings here"));
    }

    #[test]
    fn test_build_prompt_contains_ai_notice() {
        let index = crate::discover::index::SpecIndex { entries: vec![] };
        let prompt = build_prompt(&index, &[], "", 0);
        assert!(prompt.contains("AI 생성"));
    }

    #[test]
    fn test_build_prompt_includes_line_evidence_refs() {
        let index = crate::discover::index::SpecIndex::build(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/discover/duplicate_id"),
        )
        .unwrap();

        let prompt = build_prompt(&index, &[], "", 0);

        assert!(prompt.contains("G-SFR-AUTH-001@requirements.md:15"));
        assert!(prompt.contains("requirements.md:<line>"));
    }

    #[test]
    fn test_format_prior_preserves_source_and_kind_label() {
        let prior = vec![ReportIssue {
            source: IssueSource::Llm,
            kind_label: "tier-inconsistency".into(),
            affected_specs: vec!["spec_a".into(), "spec_b".into()],
            detail: "spec_a MVP depends on spec_b RFP at requirements.md:13".into(),
            verdict: Verdict::Confirmed,
        }];

        let summary = format_prior(&prior);

        assert!(summary.contains("이전 발견 결과"));
        assert!(summary.contains("[llm:tier-inconsistency]"));
        assert!(summary.contains("spec_a MVP depends on spec_b RFP"));
    }
}
