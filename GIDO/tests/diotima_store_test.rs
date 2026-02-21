use gido::diotima::store::DeficiencyStore;
use gido::diotima::types::*;
use tempfile::TempDir;

#[test]
fn test_append_and_load_events() {
    let tmp = TempDir::new().unwrap();
    let store = DeficiencyStore::new(tmp.path().to_path_buf());

    let event = StoredDeficiencyEvent {
        event_id: "evt-001".into(),
        spec_name: "auth".into(),
        event_type: DeficiencyEventType::Discovered,
        deficiency: Deficiency {
            id: "DEF-G-SFR-AUTH-001".into(),
            layer: DiotimaLayer::Functional,
            category: "G-SFR".into(),
            description: "인증 기능 미구현".into(),
            severity: DeficiencySeverity::Must,
            status: DeficiencyStatus::Open,
            discovered_at: chrono::Utc::now(),
            resolved_at: None,
        },
        layer: DiotimaLayer::Functional,
        timestamp: chrono::Utc::now(),
        cycle: 1,
    };

    store.append_event(&event).unwrap();
    let events = store.load_events("auth").unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event_id, "evt-001");
}

#[test]
fn test_load_events_empty_when_no_file() {
    let tmp = TempDir::new().unwrap();
    let store = DeficiencyStore::new(tmp.path().to_path_buf());

    let events = store.load_events("nonexistent").unwrap();
    assert!(events.is_empty());
}

#[test]
fn test_load_events_filters_by_spec() {
    let tmp = TempDir::new().unwrap();
    let store = DeficiencyStore::new(tmp.path().to_path_buf());

    store
        .append_event(&make_event(
            "e1",
            "auth",
            DeficiencyEventType::Discovered,
            "D1",
        ))
        .unwrap();
    store
        .append_event(&make_event(
            "e2",
            "payments",
            DeficiencyEventType::Discovered,
            "D2",
        ))
        .unwrap();
    store
        .append_event(&make_event(
            "e3",
            "auth",
            DeficiencyEventType::Discovered,
            "D3",
        ))
        .unwrap();

    let auth_events = store.load_events("auth").unwrap();
    assert_eq!(auth_events.len(), 2);

    let pay_events = store.load_events("payments").unwrap();
    assert_eq!(pay_events.len(), 1);
}

#[test]
fn test_load_all_events() {
    let tmp = TempDir::new().unwrap();
    let store = DeficiencyStore::new(tmp.path().to_path_buf());

    store
        .append_event(&make_event(
            "e1",
            "auth",
            DeficiencyEventType::Discovered,
            "D1",
        ))
        .unwrap();
    store
        .append_event(&make_event(
            "e2",
            "payments",
            DeficiencyEventType::Discovered,
            "D2",
        ))
        .unwrap();

    let all = store.load_all_events().unwrap();
    assert_eq!(all.len(), 2);
}

#[test]
fn test_rebuild_current_from_history() {
    let tmp = TempDir::new().unwrap();
    let store = DeficiencyStore::new(tmp.path().to_path_buf());

    store
        .append_event(&make_event(
            "evt-1",
            "spec",
            DeficiencyEventType::Discovered,
            "DEF-1",
        ))
        .unwrap();
    store
        .append_event(&make_event(
            "evt-2",
            "spec",
            DeficiencyEventType::Discovered,
            "DEF-2",
        ))
        .unwrap();
    store
        .append_event(&make_event(
            "evt-3",
            "spec",
            DeficiencyEventType::Resolved,
            "DEF-1",
        ))
        .unwrap();

    let current = store.rebuild_current("spec").unwrap();
    assert_eq!(current.len(), 1);
    assert_eq!(current[0].id, "DEF-2");
}

#[test]
fn test_rebuild_current_escalated_stays_open() {
    let tmp = TempDir::new().unwrap();
    let store = DeficiencyStore::new(tmp.path().to_path_buf());

    store
        .append_event(&make_event(
            "e1",
            "spec",
            DeficiencyEventType::Discovered,
            "D1",
        ))
        .unwrap();
    store
        .append_event(&make_event(
            "e2",
            "spec",
            DeficiencyEventType::Escalated,
            "D1",
        ))
        .unwrap();

    let current = store.rebuild_current("spec").unwrap();
    assert_eq!(current.len(), 1, "escalated deficiency should remain open");
}

