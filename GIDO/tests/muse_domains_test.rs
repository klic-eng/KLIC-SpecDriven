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
    let clusterer = DomainClusterer::new();

    let instincts = vec![
        Instinct::new("i1".to_string(), "testing".to_string(), "TDD".to_string(), 0.8),
        Instinct::new("i2".to_string(), "testing".to_string(), "Unit test".to_string(), 0.7),
        Instinct::new("i3".to_string(), "debugging".to_string(), "Debug".to_string(), 0.6),
    ];

    let clusters = clusterer.cluster(&instincts);

    assert!(clusters.contains_key(&Domain::Testing));
    assert!(clusters.contains_key(&Domain::Debugging));
    assert_eq!(clusters[&Domain::Testing].len(), 2);
}

#[test]
fn test_domain_evolution_ready() {
    let clusterer = DomainClusterer::new();

    let instincts = vec![
        Instinct::new("i1".to_string(), "testing".to_string(), "TDD".to_string(), 0.8),
        Instinct::new("i2".to_string(), "testing".to_string(), "Unit".to_string(), 0.7),
        Instinct::new("i3".to_string(), "testing".to_string(), "Mock".to_string(), 0.6),
        Instinct::new("i4".to_string(), "testing".to_string(), "Assert".to_string(), 0.7),
        Instinct::new("i5".to_string(), "testing".to_string(), "Coverage".to_string(), 0.8),
    ];

    let clusters = clusterer.cluster(&instincts);

    // 5개 본능, 평균 0.7+ → 진화 가능
    assert!(clusterer.is_evolution_ready(&Domain::Testing, &clusters));
}
