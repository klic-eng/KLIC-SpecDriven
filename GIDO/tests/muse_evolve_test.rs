//! Evolution Generator tests

use gido::muse::evolve::{EvolutionGenerator, EvolutionProposal};
use gido::muse::domains::{Domain, DomainClusterer};
use gido::muse::instincts::Instinct;

#[test]
fn test_evolution_proposal_creation() {
    let proposal = EvolutionProposal {
        domain: Domain::Testing,
        instinct_count: 5,
        avg_confidence: 0.75,
        suggested_skill_name: "Testing Workflow".to_string(),
        suggested_actions: vec![],
        instincts: vec![],
    };

    assert_eq!(proposal.domain, Domain::Testing);
    assert_eq!(proposal.instinct_count, 5);
}

#[test]
fn test_evolution_generator() {
    let generator = EvolutionGenerator::new();

    let instincts = vec![
        Instinct::new("i1".to_string(), "testing".to_string(), "TDD".to_string(), 0.8),
        Instinct::new("i2".to_string(), "testing".to_string(), "Unit".to_string(), 0.7),
        Instinct::new("i3".to_string(), "testing".to_string(), "Mock".to_string(), 0.7),
        Instinct::new("i4".to_string(), "testing".to_string(), "Assert".to_string(), 0.7),
        Instinct::new("i5".to_string(), "testing".to_string(), "Coverage".to_string(), 0.8),
    ];

    let proposals = generator.generate(&instincts);

    assert_eq!(proposals.len(), 1);
    assert_eq!(proposals[0].domain, Domain::Testing);
}

#[test]
fn test_evolution_not_ready() {
    let generator = EvolutionGenerator::new();

    let instincts = vec![
        Instinct::new("i1".to_string(), "testing".to_string(), "TDD".to_string(), 0.8),
        // Only 1 instinct, not enough for evolution
    ];

    let proposals = generator.generate(&instincts);

    assert_eq!(proposals.len(), 0);
}
