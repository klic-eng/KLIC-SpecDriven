use std::path::Path;

use super::classify_domain;
use crate::muse::copula::types::{Confidence, CopulaEdge, CopulaNode, EdgeType, NodeType};
use crate::muse::copula::uri::CopulaUriBuilder;

/// Indexes .gido/config/constitution.toml rules into Copula nodes and edges.
pub struct ConfigIndexer;

impl ConfigIndexer {
    pub fn index(base_dir: &Path) -> Result<(Vec<CopulaNode>, Vec<CopulaEdge>), String> {
        let config_path = base_dir.join("config").join("constitution.toml");
        if !path_exists_no_follow(&config_path) {
            return Ok((vec![], vec![]));
        }
        if !is_real_file(&config_path) {
            return Err(format!(
                "Constitution path is not a real file: {}",
                config_path.display()
            ));
        }

        let content = std::fs::read_to_string(&config_path)
            .map_err(|e| format!("Read constitution: {}", e))?;

        let (nodes, edges) = Self::parse_constitution(&content, &config_path.to_string_lossy())?;
        Ok((nodes, edges))
    }

    /// Create ValidatedBy edges from rules to matching spec nodes.
    ///
    /// Each rule's label is keyword-matched against spec summaries/labels.
    pub fn link_to_specs(rules: &[CopulaNode], specs: &[CopulaNode], edges: &mut Vec<CopulaEdge>) {
        let now = chrono::Utc::now().to_rfc3339();
        for rule in rules {
            let keywords = Self::rule_keywords(&rule.id, &rule.label);
            if keywords.is_empty() {
                continue;
            }
            for spec in specs {
                let text = format!("{} {}", spec.label, spec.summary).to_lowercase();
                for kw in &keywords {
                    if text.contains(kw) {
                        let edge_id = format!("edge-val-{}-{}", rule.id, spec.id);
                        edges.push(CopulaEdge {
                            id: edge_id,
                            source: rule.id.clone(),
                            target: spec.id.clone(),
                            edge_type: EdgeType::ValidatedBy,
                            confidence: Confidence::Inferred,
                            confidence_score: 0.6,
                            evidence: Some(format!(
                                "Rule '{}' validates spec about '{}'",
                                rule.id.split('/').next_back().unwrap_or(&rule.id),
                                kw,
                            )),
                            created_at: now.clone(),
                        });
                        break; // one edge per rule-spec pair
                    }
                }
            }
        }
    }

    /// Extract searchable keywords from a rule's ID prefix and label.
    fn rule_keywords(rule_id: &str, label: &str) -> Vec<String> {
        let mut kws: Vec<String> = Vec::new();

        // Extract the actual rule ID (after last '/') then get the prefix part
        // e.g., "gido://copula/rule/K-TDD-001" → "K-TDD-001" → prefix "TDD"
        let bare_id = rule_id.rsplit('/').next().unwrap_or(rule_id);
        let prefix = bare_id.split('-').nth(1).unwrap_or("");
        match prefix {
            "TDD" => kws.extend(["test", "테스트", "tdd"].map(String::from)),
            "SPEC" => kws.extend(["requirement", "스펙", "spec"].map(String::from)),
            "SEC" => kws.extend(["security", "보안", "owasp", "encrypt"].map(String::from)),
            "QUAL" => kws.extend(["quality", "품질", "복잡도", "dry"].map(String::from)),
            "THINK" => kws.extend(["ai", "사고", "thinking", "추론"].map(String::from)),
            "DESIGN" => kws.extend(["design", "설계", "인터페이스"].map(String::from)),
            "VERIFY" => kws.extend(["verify", "검증", "test", "빌드"].map(String::from)),
            "SYS" => kws.extend(["process", "프로세스", "체계적"].map(String::from)),
            "SIMPLE" => kws.extend(["simple", "단순", "yagni"].map(String::from)),
            "EVID" => kws.extend(["evidence", "증거", "실행"].map(String::from)),
            "CHANGE" => kws.extend(["change", "변경", "수정"].map(String::from)),
            "COLLAB" => kws.extend(["collaborat", "협업"].map(String::from)),
            "LAW" => kws.extend(["ai", "개인정보", "딥페이크", "투명성"].map(String::from)),
            "KAR" => kws.extend(["assumption", "가정", "단순"].map(String::from)),
            _ => {}
        }

        // Extract Korean/English nouns from label (split on spaces/commas)
        for word in label.split(|c: char| c.is_whitespace() || c == ',') {
            let w = word.trim();
            if w.len() >= 3
                && !w.starts_with("하지")
                && !w.starts_with("하")
                && !w.starts_with("한")
            {
                kws.push(w.to_lowercase());
            }
        }

        // Deduplicate and filter short keywords
        kws.sort();
        kws.dedup();
        kws.retain(|k| k.len() >= 3);
        kws.truncate(8); // cap to prevent explosion
        kws
    }

