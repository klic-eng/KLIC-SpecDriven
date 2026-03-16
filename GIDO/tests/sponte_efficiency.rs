use gido::sponte::efficiency;
use gido::sponte::mem::Memory;

#[test]
fn test_reasoning_quality_all_tagged() {
    let mem = Memory {
        confirmed_facts: vec![
            "[R1] fact one".to_string(),
            "[R3] fact two".to_string(),
        ],
        ..Memory::default()
    };

    // Hypothesis text references [R1] and [R3]
    let hypothesis_text = "Based on [R1] and [R3], we should try X";
    let quality = efficiency::reasoning_quality(hypothesis_text, &mem);
    assert!((quality - 1.0).abs() < 0.001); // 2/2 tags matched
}

#[test]
fn test_reasoning_quality_partial() {
    let mem = Memory {
        confirmed_facts: vec![
            "[R1] fact one".to_string(),
            "[R3] fact two".to_string(),
        ],
        ..Memory::default()
    };

    let hypothesis_text = "Based on [R1], we should try X";
    let quality = efficiency::reasoning_quality(hypothesis_text, &mem);
    assert!((quality - 0.5).abs() < 0.001); // 1/2 available tags referenced
}

#[test]
fn test_reasoning_quality_no_tags() {
    let mem = Memory {
        confirmed_facts: vec!["[R1] fact".to_string()],
        ..Memory::default()
    };

    let hypothesis_text = "Just guessing here";
    let quality = efficiency::reasoning_quality(hypothesis_text, &mem);
    assert!((quality - 0.0).abs() < 0.001);
}

#[test]
fn test_reasoning_quality_empty_mem() {
    let mem = Memory::default();
    let hypothesis_text = "No tags to reference";
    let quality = efficiency::reasoning_quality(hypothesis_text, &mem);
    assert!((quality - 1.0).abs() < 0.001); // no tags to reference → not penalized
}

#[test]
fn test_wasted_attempts() {
    let bad_patterns = vec![
        "복합 인덱스 반복".to_string(),
        "캐시 전략".to_string(),
    ];

    let recent_descriptions = vec![
        "Add composite index".to_string(),    // matches "복합 인덱스"? No (different language)
        "복합 인덱스 추가".to_string(),         // matches
        "파티션 프루닝 시도".to_string(),       // no match
    ];

    let wasted = efficiency::wasted_attempts(&recent_descriptions, &bad_patterns);
    assert_eq!(wasted, 1); // "복합 인덱스 추가" matches "복합 인덱스 반복"
}

#[test]
fn test_belief_changes() {
    let mem = Memory {
        confirmed_facts: vec![
            "[R1] old".to_string(),
            "[R4] new fact".to_string(),
        ],
        rejected_hypotheses: vec![
            "[R4] rejected one".to_string(),
        ],
        bad_patterns: vec![
            "[R3] old pattern".to_string(),
        ],
        ..Memory::default()
    };

    let changes = efficiency::belief_changes(&mem, 4);
    assert_eq!(changes, 2); // [R4] appears in confirmed + rejected
}
