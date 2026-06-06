use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct SpecEntry {
    pub spec_id: String,
    pub path: String,
    pub req_ids: Vec<String>,
    pub defined_keys: HashMap<String, String>,
    pub tier: Option<String>,
}

pub struct SpecIndex {
    pub entries: Vec<SpecEntry>,
}

impl SpecIndex {
    pub fn build(specs_dir: &Path) -> Result<Self, String> {
        let mut entries = Vec::new();
        collect_specs(specs_dir, &mut entries)?;
        Ok(Self { entries })
    }
}

fn collect_specs(dir: &Path, entries: &mut Vec<SpecEntry>) -> Result<(), String> {
    let read = fs::read_dir(dir)
        .map_err(|e| format!("cannot read {:?}: {}", dir, e))?;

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
    let spec_id = extract_front_matter_field(content, "spec_id")
        .unwrap_or_else(|| path.parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string());

    let tier = extract_front_matter_field(content, "tier");
    let req_ids = extract_requirement_ids(content);
    let defined_keys = extract_defined_keys(content);

    SpecEntry {
        spec_id,
        path: path.to_string_lossy().to_string(),
        req_ids,
        defined_keys,
        tier,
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

fn extract_requirement_ids(content: &str) -> Vec<String> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut ids = Vec::new();
    for line in content.lines() {
        let mut remaining = line;
        while let Some(start) = remaining.find('[') {
            remaining = &remaining[start + 1..];
            if let Some(end) = remaining.find(']') {
                let candidate = &remaining[..end];
                if candidate.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')
                    && candidate.contains('-')
                    && candidate.chars().any(|c| c.is_ascii_digit())
                    && seen.insert(candidate.to_string())
                {
                    ids.push(candidate.to_string());
                }
                remaining = &remaining[end + 1..];
            } else {
                break;
            }
        }
    }
    ids
}

fn extract_defined_keys(content: &str) -> HashMap<String, String> {
    // Extract `KEY=value` patterns inside backtick spans — simple heuristic
    let mut keys = HashMap::new();
    for line in content.lines() {
        let mut s = line;
        while let Some(start) = s.find('`') {
            s = &s[start + 1..];
            if let Some(end) = s.find('`') {
                let span = &s[..end];
                if let Some(eq) = span.find('=') {
                    let k = span[..eq].trim().to_string();
                    let v = span[eq + 1..].trim().to_string();
                    if !k.is_empty() && !v.is_empty() {
                        keys.insert(k, v);
                    }
                }
                s = &s[end + 1..];
            } else {
                break;
            }
        }
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/discover/duplicate_id")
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
    }

    #[test]
    fn test_index_empty_dir_ok() {
        let tmp = std::env::temp_dir().join("gido_discover_test_empty");
        std::fs::create_dir_all(&tmp).unwrap();
        let idx = SpecIndex::build(&tmp).unwrap();
        assert_eq!(idx.entries.len(), 0);
        std::fs::remove_dir_all(&tmp).unwrap();
    }
}
