use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;

static REQUIREMENT_ID_RE: OnceLock<Regex> = OnceLock::new();

pub fn requirement_id_regex() -> &'static Regex {
    REQUIREMENT_ID_RE.get_or_init(|| Regex::new(r"\bG-(?:[A-Z0-9]+-)+\d{3,}\b").unwrap())
}

pub fn extract_first_requirement_id(text: &str) -> Option<String> {
    requirement_id_regex()
        .find(text)
        .map(|m| m.as_str().to_string())
}

pub fn extract_requirement_ids_from_spec(content: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut seen = HashSet::new();

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        let is_requirement_context = line.contains("**[")
            || line.contains("id:")
            || line.starts_with("|")
            || line.starts_with("### ")
            || line.contains("🟢")
            || line.contains("🔵")
            || line.contains("🟡")
            || line.contains("🔴")
            || line.contains("✅");

        if !is_requirement_context {
            continue;
        }

        for m in requirement_id_regex().find_iter(line) {
            let id = m.as_str().to_string();
            if seen.insert(id.clone()) {
                ids.push(id);
            }
        }
    }

    ids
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
}
