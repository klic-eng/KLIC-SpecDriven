//! Domain Clustering tests

#[allow(deprecated)]
use gido::muse::domains::{Domain, DomainClusterer};
use gido::muse::domains::{InstinctCategory, InstinctClusterer};
use gido::muse::instincts::Instinct;

#[allow(deprecated)]
#[test]
fn test_deprecated_aliases_compile() {
    // Verify deprecated type aliases still work
    let _: Domain = InstinctCategory::Testing;
    let _clusterer: DomainClusterer = InstinctClusterer::new();
}

#[test]
fn test_domain_from_keyword() {
    assert_eq!(
        InstinctCategory::from_keyword("test"),
        InstinctCategory::Testing
    );
    assert_eq!(
        InstinctCategory::from_keyword("debug"),
        InstinctCategory::Debugging
    );
    assert_eq!(
        InstinctCategory::from_keyword("refactor"),
        InstinctCategory::Refactoring
    );
    assert_eq!(
        InstinctCategory::from_keyword("unknown"),
        InstinctCategory::Other
    );
}

#[test]
fn test_cluster_by_domain() {
    // Use clusterer with low threshold for testing purposes
    let clusterer = InstinctClusterer::new().with_min_confidence(0.5);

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

    assert!(clusters.contains_key(&InstinctCategory::Testing));
    assert!(clusters.contains_key(&InstinctCategory::Debugging));
    assert_eq!(clusters[&InstinctCategory::Testing].len(), 2);
}

#[test]
fn test_domain_evolution_ready() {
    // Use clusterer with low threshold for testing purposes
    let clusterer = InstinctClusterer::new().with_min_confidence(0.5);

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
    assert!(clusterer.is_evolution_ready(&InstinctCategory::Testing, &clusters, None));
}

#[test]
fn test_spec_deficiency_domain_from_keyword() {
    assert_eq!(
        InstinctCategory::from_keyword("deficiency"),
        InstinctCategory::SpecDeficiency
    );
    assert_eq!(
        InstinctCategory::from_keyword("gap"),
        InstinctCategory::SpecDeficiency
    );
    assert_eq!(
        InstinctCategory::from_keyword("missing requirement"),
        InstinctCategory::SpecDeficiency
    );
    assert_eq!(
        InstinctCategory::from_keyword("diotima"),
        InstinctCategory::SpecDeficiency
    );
}

#[test]
fn test_spec_deficiency_domain_display() {
    assert_eq!(
        format!("{}", InstinctCategory::SpecDeficiency),
        "spec-deficiency"
    );
}

#[test]
fn test_new_variants_from_keyword() {
    assert_eq!(
        InstinctCategory::from_keyword("architecture"),
        InstinctCategory::Architecture
    );
    assert_eq!(
        InstinctCategory::from_keyword("frontend component"),
        InstinctCategory::Frontend
    );
    assert_eq!(
        InstinctCategory::from_keyword("api endpoint"),
        InstinctCategory::Api
    );
    assert_eq!(
        InstinctCategory::from_keyword("llm provider"),
        InstinctCategory::Llm
    );
    assert_eq!(
        InstinctCategory::from_keyword("compliance check"),
        InstinctCategory::Compliance
    );
    assert_eq!(
        InstinctCategory::from_keyword("devops pipeline"),
        InstinctCategory::DevOps
    );
    assert_eq!(
        InstinctCategory::from_keyword("template rendering"),
        InstinctCategory::TemplateDesign
    );
    assert_eq!(
        InstinctCategory::from_keyword("agent orchestration"),
        InstinctCategory::AgentDesign
    );
    assert_eq!(
        InstinctCategory::from_keyword("learning system"),
        InstinctCategory::Learning
    );
    assert_eq!(
        InstinctCategory::from_keyword("string manipulation"),
        InstinctCategory::StringHandling
    );
    assert_eq!(
        InstinctCategory::from_keyword("hook handler"),
        InstinctCategory::Hooks
    );
    assert_eq!(
        InstinctCategory::from_keyword("json serialization"),
        InstinctCategory::Serialization
    );
}
