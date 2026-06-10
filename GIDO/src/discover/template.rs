use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;

const RULE_ID_PATTERN: &str = r"^K-[A-Z0-9]+(?:[-_][A-Z0-9]+)+$";
const NORMATIVE_KEYWORD_PATTERN: &str =
    r"(?i)\bMUST\b|\bSHALL\b|\bSHOULD\b|\bMAY\b|반드시|해야 한다|금지|절대";

fn compile_template_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Severity {
    Critical,
    High,
    Medium,
}

#[derive(Debug, Clone)]
pub struct DiscoverTemplate {
    pub name: String,
    pub maps_to: String,
    pub severity: Severity,
    pub pattern: String,
    pub evidence_flow: String,
}

pub fn load_templates(dir: &Path) -> Result<Vec<DiscoverTemplate>, String> {
    let mut templates = Vec::new();
    let entries =
        fs::read_dir(dir).map_err(|e| format!("cannot read template dir {:?}: {}", dir, e))?;
    let mut paths: Vec<_> = entries
        .filter_map(|e| e.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();
    paths.sort();

    for path in paths {
        let content =
            fs::read_to_string(&path).map_err(|e| format!("cannot read {:?}: {}", path, e))?;
        templates.push(parse_template(&content).map_err(|e| format!("{}: {}", path.display(), e))?);
    }
    Ok(templates)
}

pub fn parse_template(content: &str) -> Result<DiscoverTemplate, String> {
    // Split on YAML front-matter delimiters ---
    let parts: Vec<&str> = content.splitn(3, "---").collect();
    if parts.len() < 3 {
        return Err("template must have --- front-matter delimiters".into());
    }
    let front = parts[1];
    let body = parts[2];

    let name = extract_yaml_field(front, "name").ok_or("template missing required field: name")?;
    let maps_to =
        extract_yaml_field(front, "maps_to").ok_or("template missing required field: maps_to")?;
    validate_maps_to(&maps_to)?;
    let severity_str =
        extract_yaml_field(front, "severity").ok_or("template missing required field: severity")?;

    let severity = match severity_str.to_uppercase().as_str() {
        "CRITICAL" => Severity::Critical,
        "HIGH" => Severity::High,
        "MEDIUM" => Severity::Medium,
        other => return Err(format!("unknown severity: {}", other)),
    };

    let pattern = extract_section(body, "pattern").ok_or("template missing ## pattern section")?;
    let evidence_flow = extract_section(body, "evidence_flow")
        .ok_or("template missing ## evidence_flow section")?;
    validate_no_norm_redefinition(&pattern)?;
    validate_no_norm_redefinition(&evidence_flow)?;

    Ok(DiscoverTemplate {
        name,
        maps_to,
        severity,
        pattern,
        evidence_flow,
    })
}

fn validate_maps_to(maps_to: &str) -> Result<(), String> {
    static RULE_ID_RE: OnceLock<Result<Regex, regex::Error>> = OnceLock::new();
    let re = RULE_ID_RE.get_or_init(|| compile_template_regex(RULE_ID_PATTERN));
    let re = re
        .as_ref()
        .map_err(|e| format!("rule id regex error: {}", e))?;

    if re.is_match(maps_to.trim()) {
        Ok(())
    } else {
        Err(format!(
            "maps_to must reference a Constitution rule id, got: {}",
            maps_to
        ))
    }
}

fn validate_no_norm_redefinition(section: &str) -> Result<(), String> {
    static NORMATIVE_RE: OnceLock<Result<Regex, regex::Error>> = OnceLock::new();
    let re = NORMATIVE_RE.get_or_init(|| compile_template_regex(NORMATIVE_KEYWORD_PATTERN));
    let re = re
        .as_ref()
        .map_err(|e| format!("normative keyword regex error: {}", e))?;

    if let Some(found) = re.find(section) {
        Err(format!(
            "template body must not redefine norms; use maps_to instead (found '{}')",
            found.as_str()
        ))
    } else {
        Ok(())
    }
}

fn extract_yaml_field(front: &str, key: &str) -> Option<String> {
    for line in front.lines() {
        if let Some(rest) = line.strip_prefix(&format!("{}:", key)) {
            return Some(rest.trim().to_string());
        }
    }
    None
}

fn extract_section(body: &str, section: &str) -> Option<String> {
    let header = format!("## {}", section);
    let mut in_section = false;
    let mut lines = Vec::new();
    for line in body.lines() {
        if line.trim() == header {
            in_section = true;
            continue;
        }
        if in_section {
            if line.starts_with("## ") {
                break;
            }
            lines.push(line);
        }
    }
    if in_section && !lines.join("").trim().is_empty() {
        Some(lines.join("\n").trim().to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_template() -> String {
        r#"---
name: conflicting-source-of-truth
maps_to: K-INV-001
severity: CRITICAL
---
## pattern
동일 설정/데이터/요구사항 ID가 둘 이상의 스펙에 서로 다른 값으로 존재한다.

## evidence_flow
① 모든 스펙에서 요구사항 ID·데이터 정의·tier 추출
② 동일 키가 복수 스펙에 등장하는지 매칭
③ 값/소유자/데드라인 충돌 여부 확인 → 충돌 시 이슈 생성
"#
        .to_string()
    }

    fn template_with_name(name: &str) -> String {
        format!(
            r#"---
name: {name}
maps_to: K-INV-001
severity: HIGH
---
## pattern
교차 이슈 후보를 찾는다.

## evidence_flow
① 관련 스펙을 모은다.
② 증거를 비교한다.
"#
        )
    }

    #[test]
    fn template_regex_patterns_compile() {
        assert!(compile_template_regex(RULE_ID_PATTERN).is_ok());
        assert!(compile_template_regex(NORMATIVE_KEYWORD_PATTERN).is_ok());
    }

    #[test]
    fn compile_template_regex_reports_invalid_patterns() {
        let err = compile_template_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn test_parse_template_name() {
        let t = parse_template(&fixture_template()).unwrap();
        assert_eq!(t.name, "conflicting-source-of-truth");
    }

    #[test]
    fn test_parse_template_maps_to() {
        let t = parse_template(&fixture_template()).unwrap();
        assert_eq!(t.maps_to, "K-INV-001");
    }

    #[test]
    fn test_parse_template_severity_critical() {
        let t = parse_template(&fixture_template()).unwrap();
        assert_eq!(t.severity, Severity::Critical);
    }

    #[test]
    fn test_parse_template_pattern_nonempty() {
        let t = parse_template(&fixture_template()).unwrap();
        assert!(!t.pattern.trim().is_empty());
    }

    #[test]
    fn test_parse_template_evidence_flow_nonempty() {
        let t = parse_template(&fixture_template()).unwrap();
        assert!(!t.evidence_flow.trim().is_empty());
    }

    #[test]
    fn test_parse_template_missing_field_error() {
        let bad = "---\nname: only-name\n---\n## pattern\nfoo\n";
        assert!(parse_template(bad).is_err());
    }

    #[test]
    fn test_parse_template_rejects_invalid_maps_to() {
        let bad = r#"---
name: bad-template
maps_to: local-rule
severity: HIGH
---
## pattern
foo

## evidence_flow
bar
"#;

        assert!(parse_template(bad).is_err());
    }

    #[test]
    fn test_parse_template_rejects_norm_redefinition() {
        let bad = r#"---
name: bad-template
maps_to: K-INV-001
severity: HIGH
---
## pattern
시스템은 새 규칙을 반드시 따라야 한다.

## evidence_flow
bar
"#;

        let err = parse_template(bad).unwrap_err();
        assert!(err.contains("must not redefine norms"));
    }

    #[test]
    fn test_load_templates_is_deterministic_by_path() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("b.md"), template_with_name("b-template")).unwrap();
        std::fs::write(dir.path().join("a.md"), template_with_name("a-template")).unwrap();

        let templates = load_templates(dir.path()).unwrap();

        assert_eq!(
            templates
                .iter()
                .map(|template| template.name.as_str())
                .collect::<Vec<_>>(),
            vec!["a-template", "b-template"]
        );
    }
}
