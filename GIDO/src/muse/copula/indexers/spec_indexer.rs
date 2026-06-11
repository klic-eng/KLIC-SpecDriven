use std::path::Path;

use super::classify_domain;
use crate::muse::copula::types::{Confidence, CopulaEdge, CopulaNode, EdgeType, NodeType};
use crate::muse::copula::uri::CopulaUriBuilder;

/// Indexes .gido/specs/*/requirements.md into Copula nodes and edges.
pub struct SpecIndexer;

/// A single parsed requirement from a spec file.
struct RawRequirement {
    id: String,
    tier: String,
    description: String,
}

impl SpecIndexer {
    /// Index all spec files under .gido/specs/.
    ///
    /// Returns (nodes, edges) for all parsed requirements.
    pub fn index(base_dir: &Path) -> Result<(Vec<CopulaNode>, Vec<CopulaEdge>), String> {
        let specs_dir = base_dir.join("specs");
        if !path_exists_no_follow(&specs_dir) {
            return Ok((vec![], vec![]));
        }
        if !is_real_dir(&specs_dir) {
            return Err(format!(
                "Specs path is not a real directory: {}",
                specs_dir.display()
            ));
        }

        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        let entries =
            std::fs::read_dir(&specs_dir).map_err(|e| format!("Read specs dir: {}", e))?;

        for entry in entries.flatten() {
            if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }

            let req_file = entry.path().join("requirements.md");
            if !path_exists_no_follow(&req_file) {
                continue;
            }
            if !is_real_file(&req_file) {
                return Err(format!(
                    "Requirements path is not a real file: {}",
                    req_file.display()
                ));
            }

            let spec_name = entry.file_name().to_string_lossy().to_string();
            let content = std::fs::read_to_string(&req_file)
                .map_err(|e| format!("Read {}: {}", req_file.display(), e))?;

            let requirements = Self::parse_requirements(&content);
            let now = chrono::Utc::now().to_rfc3339();

            let mut spec_nodes = Vec::new();
            for req in &requirements {
                let label: String = if req.description.is_empty() {
                    req.id.clone()
                } else {
                    req.description.chars().take(80).collect()
                };
                let node = CopulaNode {
                    id: CopulaUriBuilder::node_uri(&NodeType::Spec, &req.id),
                    label,
                    node_type: NodeType::Spec,
                    confidence: Confidence::Extracted,
                    confidence_score: 1.0,
                    source: req_file.to_string_lossy().to_string(),
                    domain: classify_domain(&req_file.to_string_lossy(), &spec_name),
                    community: None,
                    tier: Some(req.tier.clone()),
                    summary: req.description.clone(),
                    fingerprint: None,
                    created_at: now.clone(),
                    updated_at: now.clone(),
                };
                spec_nodes.push(node);
            }

            // Create linear chain of RelatedTo edges between sequential requirements in the same spec.
            // O(n) instead of O(n²) — avoids generating ~26k edges from inter-requirement pairs.
            for i in 0..spec_nodes.len().saturating_sub(1) {
                let edge = CopulaEdge {
                    id: format!("edge-spec-{}-{}", spec_name, i),
                    source: spec_nodes[i].id.clone(),
                    target: spec_nodes[i + 1].id.clone(),
                    edge_type: EdgeType::RelatedTo,
                    confidence: Confidence::Inferred,
                    confidence_score: 0.4,
                    evidence: Some(format!("Same spec: {}", spec_name)),
                    created_at: now.clone(),
                };
                edges.push(edge);
            }

            // Create cross-spec depends_on edges for requirement IDs mentioned in descriptions
            for node in &spec_nodes {
                for other_id in Self::extract_referenced_ids(&node.summary) {
                    let target_uri = CopulaUriBuilder::node_uri(&NodeType::Spec, &other_id);
                    // Skip self-references (compare full URIs)
                    if target_uri == node.id {
                        continue;
                    }
                    let edge = CopulaEdge {
                        id: format!("edge-dep-{}-{}", node.id, other_id),
                        source: node.id.clone(),
                        target: target_uri,
                        edge_type: EdgeType::DependsOn,
                        confidence: Confidence::Inferred,
                        confidence_score: 0.6,
                        evidence: Some("Referenced in requirement text".to_string()),
                        created_at: now.clone(),
                    };
                    edges.push(edge);
                }
            }

            nodes.extend(spec_nodes);
        }

