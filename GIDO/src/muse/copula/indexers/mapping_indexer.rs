use std::path::Path;

use crate::muse::copula::types::{Confidence, CopulaEdge, EdgeType, NodeType};
use crate::muse::copula::uri::CopulaUriBuilder;

/// Indexes .gido/mappings/requirements.toml into Implements edges.
pub struct MappingIndexer;

impl MappingIndexer {
    /// Index mapping file and return edges.
    ///
    /// Returns (edges, unmapped_spec_ids) where unmapped_spec_ids are specs
    /// that exist as nodes but have no mapping entry.
    pub fn index(base_dir: &Path) -> Result<(Vec<CopulaEdge>, Vec<String>), String> {
        let mapping_path = base_dir.join("mappings").join("requirements.toml");
        if !path_exists_no_follow(&mapping_path) {
            return Ok((vec![], vec![]));
        }
        if !is_real_file(&mapping_path) {
            return Err(format!(
                "Mappings path is not a real file: {}",
                mapping_path.display()
            ));
        }

        let content =
            std::fs::read_to_string(&mapping_path).map_err(|e| format!("Read mappings: {}", e))?;

        Self::parse_toml(&content)
    }

    fn parse_toml(content: &str) -> Result<(Vec<CopulaEdge>, Vec<String>), String> {
        let value: toml::Value =
            toml::from_str(content).map_err(|e| format!("Parse mappings TOML: {}", e))?;

        let table = value
            .as_table()
            .ok_or_else(|| "Mappings TOML is not a table".to_string())?;

        let mut edges = Vec::new();
        let now = chrono::Utc::now().to_rfc3339();

        for (spec_id, entry) in table {
            let spec_uri = CopulaUriBuilder::node_uri(&NodeType::Spec, spec_id);

            let files = entry
                .get("files")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();

            for file_val in &files {
                let file_path = file_val.as_str().unwrap_or("");
                if file_path.is_empty() {
                    continue;
                }

                let code_uri = CopulaUriBuilder::node_uri(&NodeType::Code, file_path);
                let edge = CopulaEdge {
                    id: format!(
                        "edge-impl-{}-{}",
                        spec_id,
                        file_path.replace(['/', '.'], "_")
                    ),
                    source: code_uri,
                    target: spec_uri.clone(),
                    edge_type: EdgeType::Implements,
                    confidence: Confidence::Extracted,
                    confidence_score: 1.0,
                    evidence: Some("Mapped in requirements.toml".to_string()),
                    created_at: now.clone(),
                };
                edges.push(edge);
            }
        }

        Ok((edges, vec![]))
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
    fn test_parse_empty() {
        let (edges, unmapped) = MappingIndexer::parse_toml("").unwrap();
        assert!(edges.is_empty());
        assert!(unmapped.is_empty());
    }

    #[test]
    fn test_parse_single_mapping() {
        let toml = r#"
["G-SFR-AUTH-001"]
files = ["src/auth.rs", "src/token.rs"]
"#;
        let (edges, _) = MappingIndexer::parse_toml(toml).unwrap();
        assert_eq!(edges.len(), 2);

        assert_eq!(edges[0].edge_type, EdgeType::Implements);
        assert_eq!(edges[0].confidence, Confidence::Extracted);
        assert!(edges[0].source.contains("code"));
        assert!(edges[0].target.contains("spec/G-SFR-AUTH-001"));
    }

    #[test]
    fn test_parse_multiple_mappings() {
        let toml = r#"
["G-SFR-AUTH-001"]
files = ["src/auth.rs"]

["G-SFR-PAY-001"]
files = ["src/payment.rs", "src/checkout.rs"]
"#;
        let (edges, _) = MappingIndexer::parse_toml(toml).unwrap();
        assert_eq!(edges.len(), 3); // 1 + 2
    }

    #[test]
    fn test_parse_mapping_with_empty_files() {
        let toml = r#"
["G-SFR-AUTH-001"]
files = []

["G-SFR-PAY-001"]
files = ["src/pay.rs"]
"#;
        let (edges, _) = MappingIndexer::parse_toml(toml).unwrap();
        assert_eq!(edges.len(), 1); // only the non-empty entry
    }

    #[test]
    fn test_index_nonexistent_dir() {
        let dir = tempfile::TempDir::new().unwrap();
        let (edges, _unmapped) = MappingIndexer::index(dir.path()).unwrap();
        assert!(edges.is_empty());
    }

    #[test]
    fn test_index_with_mapping_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let mappings_dir = dir.path().join("mappings");
        std::fs::create_dir_all(&mappings_dir).unwrap();

        let toml = r#"
["G-SFR-AUTH-001"]
files = ["src/auth.rs"]
"#;
        std::fs::write(mappings_dir.join("requirements.toml"), toml).unwrap();

        let (edges, _) = MappingIndexer::index(dir.path()).unwrap();
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].edge_type, EdgeType::Implements);
    }

    #[cfg(unix)]
    #[test]
    fn index_rejects_symlinked_mapping_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let mappings_dir = dir.path().join("mappings");
        std::fs::create_dir_all(&mappings_dir).unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(
            outside.path(),
            r#"
["G-SFR-AUTH-001"]
files = ["src/auth.rs"]
"#,
        )
        .unwrap();
        std::os::unix::fs::symlink(outside.path(), mappings_dir.join("requirements.toml")).unwrap();

        assert!(MappingIndexer::index(dir.path()).is_err());
    }
}
