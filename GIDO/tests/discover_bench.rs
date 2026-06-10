use serde::Deserialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
enum BenchIssueKind {
    DuplicateId,
    ConflictingSource,
    TierInconsistency,
    DeadlineMismatch,
}

#[derive(Debug, Deserialize)]
struct DiscoverLabel {
    #[allow(dead_code)] // used by future detector verdict checks
    kind: BenchIssueKind,
    specs: Vec<String>,
    #[allow(dead_code)] // human-readable label for debugging
    description: String,
}

#[derive(Debug, Deserialize)]
struct LabelFile {
    issues: Vec<DiscoverLabel>,
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
struct IssueKey {
    kind: BenchIssueKind,
    specs: BTreeSet<String>,
}

fn fixture_path(rel: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/discover")
        .join(rel)
}

fn load_labels() -> LabelFile {
    let content =
        fs::read_to_string(fixture_path("labels.json")).expect("failed to read labels.json");
    serde_json::from_str(&content).expect("labels.json is not valid JSON matching LabelFile schema")
}

fn normalize_spec_path(path: &str) -> String {
    let root = fixture_path("");
    let path = Path::new(path);
    let rel = path.strip_prefix(&root).unwrap_or(path);
    let spec_dir = if rel.file_name().and_then(|n| n.to_str()) == Some("requirements.md") {
        rel.parent().unwrap_or(rel)
    } else {
        rel
    };
    spec_dir.to_string_lossy().replace('\\', "/")
}

fn expected_key(label: &DiscoverLabel) -> IssueKey {
    IssueKey {
        kind: label.kind.clone(),
        specs: label.specs.iter().cloned().collect(),
    }
}

fn actual_kind(kind: &gido::discover::detect::IssueKind) -> BenchIssueKind {
    match kind {
        gido::discover::detect::IssueKind::DuplicateReqId => BenchIssueKind::DuplicateId,
        gido::discover::detect::IssueKind::ConflictingSource => BenchIssueKind::ConflictingSource,
        gido::discover::detect::IssueKind::TierInconsistency => BenchIssueKind::TierInconsistency,
        gido::discover::detect::IssueKind::DeadlineMismatch => BenchIssueKind::DeadlineMismatch,
    }
}

fn actual_key(issue: &gido::discover::detect::DetectedIssue) -> IssueKey {
    IssueKey {
        kind: actual_kind(&issue.kind),
        specs: issue
            .affected_specs
            .iter()
            .map(|s| normalize_spec_path(s))
            .collect(),
    }
}

// Phase 0 Gate: labels.json must exist and be parseable
#[test]
fn test_labels_json_loads() {
    let path = fixture_path("labels.json");
    assert!(path.exists(), "labels.json not found at {:?}", path);

    let parsed = load_labels();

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

// Phase 0/Core Gate: labeled fixtures must be measured against detector output.
#[test]
fn test_deterministic_detector_matches_labeled_fixtures() {
    let labels = load_labels();
    let index = gido::discover::index::SpecIndex::build(&fixture_path(""))
        .expect("failed to build discover fixture index");
    let detected = gido::discover::detect::detect_deterministic(&index);

    let expected: BTreeSet<IssueKey> = labels.issues.iter().map(expected_key).collect();
    let actual: BTreeSet<IssueKey> = detected.iter().map(actual_key).collect();
    let missing: Vec<_> = expected.difference(&actual).collect();
    let unexpected: Vec<_> = actual.difference(&expected).collect();

    let recall = if expected.is_empty() {
        1.0
    } else {
        (expected.len() - missing.len()) as f64 / expected.len() as f64
    };
    let false_positive_rate = if actual.is_empty() {
        0.0
    } else {
        unexpected.len() as f64 / actual.len() as f64
    };
    println!(
        "discover deterministic benchmark: recall={:.2}, false_positive_rate={:.2}, expected={}, actual={}",
        recall,
        false_positive_rate,
        expected.len(),
        actual.len()
    );

    assert!(
        missing.is_empty(),
        "detector missed labeled issues: {missing:#?}"
    );
    assert!(
        unexpected.is_empty(),
        "detector produced unlabeled issues: {unexpected:#?}"
    );
    assert!(
        detected
            .iter()
            .all(|issue| issue.detail.contains("requirements.md:")),
        "all deterministic fixture issues must cite requirements.md line evidence: {detected:#?}"
    );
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