    fn parse_constitution(
        content: &str,
        source: &str,
    ) -> Result<(Vec<CopulaNode>, Vec<CopulaEdge>), String> {
        let mut nodes = Vec::new();
        let mut chapter_rule_ids: Vec<String> = Vec::new(); // rules in current chapter
        let mut chapter_first_rule: Option<String> = None; // first rule ID of current chapter
        let mut prev_chapter_last_rule: Option<String> = None; // last rule ID of previous chapter
        let mut edges = Vec::new();
        let mut current_chapter: Option<String> = None;
        let now = chrono::Utc::now().to_rfc3339();

        for line in content.lines() {
            let trimmed = line.trim();

            // Detect chapter boundaries: [[chapter_N.rules]]
            if trimmed.starts_with("[[chapter_") {
                if let Some(chapter_num) = Self::extract_chapter(trimmed) {
                    if current_chapter.as_deref() != Some(&chapter_num) {
                        // Chapter changed — chain previous chapter's rules
                        Self::chain_rules(&chapter_rule_ids, &mut edges, &now);
                        // Cross-chapter edge: last rule of prev chapter → first rule of new chapter
                        if let (Some(prev_last), Some(cur_first)) =
                            (prev_chapter_last_rule.as_ref(), chapter_first_rule.as_ref())
                        {
                            edges.push(CopulaEdge {
                                id: format!("edge-xch-{}-{}", prev_last.len(), cur_first.len()),
                                source: prev_last.clone(),
                                target: cur_first.clone(),
                                edge_type: EdgeType::RelatedTo,
                                confidence: Confidence::Inferred,
                                confidence_score: 0.6,
                                evidence: Some("Cross-chapter constitution rule".to_string()),
                                created_at: now.clone(),
                            });
                        }
                        prev_chapter_last_rule = chapter_rule_ids.last().cloned();
                        chapter_rule_ids.clear();
                        chapter_first_rule = None;
                        current_chapter = Some(chapter_num);
                    }
                }
                continue;
            }

            // Look for rule ID lines: id = "K-XXX-NNN"
            if !trimmed.starts_with("id") {
                continue;
            }

            let id = Self::extract_value(trimmed);
            if id.is_empty() || !id.starts_with("K-") {
                continue;
            }

            // Look ahead for the rule description
            let description = Self::find_rule_description(content, &id);

            let node = CopulaNode {
                id: CopulaUriBuilder::node_uri(&NodeType::Rule, &id),
                label: description.clone(),
                node_type: NodeType::Rule,
                confidence: Confidence::Extracted,
                confidence_score: 1.0,
                source: source.to_string(),
                domain: classify_domain(source, &id),
                community: None,
                tier: None,
                summary: description,
                fingerprint: None,
                created_at: now.clone(),
                updated_at: now.clone(),
            };
            chapter_rule_ids.push(node.id.clone());
            if chapter_first_rule.is_none() {
                chapter_first_rule = Some(node.id.clone());
            }
            nodes.push(node);
        }

        // Chain the last chapter's rules
        Self::chain_rules(&chapter_rule_ids, &mut edges, &now);

        Ok((nodes, edges))
    }

    /// Create RelatedTo edges between consecutive rules in the same chapter.
    fn chain_rules(rule_ids: &[String], edges: &mut Vec<CopulaEdge>, now: &str) {
        for window in rule_ids.windows(2) {
            edges.push(CopulaEdge {
                id: format!(
                    "edge-config-{}-{}",
                    &window[0][window[0].len() - 3..],
                    &window[1][window[1].len() - 3..]
                ),
                source: window[0].clone(),
                target: window[1].clone(),
                edge_type: EdgeType::RelatedTo,
                confidence: Confidence::Extracted,
                confidence_score: 1.0,
                evidence: Some("Same chapter in constitution".to_string()),
                created_at: now.to_string(),
            });
        }
    }

    /// Extract chapter number from "[[chapter_N.rules]]" → "N"
    fn extract_chapter(line: &str) -> Option<String> {
        // [[chapter_7.rules]] → "7"
        let start = line.find("chapter_")? + 8;
        let rest = &line[start..];
        let end = rest.find('.')?;
        Some(rest[..end].to_string())
    }

    fn extract_value(line: &str) -> String {
        // Parse: id = "K-TDD-001" or id = "K-LAW_001"
        if let Some(eq_pos) = line.find('=') {
            let val = line[eq_pos + 1..].trim();
            val.trim_matches('"').to_string()
        } else {
            String::new()
        }
    }

    fn find_rule_description(content: &str, rule_id: &str) -> String {
        // Find the rule = "..." line in the same [[chapter_N.rules]] block
        let mut found_id = false;

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.contains(&format!("id = \"{}\"", rule_id)) {
                found_id = true;
                continue;
            }
            if found_id && trimmed.starts_with("rule") {
                return Self::extract_value(trimmed);
            }
            // If we hit a new rule block or different section, stop
            if found_id && (trimmed.starts_with("id") || trimmed.starts_with("[[")) {
                break;
            }
        }

