use gido::sponte::mem::{BeliefUpdate, Memory};
use std::fs;
use tempfile::TempDir;

// --- Task 1: Parser tests ---

#[test]
fn test_parse_mem_md() {
    let content = r#"# Sponte Memory

## Confirmed Facts
- [R3] 인덱스 힌트 추가 시 30% 감소
- [R7] 캐시 전략 효과 없음

## Active Hypotheses
- 쿼리 재작성이 효과적일 것 (R8에서 테스트 예정)

## Rejected Hypotheses
- [R2] 병렬 실행 효과 없음 (DISCARD, delta=-2%)

## Bad Patterns (반복 방지)
- 복합 인덱스 반복 시도 → 3회 연속 DISCARD

## Useful Patterns (재활용)
- CTE 변환이 일관되게 +5~8%

## Open Questions
- 파티션 프루닝과 인덱스 힌트 조합?
"#;

    let mem = Memory::parse(content).unwrap();
    assert_eq!(mem.confirmed_facts.len(), 2);
    assert_eq!(mem.active_hypotheses.len(), 1);
    assert_eq!(mem.rejected_hypotheses.len(), 1);
    assert_eq!(mem.bad_patterns.len(), 1);
    assert_eq!(mem.useful_patterns.len(), 1);
    assert_eq!(mem.open_questions.len(), 1);
    assert!(mem.confirmed_facts[0].contains("[R3]"));
}

#[test]
fn test_parse_empty_mem_md() {
    let content = r#"# Sponte Memory

## Confirmed Facts

## Active Hypotheses

## Rejected Hypotheses

## Bad Patterns (반복 방지)

## Useful Patterns (재활용)

## Open Questions
"#;

    let mem = Memory::parse(content).unwrap();
    assert_eq!(mem.confirmed_facts.len(), 0);
    assert_eq!(mem.bad_patterns.len(), 0);
}

#[test]
fn test_extract_round_tags() {
    let mem = Memory {
        confirmed_facts: vec![
            "[R3] fact one".to_string(),
            "[R7] fact two".to_string(),
        ],
        rejected_hypotheses: vec!["[R2] rejected one".to_string()],
        ..Memory::default()
    };

    let tags = mem.all_round_tags();
    assert!(tags.contains(&3));
    assert!(tags.contains(&7));
    assert!(tags.contains(&2));
    assert_eq!(tags.len(), 3);
}

// --- Task 2: Belief Update + serialize tests ---

#[test]
fn test_belief_update_keep() {
    let mut mem = Memory::default();
    mem.active_hypotheses
        .push("파티션 프루닝이 유효할 것".to_string());

    mem.apply_update(BeliefUpdate::Keep {
        round: 4,
        description: "파티션 프루닝 단독으로 유효".to_string(),
        from_active: Some("파티션 프루닝이 유효할 것".to_string()),
    });

    assert_eq!(mem.confirmed_facts.len(), 1);
    assert!(mem.confirmed_facts[0].contains("[R4]"));
    assert_eq!(mem.active_hypotheses.len(), 0); // moved out
}

#[test]
fn test_belief_update_discard() {
    let mut mem = Memory::default();
    mem.active_hypotheses
        .push("캐시가 효과적일 것".to_string());

    mem.apply_update(BeliefUpdate::Discard {
        round: 5,
        description: "캐시 전략 효과 없음".to_string(),
        from_active: Some("캐시가 효과적일 것".to_string()),
    });

    assert_eq!(mem.rejected_hypotheses.len(), 1);
    assert!(mem.rejected_hypotheses[0].contains("[R5]"));
    assert_eq!(mem.active_hypotheses.len(), 0);
}

#[test]
fn test_belief_update_crash() {
    let mut mem = Memory::default();

    mem.apply_update(BeliefUpdate::Crash {
        round: 6,
        pattern: "복합 인덱스 반복 시도".to_string(),
    });

    assert_eq!(mem.bad_patterns.len(), 1);
    assert!(mem.bad_patterns[0].contains("[R6]"));
}

#[test]
fn test_serialize_mem_md() {
    let mem = Memory {
        confirmed_facts: vec!["[R3] fact one".to_string()],
        active_hypotheses: vec!["hypothesis A".to_string()],
        rejected_hypotheses: vec!["[R2] rejected".to_string()],
        bad_patterns: vec!["bad pattern X".to_string()],
        useful_patterns: vec!["useful pattern Y".to_string()],
        open_questions: vec!["question Z".to_string()],
    };

    let output = mem.to_markdown();
    assert!(output.contains("## Confirmed Facts"));
    assert!(output.contains("- [R3] fact one"));
    assert!(output.contains("## Bad Patterns"));
    assert!(output.contains("- bad pattern X"));

    // Round-trip: parse back
    let parsed = Memory::parse(&output).unwrap();
    assert_eq!(parsed.confirmed_facts.len(), 1);
    assert_eq!(parsed.bad_patterns.len(), 1);
}

#[test]
fn test_save_and_reload_mem_md() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("mem.md");

    let mut mem = Memory::default();
    mem.apply_update(BeliefUpdate::Keep {
        round: 1,
        description: "first confirmed fact".to_string(),
        from_active: None,
    });

    mem.save(&path).unwrap();

    // Verify file exists
    assert!(fs::metadata(&path).is_ok());

    let reloaded = Memory::load(&path).unwrap();
    assert_eq!(reloaded.confirmed_facts.len(), 1);
    assert!(reloaded.confirmed_facts[0].contains("[R1]"));
}
