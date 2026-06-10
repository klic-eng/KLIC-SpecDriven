use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;

const REQUIREMENT_ID_PATTERN: &str = r"\bG-(?:[A-Z0-9]+-)+\d{3,}\b";
static REQUIREMENT_ID_RE: OnceLock<Result<Regex, regex::Error>> = OnceLock::new();

fn compile_requirement_id_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

pub fn requirement_id_regex() -> Result<&'static Regex, String> {
    REQUIREMENT_ID_RE
        .get_or_init(|| compile_requirement_id_regex(REQUIREMENT_ID_PATTERN))
        .as_ref()
        .map_err(|err| format!("invalid requirement ID regex: {err}"))
}

pub fn extract_first_requirement_id(text: &str) -> Option<String> {
    let regex = requirement_id_regex().ok()?;

    regex.find(text).map(|m| m.as_str().to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequirementIdOccurrence {
    pub id: String,
    pub line: usize,
}

pub fn extract_requirement_ids_from_spec(content: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut seen = HashSet::new();

    for occurrence in extract_requirement_id_occurrences_from_spec(content) {
        if seen.insert(occurrence.id.clone()) {
            ids.push(occurrence.id);
        }
    }

    ids
}

pub fn extract_requirement_id_occurrences_from_spec(content: &str) -> Vec<RequirementIdOccurrence> {
    let mut occurrences = Vec::new();
    let Ok(regex) = requirement_id_regex() else {
        return occurrences;
    };

    for (line_idx, raw_line) in content.lines().enumerate() {
        let line = raw_line.trim();
        if !is_requirement_context_line(line) {
            continue;
        }

        for m in regex.find_iter(line) {
            occurrences.push(RequirementIdOccurrence {
                id: m.as_str().to_string(),
                line: line_idx + 1,
            });
        }
    }

    occurrences
}

fn is_requirement_context_line(line: &str) -> bool {
    !line.is_empty()
        && (line.contains("**[")
            || line.contains("id:")
            || line.starts_with('|')
            || line.starts_with("### ")
            || line.contains("🟢")
            || line.contains("🔵")
            || line.contains("🟡")
            || line.contains("🔴")
            || line.contains("✅"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_multi_segment_ids_from_spec_context_lines() {
        let content = r#"
🟢 **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 로그인하면 시스템은 MUST 세션을 생성한다.

✅ **[G-COR-CONST-001]** MVP
시스템은 MUST K-TDD-001을 준수한다.

| G-SER-SEC-010 | 🟡 Product | SHOULD |

{ id: G-DAR-USER-002, tier: MVP, priority: MUST, status: pending, desc: "..." }
"#;

        assert_eq!(
            extract_requirement_ids_from_spec(content),
            vec![
                "G-SFR-AUTH-001".to_string(),
                "G-COR-CONST-001".to_string(),
                "G-SER-SEC-010".to_string(),
                "G-DAR-USER-002".to_string(),
            ]
        );
    }

    #[test]
    fn extracts_requirement_id_occurrence_lines() {
        let content = r#"
intro G-SFR-IGNORED-001
🟢 **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 로그인하면 시스템은 MUST 세션을 생성한다.
| G-SER-SEC-010 | 🟡 Product | SHOULD |
"#;

        assert_eq!(
            extract_requirement_id_occurrences_from_spec(content),
            vec![
                RequirementIdOccurrence {
                    id: "G-SFR-AUTH-001".to_string(),
                    line: 3,
                },
                RequirementIdOccurrence {
                    id: "G-SER-SEC-010".to_string(),
                    line: 5,
                },
            ]
        );
    }

    #[test]
    fn compile_requirement_id_regex_reports_invalid_patterns() {
        let err = compile_requirement_id_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }
}
