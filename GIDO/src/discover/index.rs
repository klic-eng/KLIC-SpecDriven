use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct SpecEntry {
    pub spec_id: String,
    pub path: String,
    pub req_ids: Vec<String>,
    pub req_id_lines: HashMap<String, Vec<usize>>,
    pub defined_keys: HashMap<String, String>,
    pub defined_key_lines: HashMap<String, usize>,
    pub referenced_specs: Vec<String>,
    pub referenced_spec_lines: HashMap<String, usize>,
    pub schedule_values: HashMap<String, String>,
    pub schedule_value_lines: HashMap<String, usize>,
    pub tier: Option<String>,
    content: String,
}

pub struct SpecIndex {
    pub entries: Vec<SpecEntry>,
}

impl SpecIndex {
    pub fn build(specs_dir: &Path) -> Result<Self, String> {
        let mut entries = Vec::new();
        collect_specs(specs_dir, &mut entries)?;
        attach_cross_spec_references(&mut entries);
        Ok(Self { entries })
    }
}

fn collect_specs(dir: &Path, entries: &mut Vec<SpecEntry>) -> Result<(), String> {
    let read = fs::read_dir(dir).map_err(|e| format!("cannot read {:?}: {}", dir, e))?;

    for entry in read.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_dir() {
            let req_path = path.join("requirements.md");
            if req_path.exists() {
                let content = fs::read_to_string(&req_path)
                    .map_err(|e| format!("cannot read {:?}: {}", req_path, e))?;
                entries.push(parse_spec_entry(&content, &req_path));
            } else {
                // recurse into nested dirs (e.g. specs_dir directly contains spec dirs)
                collect_specs(&path, entries)?;
            }
        }
    }
    Ok(())
}

fn parse_spec_entry(content: &str, path: &Path) -> SpecEntry {
    let spec_id = extract_front_matter_field(content, "spec_id").unwrap_or_else(|| {
        path.parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string()
    });

    let tier = extract_front_matter_field(content, "tier");
    let (req_ids, req_id_lines) = extract_requirement_ids(content);
    let (defined_keys, defined_key_lines) = extract_defined_keys(content);
    let (schedule_values, schedule_value_lines) = extract_schedule_values(content);

    SpecEntry {
        spec_id,
        path: path.to_string_lossy().to_string(),
        req_ids,
        req_id_lines,
        defined_keys,
        defined_key_lines,
        referenced_specs: Vec::new(),
        referenced_spec_lines: HashMap::new(),
        schedule_values,
        schedule_value_lines,
        tier,
        content: content.to_string(),
    }
}

fn extract_front_matter_field(content: &str, key: &str) -> Option<String> {
    let parts: Vec<&str> = content.splitn(3, "---").collect();
    if parts.len() < 3 {
        return None;
    }
    for line in parts[1].lines() {
        if let Some(rest) = line.strip_prefix(&format!("{}:", key)) {
            let val = rest.trim().trim_matches('"').to_string();
            if !val.is_empty() {
                return Some(val);
            }
        }
    }
    None
}

fn extract_requirement_ids(content: &str) -> (Vec<String>, HashMap<String, Vec<usize>>) {
    let mut ids = Vec::new();
    let mut lines: HashMap<String, Vec<usize>> = HashMap::new();
    let mut seen = HashSet::new();

    for occurrence in crate::requirement_ids::extract_requirement_id_occurrences_from_spec(content)
    {
        lines
            .entry(occurrence.id.clone())
            .or_default()
            .push(occurrence.line);
        if seen.insert(occurrence.id.clone()) {
            ids.push(occurrence.id);
        }
    }

    (ids, lines)
}

fn extract_defined_keys(content: &str) -> (HashMap<String, String>, HashMap<String, usize>) {
    // Extract `KEY=value` patterns inside backtick spans — simple heuristic
    let mut keys = HashMap::new();
    let mut lines = HashMap::new();
    for (line_idx, line) in content.lines().enumerate() {
        for (key, value) in extract_backtick_key_values(line) {
            if !is_schedule_value(&key, &value) {
                lines.insert(key.clone(), line_idx + 1);
                keys.insert(key, value);
            }
        }
    }
    (keys, lines)
}

fn extract_schedule_values(content: &str) -> (HashMap<String, String>, HashMap<String, usize>) {
    let mut values = HashMap::new();
    let mut lines = HashMap::new();

    for (line_idx, line) in content.lines().enumerate() {
        for (key, value) in extract_backtick_key_values(line) {
            if is_schedule_value(&key, &value) {
                lines.insert(key.clone(), line_idx + 1);
                values.insert(key, value);
            }
        }

        if let Some((key, value)) = extract_yaml_key_value(line) {
            if is_schedule_value(&key, &value) {
                lines.insert(key.clone(), line_idx + 1);
                values.insert(key, value);
            }
        }
    }

    (values, lines)
}

