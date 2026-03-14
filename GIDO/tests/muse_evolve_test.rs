//! Evolution Generator tests

use gido::muse::domains::{InstinctCategory, InstinctClusterer};
use gido::muse::evolve::{EvolutionGenerator, EvolutionProposal};
use gido::muse::instincts::Instinct;

#[test]
fn test_evolution_proposal_creation() {
    let proposal = EvolutionProposal {
        domain: InstinctCategory::Testing,
        instinct_count: 5,
        avg_confidence: 0.75,
        suggested_skill_name: "Testing Workflow".to_string(),
        suggested_actions: vec![],
        instincts: vec![],
    };

    assert_eq!(proposal.domain, InstinctCategory::Testing);
    assert_eq!(proposal.instinct_count, 5);
}

#[test]
fn test_evolution_generator() {
    // Use generator with low threshold for testing purposes
    let mut generator = EvolutionGenerator::new();
    generator.clusterer = InstinctClusterer::new().with_min_confidence(0.5);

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

    let proposals = generator.generate(&instincts);

    assert_eq!(proposals.len(), 1);
    assert_eq!(proposals[0].domain, InstinctCategory::Testing);
}

#[test]
fn test_evolution_not_ready() {
    let generator = EvolutionGenerator::new();

    let instincts = vec![
        Instinct::new(
            "i1".to_string(),
            "testing".to_string(),
            "TDD".to_string(),
            0.8,
        ),
        // Only 1 instinct, not enough for evolution
    ];

    let proposals = generator.generate(&instincts);

    assert_eq!(proposals.len(), 0);
}
