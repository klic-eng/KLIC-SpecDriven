use gido::sponte::mem::Memory;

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
        confirmed_facts: vec![
            "[R3] fact one".to_string(),
            "[R7] fact two".to_string(),
        ],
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
