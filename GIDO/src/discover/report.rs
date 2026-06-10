use crate::discover::detect::{DetectedIssue, IssueKind};
use regex::Regex;
use std::sync::OnceLock;

pub const AI_NOTICE: &str = "AI 생성 — K-LAW_004";
const LINE_EVIDENCE_PATTERN: &str =
    r"(?:[^\s,]+/)?(?:requirements|design|tasks|acceptance)\.md:\d+\b";

fn compile_report_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

#[derive(Debug, Clone)]
pub struct DiscoverReport {
    pub issues: Vec<ReportIssue>,
    pub round_count: usize,
}

#[derive(Debug, Clone)]
pub struct ReportIssue {
    pub source: IssueSource,
    pub kind_label: String,
    pub affected_specs: Vec<String>,
    pub detail: String,
    pub verdict: Verdict,
}

impl ReportIssue {
    pub fn line_evidence(&self) -> Vec<String> {
        static LINE_EVIDENCE_RE: OnceLock<Result<Regex, regex::Error>> = OnceLock::new();
        let Ok(re) = LINE_EVIDENCE_RE
            .get_or_init(|| compile_report_regex(LINE_EVIDENCE_PATTERN))
            .as_ref()
        else {
            return Vec::new();
        };

        let mut lines = Vec::new();
        for matched in re.find_iter(&self.detail) {
            let line = matched.as_str().to_string();
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
        lines
    }

    pub fn to_json_value(&self) -> serde_json::Value {
        serde_json::json!({
            "ai_generated": true,
            "ai_notice": AI_NOTICE,
            "template": self.kind_label,
            "kind": self.kind_label,
            "specs": self.affected_specs,
            "line_evidence": self.line_evidence(),
            "detail": self.detail,
            "source": self.source.as_str(),
            "verdict": self.verdict.status(),
            "discarded_reason": self.verdict.discarded_reason(),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum IssueSource {
    Deterministic,
    Llm,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Confirmed,
    Discarded(String),
}

impl IssueSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            IssueSource::Deterministic => "deterministic",
            IssueSource::Llm => "llm",
        }
    }

    fn label_ko(&self) -> &'static str {
        match self {
            IssueSource::Deterministic => "결정적 탐지",
            IssueSource::Llm => "LLM 발견",
        }
    }
}

impl Verdict {
    pub fn status(&self) -> &'static str {
        match self {
            Verdict::Confirmed => "confirmed",
            Verdict::Discarded(_) => "discarded",
        }
    }

    pub fn discarded_reason(&self) -> Option<&str> {
        match self {
            Verdict::Confirmed => None,
            Verdict::Discarded(reason) => Some(reason),
        }
    }
}

impl DiscoverReport {
    pub fn from_deterministic(issues: Vec<DetectedIssue>) -> Self {
        let report_issues = issues
            .into_iter()
            .map(|i| ReportIssue {
                kind_label: match i.kind {
                    IssueKind::DuplicateReqId => "duplicate-requirement-id".into(),
                    IssueKind::ConflictingSource => "conflicting-source-of-truth".into(),
                    IssueKind::TierInconsistency => "tier-inconsistency".into(),
                    IssueKind::DeadlineMismatch => "deadline-mismatch".into(),
                },
                affected_specs: i.affected_specs,
                detail: i.detail,
                source: IssueSource::Deterministic,
                verdict: Verdict::Confirmed,
            })
            .collect();
        Self {
            issues: report_issues,
            round_count: 0,
        }
    }

    pub fn render_text(&self) -> String {
        let mut out = String::new();
        out.push_str("# gido analyze discover — 교차 이슈 리포트\n");
        out.push_str(&format!(
            "# [{}] 이 리포트는 GIDO CLI가 자동 생성했습니다.\n\n",
            AI_NOTICE
        ));

        let confirmed: Vec<_> = self
            .issues
            .iter()
            .filter(|i| i.verdict == Verdict::Confirmed)
            .collect();
        let discarded: Vec<_> = self
            .issues
            .iter()
            .filter(|i| matches!(i.verdict, Verdict::Discarded(_)))
            .collect();

        out.push_str(&format!(
            "## 발견된 이슈: {}개 (confirmed) / {}개 (discarded) / 라운드: {}\n\n",
            confirmed.len(),
            discarded.len(),
            self.round_count,
        ));

        for (i, issue) in confirmed.iter().enumerate() {
            out.push_str(&format!(
                "### [{}] {} ({})\n",
                i + 1,
                issue.kind_label,
                issue.source.label_ko()
            ));
            out.push_str(&render_issue_body(issue));
            out.push('\n');
        }

        if !discarded.is_empty() {
            out.push_str("## Discarded 이슈\n");
            for (i, issue) in discarded.iter().enumerate() {
                out.push_str(&format!(
                    "### [D{}] {} ({})\n",
                    i + 1,
                    issue.kind_label,
                    issue.source.label_ko()
                ));
                out.push_str(&render_issue_body(issue));
                if let Some(reason) = issue.verdict.discarded_reason() {
                    out.push_str(&format!("- 제외 사유: {}\n", reason));
                }
                out.push('\n');
            }
        }

        out
    }

    pub fn to_json_values(&self) -> Vec<serde_json::Value> {
        self.issues.iter().map(ReportIssue::to_json_value).collect()
    }
}

