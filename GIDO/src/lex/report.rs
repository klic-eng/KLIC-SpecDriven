use crate::lex::types::{LexFindingKind, LexVerificationReport};

pub fn format_report(report: &LexVerificationReport) -> String {
    let mut lines = vec![format!("summary: {}", report.summary)];

    lines.extend(report.findings.iter().map(|finding| {
        format!(
            "[{}] {}",
            finding_kind_label(&finding.kind),
            finding.message
        )
    }));

    lines.join("\n")
}

fn finding_kind_label(kind: &LexFindingKind) -> &'static str {
    match kind {
        LexFindingKind::MissingArtifact => "missing_artifact",
        LexFindingKind::MissingTest => "missing_test",
        LexFindingKind::ConstraintViolation => "constraint_violation",
        LexFindingKind::MissingPublicFunction => "missing_public_function",
        LexFindingKind::PublicOvershoot => "public_overshoot",
        LexFindingKind::ParseError => "parse_error",
    }
}