        format!("Rule {}", rule_id)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_constitution() {
        let content = r#"
[[chapter_7.rules]]
id = "K-TDD-001"
rule = "프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성한다"
severity = "critical"

[[chapter_7.rules]]
id = "K-SPEC-001"
rule = "requirements.md에 없는 기능은 구현하지 않는다"
severity = "critical"
"#;
        let (nodes, edges) =
            ConfigIndexer::parse_constitution(content, "constitution.toml").unwrap();
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].id, "gido://copula/rule/K-TDD-001");
        assert_eq!(
            nodes[0].label,
            "프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성한다"
        );
        assert_eq!(nodes[0].node_type, NodeType::Rule);
        assert_eq!(nodes[1].id, "gido://copula/rule/K-SPEC-001");
        // Same chapter rules should be chained
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].source, "gido://copula/rule/K-TDD-001");
        assert_eq!(edges[0].target, "gido://copula/rule/K-SPEC-001");
        assert_eq!(edges[0].edge_type, EdgeType::RelatedTo);
    }

    #[test]
    fn test_parse_multi_chapter() {
        let content = r#"
[[chapter_9.rules]]
id = "K-001"
rule = "Rule 1"

[[chapter_9.rules]]
id = "K-002"
rule = "Rule 2"

[[chapter_10.rules]]
id = "K-003"
rule = "Rule 3"

[[chapter_10.rules]]
id = "K-004"
rule = "Rule 4"
"#;
        let (nodes, edges) = ConfigIndexer::parse_constitution(content, "test").unwrap();
        assert_eq!(nodes.len(), 4);
        // 1 edge in chapter_9, 1 edge in chapter_10, no cross-chapter edge
        assert_eq!(edges.len(), 2);
    }

    #[test]
    fn test_parse_empty() {
        let (nodes, edges) = ConfigIndexer::parse_constitution("", "test").unwrap();
        assert!(nodes.is_empty());
        assert!(edges.is_empty());
    }

    #[test]
    fn test_index_nonexistent() {
        let dir = tempfile::TempDir::new().unwrap();
        let (nodes, edges) = ConfigIndexer::index(dir.path()).unwrap();
        assert!(nodes.is_empty());
        assert!(edges.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn index_rejects_symlinked_constitution_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let config_dir = dir.path().join("config");
        std::fs::create_dir_all(&config_dir).unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(
            outside.path(),
            r#"
[[chapter_9.rules]]
id = "K-001"
rule = "Rule 1"
"#,
        )
        .unwrap();
        std::os::unix::fs::symlink(outside.path(), config_dir.join("constitution.toml")).unwrap();

        assert!(ConfigIndexer::index(dir.path()).is_err());
    }

    #[test]
    fn test_link_to_specs() {
        let rules = vec![
            sample_rule("K-TDD-001", "test first"),
            sample_rule("K-SEC-001", "보안 검사"),
        ];
        let specs = vec![
            sample_spec_node("G-SFR-AUTH-001", "인증", "사용자 인증 처리"),
            sample_spec_node(
                "G-SER-SEC-001",
                "보안",
                "모든 API 통신은 보안 검사를 거쳐야 한다",
            ),
            sample_spec_node(
                "G-SFR-TEST-001",
                "test 자동화",
                "CI에서 test를 자동 실행한다",
            ),
        ];

        let mut edges = Vec::new();
        ConfigIndexer::link_to_specs(&rules, &specs, &mut edges);

        // K-TDD-001 (keyword: "test") → G-SFR-TEST-001 (text contains "test")
        // K-SEC-001 (keyword: "보안") → G-SER-SEC-001 (text contains "보안")
        let val_edges: Vec<_> = edges
            .iter()
            .filter(|e| e.edge_type == EdgeType::ValidatedBy)
            .collect();
        assert!(
            val_edges.len() >= 2,
            "Expected at least 2 ValidatedBy edges, got {}",
            val_edges.len()
        );
        for e in &val_edges {
            assert!(e.source.starts_with("gido://copula/rule/"));
            assert!(e.target.starts_with("gido://copula/spec/"));
        }
    }

    fn sample_rule(id: &str, label: &str) -> CopulaNode {
        CopulaNode {
            id: CopulaUriBuilder::node_uri(&NodeType::Rule, id),
            label: label.to_string(),
            node_type: NodeType::Rule,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: "constitution.toml".to_string(),
            domain: "core".to_string(),
            community: None,
            tier: None,
            summary: label.to_string(),
            fingerprint: None,
            created_at: "2026-04-13T00:00:00Z".to_string(),
            updated_at: "2026-04-13T00:00:00Z".to_string(),
        }
    }

    fn sample_spec_node(id: &str, label: &str, summary: &str) -> CopulaNode {
        CopulaNode {
            id: CopulaUriBuilder::node_uri(&NodeType::Spec, id),
            label: label.to_string(),
            node_type: NodeType::Spec,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: "requirements.md".to_string(),
            domain: "core".to_string(),
            community: None,
            tier: Some("mvp".to_string()),
            summary: summary.to_string(),
            fingerprint: None,
            created_at: "2026-04-13T00:00:00Z".to_string(),
            updated_at: "2026-04-13T00:00:00Z".to_string(),
        }
    }
}