fn render_issue_body(issue: &ReportIssue) -> String {
    let lines = issue.line_evidence();
    format!(
        "- 판정: {}\n- 관련 스펙: {}\n- 관련 라인: {}\n- AI 표시: {}\n- 증거: {}\n",
        issue.verdict.status(),
        issue.affected_specs.join(", "),
        if lines.is_empty() {
            "없음".to_string()
        } else {
            lines.join(", ")
        },
        AI_NOTICE,
        issue.detail
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discover::detect::{DetectedIssue, IssueKind};

    fn sample_issue() -> DetectedIssue {
        DetectedIssue {
            kind: IssueKind::DuplicateReqId,
            affected_specs: vec![
                "spec_c/requirements.md".into(),
                "spec_d/requirements.md".into(),
            ],
            detail: "Requirement ID 'G-SFR-AUTH-001' is defined in 2 specs: spec_c/requirements.md:15, spec_d/requirements.md:15".into(),
        }
    }

    #[test]
    fn report_regex_patterns_compile() {
        assert!(compile_report_regex(LINE_EVIDENCE_PATTERN).is_ok());
    }

    #[test]
    fn compile_report_regex_reports_invalid_patterns() {
        let err = compile_report_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn test_report_contains_ai_notice() {
        let report = DiscoverReport::from_deterministic(vec![sample_issue()]);
        let text = report.render_text();
        assert!(text.contains("AI 생성") || text.contains("K-LAW_004"));
    }

    #[test]
    fn test_report_confirmed_count() {
        let report = DiscoverReport::from_deterministic(vec![sample_issue()]);
        let text = report.render_text();
        assert!(text.contains("1개 (confirmed)"));
    }

    #[test]
    fn test_report_issue_detail_present() {
        let report = DiscoverReport::from_deterministic(vec![sample_issue()]);
        let text = report.render_text();
        assert!(text.contains("G-SFR-AUTH-001"));
    }

    #[test]
    fn test_report_issue_contains_per_issue_ai_and_line_evidence() {
        let report = DiscoverReport::from_deterministic(vec![sample_issue()]);
        let text = report.render_text();

        assert!(text.contains("- 판정: confirmed"));
        assert!(text.contains("- AI 표시: AI 생성"));
        assert!(text.contains("- 관련 라인: spec_c/requirements.md:15, spec_d/requirements.md:15"));
    }

    #[test]
    fn test_discarded_issue_contains_full_evidence_fields() {
        let mut report = DiscoverReport::from_deterministic(vec![sample_issue()]);
        report.issues[0].source = IssueSource::Llm;
        report.issues[0].verdict = Verdict::Discarded("관련 라인 증거가 없음".into());

        let text = report.render_text();

        assert!(text.contains("## Discarded 이슈"));
        assert!(text.contains("### [D1] duplicate-requirement-id (LLM 발견)"));
        assert!(text.contains("- 판정: discarded"));
        assert!(text.contains("- 관련 스펙: spec_c/requirements.md, spec_d/requirements.md"));
        assert!(text.contains("- 관련 라인: spec_c/requirements.md:15, spec_d/requirements.md:15"));
        assert!(text.contains("- 증거: Requirement ID 'G-SFR-AUTH-001'"));
        assert!(text.contains("- 제외 사유: 관련 라인 증거가 없음"));
    }

    #[test]
    fn test_line_evidence_extracts_unique_locations() {
        let report = DiscoverReport::from_deterministic(vec![sample_issue()]);

        assert_eq!(
            report.issues[0].line_evidence(),
            vec!["spec_c/requirements.md:15", "spec_d/requirements.md:15"]
        );
    }

    #[test]
    fn test_report_json_contract_contains_issue_level_evidence() {
        let report = DiscoverReport::from_deterministic(vec![sample_issue()]);
        let json = report.to_json_values();
        let issue = json[0].as_object().expect("issue json object");

        assert_eq!(issue["ai_generated"], true);
        assert_eq!(issue["ai_notice"], AI_NOTICE);
        assert_eq!(issue["template"], "duplicate-requirement-id");
        assert_eq!(issue["kind"], "duplicate-requirement-id");
        assert_eq!(issue["source"], "deterministic");
        assert_eq!(issue["verdict"], "confirmed");
        assert!(issue["discarded_reason"].is_null());
        assert_eq!(
            issue["line_evidence"].as_array().unwrap(),
            &vec![
                serde_json::json!("spec_c/requirements.md:15"),
                serde_json::json!("spec_d/requirements.md:15"),
            ]
        );
    }

    #[test]
    fn test_report_json_contract_includes_discard_reason() {
        let mut report = DiscoverReport::from_deterministic(vec![sample_issue()]);
        report.issues[0].source = IssueSource::Llm;
        report.issues[0].verdict = Verdict::Discarded("증거 부족".into());

        let json = report.to_json_values();
        let issue = json[0].as_object().expect("issue json object");

        assert_eq!(issue["source"], "llm");
        assert_eq!(issue["verdict"], "discarded");
        assert_eq!(issue["discarded_reason"], "증거 부족");
    }

    #[test]
    fn test_report_status_strings_are_stable() {
        assert_eq!(IssueSource::Deterministic.as_str(), "deterministic");
        assert_eq!(IssueSource::Llm.as_str(), "llm");
        assert_eq!(Verdict::Confirmed.status(), "confirmed");

        let discarded = Verdict::Discarded("missing evidence".into());
        assert_eq!(discarded.status(), "discarded");
        assert_eq!(discarded.discarded_reason(), Some("missing evidence"));
    }
}
