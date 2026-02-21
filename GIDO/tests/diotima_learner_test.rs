use gido::diotima::learner::DeficiencyLearner;
use gido::diotima::types::*;

#[test]
fn test_learn_frequent_layer_deficiency() {
    let events = vec![
        make_discovered("spec-1", DiotimaLayer::Security, "G-SER"),
        make_discovered("spec-2", DiotimaLayer::Security, "G-SER"),
        make_discovered("spec-3", DiotimaLayer::Security, "G-SER"),
        make_discovered("spec-4", DiotimaLayer::Security, "G-SER"),
        make_discovered("spec-5", DiotimaLayer::Functional, "G-SFR"),
    ];

    let learner = DeficiencyLearner::new();
    let instincts = learner.learn_from_events(&events);

    assert!(!instincts.is_empty());
    let security_instinct = instincts.iter().find(|i| i.action.contains("G-SER"));
    assert!(security_instinct.is_some());
    assert!(security_instinct.unwrap().confidence >= 0.7);
}

#[test]
fn test_no_instinct_for_rare_patterns() {
    let events = vec![make_discovered(
        "spec-1",
        DiotimaLayer::Compliance,
        "G-STR",
    )];

    let learner = DeficiencyLearner::new();
    let instincts = learner.learn_from_events(&events);
    assert!(instincts.is_empty());
}

#[test]
fn test_no_instincts_for_empty_events() {
    let learner = DeficiencyLearner::new();
    let instincts = learner.learn_from_events(&[]);
    assert!(instincts.is_empty());
}

#[test]
fn test_resolved_events_ignored() {
    let mut events = vec![
        make_discovered("spec-1", DiotimaLayer::Security, "G-SER"),
        make_discovered("spec-2", DiotimaLayer::Security, "G-SER"),
        make_discovered("spec-3", DiotimaLayer::Security, "G-SER"),
    ];
    // Add resolved events - should not affect the count
    events.push(make_event(
        "spec-1",
        DiotimaLayer::Security,
        "G-SER",
        DeficiencyEventType::Resolved,
    ));

    let learner = DeficiencyLearner::new();
    let instincts = learner.learn_from_events(&events);
    assert_eq!(instincts.len(), 1); // Still just the one security pattern
}

#[test]
fn test_instincts_sorted_by_confidence() {
    let events = vec![
        // 4/5 specs have Security deficiency
        make_discovered("spec-1", DiotimaLayer::Security, "G-SER"),
        make_discovered("spec-2", DiotimaLayer::Security, "G-SER"),
        make_discovered("spec-3", DiotimaLayer::Security, "G-SER"),
        make_discovered("spec-4", DiotimaLayer::Security, "G-SER"),
        // 3/5 specs have Functional deficiency
        make_discovered("spec-1", DiotimaLayer::Functional, "G-SFR"),
        make_discovered("spec-2", DiotimaLayer::Functional, "G-SFR"),
        make_discovered("spec-5", DiotimaLayer::Functional, "G-SFR"),
    ];

    let learner = DeficiencyLearner::new();
    let instincts = learner.learn_from_events(&events);

    assert_eq!(instincts.len(), 2);
    assert!(instincts[0].confidence >= instincts[1].confidence);
}

// --- Test helpers ---

fn make_discovered(
    spec: &str,
    layer: DiotimaLayer,
    category: &str,
) -> StoredDeficiencyEvent {
    make_event(spec, layer, category, DeficiencyEventType::Discovered)
}

fn make_event(
    spec: &str,
    layer: DiotimaLayer,
    category: &str,
    event_type: DeficiencyEventType,
) -> StoredDeficiencyEvent {
    StoredDeficiencyEvent {
        event_id: format!("evt-{}-{}", spec, layer.order()),
        spec_name: spec.into(),
        event_type,
        deficiency: Deficiency {
            id: format!("DEF-{}-{}", spec, layer.order()),
            layer,
            category: category.into(),
            description: "test deficiency".into(),
            severity: DeficiencySeverity::Must,
            status: DeficiencyStatus::Open,
            discovered_at: chrono::Utc::now(),
            resolved_at: None,
        },
        layer,
        timestamp: chrono::Utc::now(),
        cycle: 1,
    }
}
