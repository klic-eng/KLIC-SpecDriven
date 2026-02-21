//! Domain Clustering tests

use gido::muse::domains::{Domain, DomainClusterer};
use gido::muse::instincts::Instinct;

#[test]
fn test_domain_from_keyword() {
    assert_eq!(Domain::from_keyword("test"), Domain::Testing);
    assert_eq!(Domain::from_keyword("debug"), Domain::Debugging);
    assert_eq!(Domain::from_keyword("refactor"), Domain::Other); // refactor doesn't match any specific pattern
    assert_eq!(Domain::from_keyword("unknown"), Domain::Other);
}

#[test]
fn test_cluster_by_domain() {
    // Use clusterer with low threshold for testing purposes
    let clusterer = DomainClusterer::new().with_min_confidence(0.5);

    let instincts = vec![
        Instinct::new(
            "i1".to_string(),
            "testing".to_string(),
            "TDD".to_string(),
            0.8,
        ),
        Instinct::new(
            "i2".to_string(),
            "testing".to_string(),
            "Unit test".to_string(),
            0.7,
        ),
        Instinct::new(
            "i3".to_string(),
            "debugging".to_string(),
            "Debug".to_string(),
            0.6,
        ),
    ];

    let clusters = clusterer.cluster(&instincts);

    assert!(clusters.contains_key(&Domain::Testing));
    assert!(clusters.contains_key(&Domain::Debugging));
    assert_eq!(clusters[&Domain::Testing].len(), 2);
}

#[test]
fn test_domain_evolution_ready() {
    // Use clusterer with low threshold for testing purposes
    let clusterer = DomainClusterer::new().with_min_confidence(0.5);

    // Create instincts with high occurrences to meet evolution threshold (500+)
    let mut instincts = vec![
        Instinct::new(
            "i1".to_string(),
            "testing".to_string(),
            "TDD".to_string(),
            0.95,
        ),
        Instinct::new(
            "i2".to_string(),
            "testing".to_string(),
            "Unit".to_string(),
            0.96,
        ),
        Instinct::new(
            "i3".to_string(),
            "testing".to_string(),
            "Mock".to_string(),
            0.97,
        ),
        Instinct::new(
            "i4".to_string(),
            "testing".to_string(),
            "Assert".to_string(),
            0.98,
        ),
        Instinct::new(
            "i5".to_string(),
            "testing".to_string(),
            "Coverage".to_string(),
            0.99,
        ),
    ];

    // Set occurrences to meet the 500 threshold
    for instinct in &mut instincts {
        instinct.occurrences = 600;
    }

    let clusters = clusterer.cluster(&instincts);

    // 5개 본능, 500+ 발생, 95%+ 신뢰도 → 진화 가능
    assert!(clusterer.is_evolution_ready(&Domain::Testing, &clusters));
}

#[test]
fn test_spec_deficiency_domain_from_keyword() {
    assert_eq!(Domain::from_keyword("deficiency"), Domain::SpecDeficiency);
    assert_eq!(Domain::from_keyword("gap"), Domain::SpecDeficiency);
    assert_eq!(
        Domain::from_keyword("missing requirement"),
        Domain::SpecDeficiency
    );
    assert_eq!(Domain::from_keyword("diotima"), Domain::SpecDeficiency);
}

#[test]
fn test_spec_deficiency_domain_display() {
    assert_eq!(format!("{}", Domain::SpecDeficiency), "spec-deficiency");
}
