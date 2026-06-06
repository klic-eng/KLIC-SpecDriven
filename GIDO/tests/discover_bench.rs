use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum IssueKind {
    DuplicateId,
    ConflictingSource,
    TierInconsistency,
}

#[derive(Debug, Deserialize)]
struct DiscoverLabel {
    #[allow(dead_code)] // used by future detector verdict checks
    kind: IssueKind,
    specs: Vec<String>,
    #[allow(dead_code)] // human-readable label for debugging
    description: String,
}

#[derive(Debug, Deserialize)]
struct LabelFile {
    issues: Vec<DiscoverLabel>,
}

fn fixture_path(rel: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/discover")
        .join(rel)
}

// Phase 0 Gate: labels.json must exist and be parseable
#[test]
fn test_labels_json_loads() {
    let path = fixture_path("labels.json");
    assert!(path.exists(), "labels.json not found at {:?}", path);

    let content = fs::read_to_string(&path).expect("failed to read labels.json");
    let parsed: LabelFile = serde_json::from_str(&content)
        .expect("labels.json is not valid JSON matching LabelFile schema");

    assert!(
        !parsed.issues.is_empty(),
        "labels.json must contain at least one issue"
    );
}

// Phase 0 Gate: conflict_source fixtures must contain 2+ spec dirs
#[test]
fn test_conflict_source_fixtures_exist() {
    let dir = fixture_path("conflict_source");
    assert!(dir.exists(), "conflict_source/ directory not found");

    let entries: Vec<_> = fs::read_dir(&dir)
        .expect("failed to read conflict_source/")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .collect();

    assert!(
        entries.len() >= 2,
        "conflict_source/ must contain at least 2 spec directories, found {}",
        entries.len()
    );

    for entry in &entries {
        let req = entry.path().join("requirements.md");
        assert!(
            req.exists(),
            "Missing requirements.md in {:?}",
            entry.path()
        );
    }
}

// Phase 0 Gate: duplicate_id fixtures must contain 2+ spec dirs
#[test]
fn test_duplicate_id_fixtures_exist() {
    let dir = fixture_path("duplicate_id");
    assert!(dir.exists(), "duplicate_id/ directory not found");

    let entries: Vec<_> = fs::read_dir(&dir)
        .expect("failed to read duplicate_id/")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .collect();

    assert!(
        entries.len() >= 2,
        "duplicate_id/ must contain at least 2 spec directories, found {}",
        entries.len()
    );

    for entry in &entries {
        let req = entry.path().join("requirements.md");
        assert!(
            req.exists(),
            "Missing requirements.md in {:?}",
            entry.path()
        );
    }
}

// Phase 0 Gate: each labeled issue's spec paths must correspond to existing fixtures
#[test]
fn test_labels_reference_existing_fixtures() {
    let path = fixture_path("labels.json");
    if !path.exists() {
        return; // covered by test_labels_json_loads
    }
    let content = fs::read_to_string(&path).unwrap();
    let label_file: LabelFile = serde_json::from_str(&content).unwrap();

    for issue in &label_file.issues {
        for spec_rel in &issue.specs {
            let spec_path = fixture_path(spec_rel).join("requirements.md");
            assert!(
                spec_path.exists(),
                "Label references {:?} but requirements.md not found",
                spec_path
            );
        }
    }
}
