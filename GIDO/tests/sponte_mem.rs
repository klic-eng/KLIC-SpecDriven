use gido::sponte::mem::{BeliefUpdate, HypothesisState, Memory, PruneConfig};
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
        confirmed_facts: vec!["[R3] fact one".to_string(), "[R7] fact two".to_string()],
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
    mem.active_hypotheses.push("캐시가 효과적일 것".to_string());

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
        strategy_skills: vec![],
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

// --- Task 7: Hypothesis state machine tests ---

#[test]
fn test_parse_hypothesis_states() {
    let mem = Memory::parse(
        r#"# Sponte Memory

## Confirmed Facts

## Active Hypotheses
- [proposed] 파티션 프루닝이 효과적일 것
- [testing:R8] 쿼리 재작성이 조인 순서보다 나을 것

## Rejected Hypotheses

## Bad Patterns (반복 방지)

## Useful Patterns (재활용)

## Open Questions
"#,
    )
    .unwrap();

    let states = mem.hypothesis_states();
    assert_eq!(states.len(), 2);
    assert_eq!(states[0].state, HypothesisState::Proposed);
    assert_eq!(states[0].text, "파티션 프루닝이 효과적일 것");
    assert_eq!(states[1].state, HypothesisState::Testing(8));
    assert_eq!(states[1].text, "쿼리 재작성이 조인 순서보다 나을 것");
}

#[test]
fn test_transition_proposed_to_testing() {
    let mut mem = Memory::default();
    mem.active_hypotheses
        .push("[proposed] 파티션 프루닝 테스트".to_string());

    mem.start_testing("파티션 프루닝 테스트", 5);

    assert_eq!(mem.active_hypotheses.len(), 1);
    assert!(mem.active_hypotheses[0].contains("[testing:R5]"));
    assert!(!mem.active_hypotheses[0].contains("[proposed]"));
}

#[test]
fn test_is_duplicate_testing_hypothesis() {
    let mut mem = Memory::default();
    mem.active_hypotheses
        .push("[testing:R8] 쿼리 재작성".to_string());

    assert!(mem.is_testing("쿼리 재작성"));
    assert!(!mem.is_testing("파티션 프루닝"));
}

#[test]
fn test_rejected_cannot_return_to_active() {
    let mem = Memory {
        rejected_hypotheses: vec!["[R2] 병렬 실행 효과 없음".to_string()],
        ..Memory::default()
    };

    assert!(mem.was_rejected("병렬 실행"));
    assert!(!mem.was_rejected("파티션 프루닝"));
}

#[test]
fn test_query_failures() {
    let mem = Memory {
        bad_patterns: vec![
            "[R3] 복합 인덱스 반복".to_string(),
            "[R6] 힌트 없이 옵티마이저 의존".to_string(),
        ],
        rejected_hypotheses: vec!["[R2] 병렬 실행 효과 없음".to_string()],
        ..Memory::default()
    };

    let failures = mem.query_failures();
    assert_eq!(failures.len(), 3); // 2 bad + 1 rejected
}

#[test]
fn test_query_confirmed() {
    let mem = Memory {
        confirmed_facts: vec!["[R3] fact one".to_string(), "[R7] fact two".to_string()],
        ..Memory::default()
    };

    let confirmed = mem.query_confirmed();
    assert_eq!(confirmed.len(), 2);
}

#[test]
fn test_query_hypotheses_by_state() {
    let mem = Memory {
        active_hypotheses: vec![
            "[proposed] hyp A".to_string(),
            "[testing:R5] hyp B".to_string(),
            "[proposed] hyp C".to_string(),
        ],
        ..Memory::default()
    };

    let proposed = mem.query_hypotheses_by_state("proposed");
    assert_eq!(proposed.len(), 2);

    let testing = mem.query_hypotheses_by_state("testing");
    assert_eq!(testing.len(), 1);
}

// --- Pruning tests ---

#[test]
fn test_prune_below_soft_threshold() {
    let mut mem = Memory::default();
    mem.confirmed_facts.push("fact 1".to_string());
    let config = PruneConfig::default();
    let (pruned, warning) = mem.prune_if_needed(&config);
    assert!(!pruned);
    assert!(warning.is_none());
}

#[test]
fn test_prune_hard_threshold_trims_rejected() {
    let mut mem = Memory::default();
    // Add 50 rejected hypotheses to push over threshold
    for i in 0..50 {
        mem.rejected_hypotheses.push(format!(
            "[R{}] hypothesis {} with lots of detail to pad the line count so we exceed the threshold easily enough",
            i, i
        ));
    }
    // Also add many bad patterns
    for i in 0..30 {
        mem.bad_patterns
            .push(format!("[R{}] bad pattern {}", i, i));
    }
    let config = PruneConfig {
        soft_threshold: 10,
        hard_threshold: 20,
    };
    let (pruned, warning) = mem.prune_if_needed(&config);
    assert!(pruned);
    assert!(warning.is_some());
    assert!(mem.rejected_hypotheses.len() <= 10);
}

#[test]
fn test_prune_deduplicates_bad_patterns() {
    let mut mem = Memory::default();
    mem.bad_patterns.push("[R1] same pattern".to_string());
    mem.bad_patterns.push("[R2] same pattern".to_string());
    mem.bad_patterns
        .push("[R3] different pattern".to_string());
    // Force over threshold
    for i in 0..50 {
        mem.rejected_hypotheses
            .push(format!("rejected {} padding", i));
    }
    let config = PruneConfig {
        soft_threshold: 10,
        hard_threshold: 20,
    };
    mem.prune_if_needed(&config);
    // Should have 2 unique patterns, not 3
    assert_eq!(mem.bad_patterns.len(), 2);
}

#[test]
fn test_prune_soft_threshold_warning() {
    let mut mem = Memory::default();
    for i in 0..20 {
        mem.confirmed_facts
            .push(format!("confirmed fact {} with detail", i));
    }
    let config = PruneConfig {
        soft_threshold: 10,
        hard_threshold: 200,
    };
    let (pruned, warning) = mem.prune_if_needed(&config);
    assert!(!pruned);
    assert!(warning.is_some());
    assert!(warning.unwrap().contains("approaching limit"));
}