#[test]
fn test_get_cycle_info() {
    let tmp = TempDir::new().unwrap();
    let store = DeficiencyStore::new(tmp.path().to_path_buf());

    store
        .append_event(&make_event_with_cycle(
            "e1",
            "spec",
            DeficiencyEventType::Discovered,
            "D1",
            1,
        ))
        .unwrap();
    store
        .append_event(&make_event_with_cycle(
            "e2",
            "spec",
            DeficiencyEventType::Resolved,
            "D1",
            1,
        ))
        .unwrap();
    store
        .append_event(&make_event_with_cycle(
            "e3",
            "spec",
            DeficiencyEventType::Escalated,
            "D2",
            1,
        ))
        .unwrap();

    let cycle = store.get_current_cycle("spec").unwrap();
    assert_eq!(cycle.cycle_number, 1);
    assert_eq!(cycle.resolved_count, 1);
    assert_eq!(cycle.escalated_count, 1);
}

#[test]
fn test_get_cycle_picks_latest() {
    let tmp = TempDir::new().unwrap();
    let store = DeficiencyStore::new(tmp.path().to_path_buf());

    store
        .append_event(&make_event_with_cycle(
            "e1",
            "spec",
            DeficiencyEventType::Discovered,
            "D1",
            1,
        ))
        .unwrap();
    store
        .append_event(&make_event_with_cycle(
            "e2",
            "spec",
            DeficiencyEventType::Discovered,
            "D2",
            2,
        ))
        .unwrap();

    let cycle = store.get_current_cycle("spec").unwrap();
    assert_eq!(cycle.cycle_number, 2);
}

#[test]
fn test_should_suggest_maintenance_diminishing_returns() {
    let cycles = vec![make_cycle(1, 10), make_cycle(2, 5), make_cycle(3, 2)];
    assert!(DeficiencyStore::should_suggest_maintenance(&cycles));
}

#[test]
fn test_should_not_suggest_maintenance_when_improving() {
    let cycles = vec![make_cycle(1, 2), make_cycle(2, 5), make_cycle(3, 8)];
    assert!(!DeficiencyStore::should_suggest_maintenance(&cycles));
}

#[test]
fn test_should_not_suggest_maintenance_too_few_cycles() {
    let cycles = vec![make_cycle(1, 10), make_cycle(2, 5)];
    assert!(!DeficiencyStore::should_suggest_maintenance(&cycles));
}

#[test]
fn test_max_cycles_reached() {
    assert!(!DeficiencyStore::max_cycles_reached(3));
    assert!(DeficiencyStore::max_cycles_reached(5));
    assert!(DeficiencyStore::max_cycles_reached(6));
}

// --- Test helpers ---

fn make_event(
    eid: &str,
    spec: &str,
    etype: DeficiencyEventType,
    def_id: &str,
) -> StoredDeficiencyEvent {
    make_event_with_cycle(eid, spec, etype, def_id, 1)
}

fn make_event_with_cycle(
    eid: &str,
    spec: &str,
    etype: DeficiencyEventType,
    def_id: &str,
    cycle: u32,
) -> StoredDeficiencyEvent {
    StoredDeficiencyEvent {
        event_id: eid.into(),
        spec_name: spec.into(),
        event_type: etype,
        deficiency: Deficiency {
            id: def_id.into(),
            layer: DiotimaLayer::Functional,
            category: "G-SFR".into(),
            description: "test".into(),
            severity: DeficiencySeverity::Must,
            status: DeficiencyStatus::Open,
            discovered_at: chrono::Utc::now(),
            resolved_at: None,
        },
        layer: DiotimaLayer::Functional,
        timestamp: chrono::Utc::now(),
        cycle,
    }
}

fn make_cycle(num: u32, resolved: usize) -> ErosCycleSummary {
    ErosCycleSummary {
        spec_name: "spec".into(),
        cycle_number: num,
        started_at: chrono::Utc::now(),
        current_layer: DiotimaLayer::Functional,
        resolved_count: resolved,
        escalated_count: 0,
        total_deficiencies: resolved + 2,
    }
}