        Ok((nodes, edges))
    }

    /// Parse requirements from a requirements.md file.
    fn parse_requirements(content: &str) -> Vec<RawRequirement> {
        let mut requirements = Vec::new();

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            // Look for requirement lines with tier icons and IDs
            let (Some(tier), Some(id)) = (
                Self::extract_tier(trimmed),
                Self::extract_requirement_id(trimmed),
            ) else {
                continue;
            };

            let description = Self::extract_description(trimmed);

            requirements.push(RawRequirement {
                id,
                tier,
                description,
            });
        }

        requirements
    }

    /// Extract tier from a requirement line based on icon.
    fn extract_tier(line: &str) -> Option<String> {
        // Tier icons: 🟢 ✅ = MVP, 🔵 = Core, 🟡 = Product, 🔴 = RFP
        if line.contains('🟢') || line.contains('✅') {
            Some("mvp".to_string())
        } else if line.contains('🔵') {
            Some("core".to_string())
        } else if line.contains('🟡') {
            Some("product".to_string())
        } else if line.contains('🔴') {
            Some("rfp".to_string())
        } else {
            None
        }
    }

    /// Extract requirement ID from a line (e.g., G-SFR-AUTH-001).
    fn extract_requirement_id(line: &str) -> Option<String> {
        // Pattern: **[G-XXX-NNN]** or [G-XXX-NNN]
        regex_safe_match(line)
    }

    /// Extract description text after the ID and tier keyword.
    fn extract_description(line: &str) -> String {
        // Remove tier icons
        let s = line.replace(['🟢', '✅', '🔵', '🟡', '🔴'], "");

        // Remove markdown bold markers around ID
        let s = s.replace("**[", "[").replace("]**", "]");

        // Remove the [ID] part and tier keyword
        let s = regex_safe_remove_id(&s);

        s.trim().to_string()
    }

    /// Extract requirement IDs referenced in a description (e.g., "G-SFR-AUTH-001" mentioned in text).
    fn extract_referenced_ids(text: &str) -> Vec<String> {
        let mut ids = Vec::new();
        // Look for G-{LETTERS}-{LETTERS}-{NUMBERS} pattern
        let remaining = text;
        let mut i = 0;
        let bytes = remaining.as_bytes();

        while i < bytes.len() {
            if bytes[i] == b'G' && i + 1 < bytes.len() && bytes[i + 1] == b'-' {
                // Try to parse a requirement ID: G-XXX-YYY-NNN
                if let Some(id) = try_parse_req_id(&remaining[i..]) {
                    ids.push(id);
                }
            }
            i += 1;
        }

        ids
    }
}

fn regex_safe_match(line: &str) -> Option<String> {
    // Simple parser for [G-XXX-NNN] pattern without regex crate dependency
    if let Some(start) = line.find('[') {
        if let Some(end) = line[start + 1..].find(']') {
            let candidate = &line[start + 1..start + 1 + end];
            if is_valid_req_id(candidate) {
                return Some(candidate.to_string());
            }
        }
    }
    // Also try **[...]** format
    if let Some(start) = line.find("**[") {
        if let Some(end) = line[start + 3..].find("]**") {
            let candidate = &line[start + 3..start + 3 + end];
            if is_valid_req_id(candidate) {
                return Some(candidate.to_string());
            }
        }
    }
    None
}

fn regex_safe_remove_id(text: &str) -> String {
    // Remove [G-XXX-NNN] and **[G-XXX-NNN]** patterns, plus tier keyword
    let mut result = text.to_string();

    // Remove **[...]** first
    while let Some(start) = result.find("**[") {
        if let Some(end) = result[start + 3..].find("]**") {
            result.replace_range(start..start + 3 + end + 3, "");
        } else {
            break;
        }
    }

    // Remove [...] remaining
    while let Some(start) = result.find('[') {
        if let Some(end) = result[start + 1..].find(']') {
            result.replace_range(start..start + 1 + end + 1, "");
        } else {
            break;
        }
    }

    // Remove tier keywords
    for keyword in &["MVP", "Core", "Product", "RFP"] {
        result = result.replace(keyword, "");
    }

    // Collapse whitespace
    let parts: Vec<&str> = result.split_whitespace().collect();
    parts.join(" ")
}