fn extract_backtick_key_values(line: &str) -> Vec<(String, String)> {
    let mut values = Vec::new();
    let mut s = line;
    while let Some(start) = s.find('`') {
        s = &s[start + 1..];
        if let Some(end) = s.find('`') {
            let span = &s[..end];
            if let Some(eq) = span.find('=') {
                let key = span[..eq].trim();
                let value = span[eq + 1..].trim();
                if !key.is_empty() && !value.is_empty() {
                    values.push((key.to_string(), value.to_string()));
                }
            }
            s = &s[end + 1..];
        } else {
            break;
        }
    }
    values
}

fn extract_yaml_key_value(line: &str) -> Option<(String, String)> {
    let trimmed = line.trim();
    let (key, value) = trimmed.split_once(':')?;
    let key = key.trim();
    let value = value.trim().trim_matches('"').trim_matches('\'');
    if key.is_empty() || value.is_empty() {
        None
    } else {
        Some((key.to_string(), value.to_string()))
    }
}

fn is_schedule_value(key: &str, value: &str) -> bool {
    let key = key.to_ascii_lowercase();
    (key.contains("deadline") || key.contains("milestone") || key.contains("release"))
        && looks_like_iso_date(value)
}

fn looks_like_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
}

fn attach_cross_spec_references(entries: &mut [SpecEntry]) {
    let spec_ids: Vec<String> = entries.iter().map(|e| e.spec_id.clone()).collect();

    for entry in entries {
        let mut refs = HashSet::new();
        let mut ref_lines = HashMap::new();
        for (line_idx, line) in entry.content.lines().enumerate() {
            if !is_dependency_line(line) {
                continue;
            }
            for spec_id in &spec_ids {
                if spec_id != &entry.spec_id && line.contains(spec_id) {
                    refs.insert(spec_id.clone());
                    ref_lines.entry(spec_id.clone()).or_insert(line_idx + 1);
                }
            }
        }
        entry.referenced_specs = refs.into_iter().collect();
        entry.referenced_specs.sort();
        entry.referenced_spec_lines = ref_lines;
    }
}

fn is_dependency_line(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.contains("depends_on")
        || lower.contains("depends-on")
        || lower.contains("depends on")
        || lower.contains("dependency")
        || line.contains("의존")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/discover/duplicate_id")
    }

    #[test]
    fn test_index_loads_all_specs() {
        let idx = SpecIndex::build(&fixture_dir()).unwrap();
        assert_eq!(idx.entries.len(), 2, "should find spec_c and spec_d");
    }

    #[test]
    fn test_index_extracts_req_ids() {
        let idx = SpecIndex::build(&fixture_dir()).unwrap();
        let all_ids: Vec<&str> = idx
            .entries
            .iter()
            .flat_map(|e| e.req_ids.iter().map(|s| s.as_str()))
            .collect();
        assert!(
            all_ids.contains(&"G-SFR-AUTH-001"),
            "should extract G-SFR-AUTH-001, got {:?}",
            all_ids
        );
        let first = idx
            .entries
            .iter()
            .find(|e| e.spec_id == "fixture-dup-c")
            .unwrap();
        assert_eq!(
            first
                .req_id_lines
                .get("G-SFR-AUTH-001")
                .and_then(|lines| lines.first())
                .copied(),
            Some(15)
        );
    }

    #[test]
    fn test_index_empty_dir_ok() {
        let tmp = std::env::temp_dir().join("gido_discover_test_empty");
        std::fs::create_dir_all(&tmp).unwrap();
        let idx = SpecIndex::build(&tmp).unwrap();
        assert_eq!(idx.entries.len(), 0);
        std::fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn test_index_extracts_dependency_references() {
        let idx = SpecIndex::build(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/discover/tier_inconsistency"),
        )
        .unwrap();
        let source = idx
            .entries
            .iter()
            .find(|entry| entry.spec_id == "checkout-core")
            .unwrap();
        assert_eq!(source.referenced_specs, vec!["future-identity".to_string()]);
        assert_eq!(
            source.referenced_spec_lines.get("future-identity").copied(),
            Some(13)
        );
    }

    #[test]
    fn test_index_extracts_schedule_values_separately() {
        let idx = SpecIndex::build(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/discover/deadline_mismatch"),
        )
        .unwrap();
        let release_api = idx
            .entries
            .iter()
            .find(|entry| entry.spec_id == "release-api")
            .unwrap();
        assert_eq!(
            release_api
                .schedule_values
                .get("release_m1_deadline")
                .map(String::as_str),
            Some("2026-07-01")
        );
        assert_eq!(
            release_api
                .schedule_value_lines
                .get("release_m1_deadline")
                .copied(),
            Some(13)
        );
        assert!(
            !release_api.defined_keys.contains_key("release_m1_deadline"),
            "deadline keys should not be double-counted as source-of-truth conflicts"
        );
    }
}