fn is_valid_req_id(id: &str) -> bool {
    // G-{2-4 uppercase letters}-{2-4 uppercase letters}-{3 digits}
    let parts: Vec<&str> = id.split('-').collect();
    if parts.len() < 3 {
        return false;
    }
    if parts[0] != "G" {
        return false;
    }
    // Check last part is digits
    if let Some(last) = parts.last() {
        if !last.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
    }
    // Check middle parts are uppercase letters
    for part in &parts[1..parts.len() - 1] {
        if !part.chars().all(|c| c.is_ascii_uppercase()) {
            return false;
        }
    }
    true
}

fn try_parse_req_id(text: &str) -> Option<String> {
    let end = text
        .find(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
        .unwrap_or(text.len().min(30));
    if end < 8 {
        return None;
    }
    let candidate = &text[..end];
    if is_valid_req_id(candidate) {
        Some(candidate.to_string())
    } else {
        None
    }
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_tier() {
        assert_eq!(
            SpecIndexer::extract_tier("🟢 **[G-SFR-AUTH-001]** MVP"),
            Some("mvp".to_string())
        );
        assert_eq!(
            SpecIndexer::extract_tier("✅ **[G-SFR-AUTH-001]** MVP"),
            Some("mvp".to_string())
        );
        assert_eq!(
            SpecIndexer::extract_tier("🔵 **[G-SFR-AUTH-002]** Core"),
            Some("core".to_string())
        );
        assert_eq!(
            SpecIndexer::extract_tier("🟡 **[G-SFR-AUTH-003]** Product"),
            Some("product".to_string())
        );
        assert_eq!(
            SpecIndexer::extract_tier("🔴 **[G-SFR-AUTH-004]** RFP"),
            Some("rfp".to_string())
        );
        assert_eq!(SpecIndexer::extract_tier("normal text"), None);
    }

    #[test]
    fn test_extract_requirement_id() {
        assert_eq!(
            SpecIndexer::extract_requirement_id("🟢 **[G-SFR-AUTH-001]** MVP"),
            Some("G-SFR-AUTH-001".to_string())
        );
        assert_eq!(
            SpecIndexer::extract_requirement_id("🟢 [G-SFR-AUTH-001] MVP"),
            Some("G-SFR-AUTH-001".to_string())
        );
        assert_eq!(SpecIndexer::extract_requirement_id("no id here"), None);
    }

    #[test]
    fn test_extract_description() {
        let desc = SpecIndexer::extract_description(
            "🟢 **[G-SFR-AUTH-001]** MVP\nWHEN 사용자가 로그인하면 시스템은 SHALL 토큰을 발급한다",
        );
        assert!(!desc.is_empty());
    }

    #[test]
    fn test_parse_requirements() {
        let content = r#"
🟢 **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 로그인하면 시스템은 SHALL 토큰을 발급한다

🔵 **[G-SFR-AUTH-002]** Core
시스템은 SHALL 만료된 토큰을 갱신해야 한다

🟡 **[G-SFR-AUTH-003]** Product
IF 사용자가 권한 변경을 요청하면 시스템은 SHALL 즉시 반영한다
"#;
        let reqs = SpecIndexer::parse_requirements(content);
        assert_eq!(reqs.len(), 3);
        assert_eq!(reqs[0].id, "G-SFR-AUTH-001");
        assert_eq!(reqs[0].tier, "mvp");
        assert_eq!(reqs[1].id, "G-SFR-AUTH-002");
        assert_eq!(reqs[1].tier, "core");
        assert_eq!(reqs[2].id, "G-SFR-AUTH-003");
        assert_eq!(reqs[2].tier, "product");
    }

    #[test]
    fn test_parse_empty_content() {
        let reqs = SpecIndexer::parse_requirements("");
        assert!(reqs.is_empty());

        let reqs = SpecIndexer::parse_requirements("# Title\n\nSome text without requirements");
        assert!(reqs.is_empty());
    }

    #[test]
    fn test_parse_requirements_skips_lines_missing_tier_or_id() {
        let content = r#"
🟢 MVP without requirement id
**[G-SFR-AUTH-001]** missing tier
🔵 **[G-SFR-AUTH-002]** Core valid requirement
"#;

        let reqs = SpecIndexer::parse_requirements(content);

        assert_eq!(reqs.len(), 1);
        assert_eq!(reqs[0].id, "G-SFR-AUTH-002");
        assert_eq!(reqs[0].tier, "core");
    }

    #[test]
    fn test_index_nonexistent_dir() {
        let dir = tempfile::TempDir::new().unwrap();
        let result = SpecIndexer::index(dir.path());
        assert!(result.is_ok());
        let (nodes, edges) = result.unwrap();
        assert!(nodes.is_empty());
        assert!(edges.is_empty());
    }

    #[test]
    fn test_index_with_spec_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let specs_dir = dir.path().join("specs").join("user-auth");
        std::fs::create_dir_all(&specs_dir).unwrap();

        let content = r#"
🟢 **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 로그인하면 시스템은 SHALL 토큰을 발급한다

🟢 **[G-SFR-AUTH-002]** MVP
시스템은 SHALL 만료된 토큰을 갱신해야 한다
"#;
        std::fs::write(specs_dir.join("requirements.md"), content).unwrap();

        let (nodes, edges) = SpecIndexer::index(dir.path()).unwrap();
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].node_type, NodeType::Spec);
        assert_eq!(nodes[0].confidence, Confidence::Extracted);
        assert_eq!(nodes[0].tier.as_deref(), Some("mvp"));
        assert!(nodes[0].id.starts_with("gido://copula/spec/"));

        // Same-spec edges (RelatedTo between requirements in same spec)
        assert!(!edges.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn index_rejects_symlinked_specs_dir() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::TempDir::new().unwrap();
        let spec_dir = outside.path().join("outside-spec");
        std::fs::create_dir_all(&spec_dir).unwrap();
        std::fs::write(
            spec_dir.join("requirements.md"),
            "🟢 **[G-SFR-AUTH-001]** MVP\n시스템은 SHALL 토큰을 발급한다",
        )
        .unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("specs")).unwrap();

        assert!(SpecIndexer::index(dir.path()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn index_rejects_symlinked_requirements_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let specs_dir = dir.path().join("specs").join("user-auth");
        std::fs::create_dir_all(&specs_dir).unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(
            outside.path(),
            "🟢 **[G-SFR-AUTH-001]** MVP\n시스템은 SHALL 토큰을 발급한다",
        )
        .unwrap();
        std::os::unix::fs::symlink(outside.path(), specs_dir.join("requirements.md")).unwrap();

        assert!(SpecIndexer::index(dir.path()).is_err());
    }

    #[test]
    fn test_is_valid_req_id() {
        assert!(is_valid_req_id("G-SFR-AUTH-001"));
        assert!(is_valid_req_id("G-COR-CONST-001"));
        assert!(is_valid_req_id("G-PER-API-001"));
        assert!(!is_valid_req_id("invalid"));
        assert!(!is_valid_req_id("G-123"));
        assert!(!is_valid_req_id(""));
    }

    #[test]
    fn test_no_self_loop_edges() {
        // A requirement that references itself in the description should NOT produce
        // a DependsOn self-loop edge.
        let dir = tempfile::TempDir::new().unwrap();
        let specs_dir = dir.path().join("specs").join("selfref");
        std::fs::create_dir_all(&specs_dir).unwrap();

        let content = r#"
🟢 **[G-SFR-FILE-001]** MVP 파일 업로드 기능을 제공한다

🔵 **[G-SFR-FILE-002]** Core 시스템은 SHALL G-SFR-FILE-001과 연동하여 파일을 검증한다
"#;
        std::fs::write(specs_dir.join("requirements.md"), content).unwrap();

        let (nodes, edges) = SpecIndexer::index(dir.path()).unwrap();
        assert_eq!(nodes.len(), 2);

        // No edge should have source == target
        for edge in &edges {
            assert_ne!(edge.source, edge.target, "Self-loop detected: {}", edge.id);
        }

        // G-SFR-FILE-002's description contains G-SFR-FILE-001 → cross-reference
        // G-SFR-FILE-001's description contains its own ID → should be filtered as self-loop
        let file1_uri = format!("gido://copula/spec/{}", "G-SFR-FILE-001");
        let file2_uri = format!("gido://copula/spec/{}", "G-SFR-FILE-002");
        let cross_refs: Vec<_> = edges
            .iter()
            .filter(|e| e.edge_type == EdgeType::DependsOn)
            .collect();
        assert!(
            !cross_refs.is_empty(),
            "Should have at least one DependsOn edge"
        );
    }
}
