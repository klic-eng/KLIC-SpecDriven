use gido::sponte::dispatch::{
    build_modus_prompt, parse_modus_decision, pick_perspective, ModusDecision,
};
use gido::sponte::mem::Memory;

// --- pick_perspective tests ---

#[test]
fn test_pick_perspective_cycling() {
    let p0 = pick_perspective(0);
    let p6 = pick_perspective(6);
    assert_eq!(p0, p6, "round 0 and 6 should get the same perspective");

    let p1 = pick_perspective(1);
    assert_ne!(p0, p1, "consecutive rounds should differ");

    let p5 = pick_perspective(5);
    assert_ne!(p1, p5, "round 1 and 5 should differ");
}

#[test]
fn test_pick_perspective_returns_valid() {
    let valid = [
        "Security",
        "Performance",
        "Maintainability",
        "UX",
        "Edge Cases",
        "Domain Logic",
    ];
    for round in 0..=20 {
        let p = pick_perspective(round);
        assert!(
            valid.contains(&p),
            "round {round} got invalid perspective: {p}"
        );
    }
}

// --- build_modus_prompt tests ---

#[test]
fn test_build_modus_prompt_includes_perspective() {
    let hypothesis = "- What: Add cache to main.rs\n- Why: [R1] evidence";
    let program_md = "## 목표\n최적화";
    let mem = Memory::default();

    let prompt = build_modus_prompt(hypothesis, program_md, &mem.to_markdown(), "Security", 3);

    assert!(prompt.contains("Security"));
    assert!(prompt.contains("Round 3"));
    assert!(prompt.contains("APPROVE"));
    assert!(prompt.contains("REVISE"));
    assert!(prompt.contains("REJECT"));
    assert!(prompt.contains("### Decision"));
    assert!(prompt.contains("### Reasoning"));
}

#[test]
fn test_build_modus_prompt_includes_hypothesis() {
    let hypothesis = "- What: Refactor auth module\n- Expected: +15%";
    let prompt = build_modus_prompt(hypothesis, "program", "mem", "Performance", 1);

    assert!(prompt.contains("Refactor auth module"));
    assert!(prompt.contains("+15%"));
}

#[test]
fn test_build_modus_prompt_includes_mem_summary() {
    let mut mem = Memory::default();
    mem.confirmed_facts
        .push("[R1] caching works".to_string());
    mem.bad_patterns
        .push("global state".to_string());

    let prompt = build_modus_prompt("hyp", "prog", &mem.to_markdown(), "UX", 2);

    assert!(prompt.contains("caching works"));
    assert!(prompt.contains("global state"));
}

// --- parse_modus_decision tests ---

#[test]
fn test_parse_modus_approve() {
    let output = "### Decision\nAPPROVE\n\n### Reasoning\n가설이 명확하고 검증 가능합니다.\n";

    let decision = parse_modus_decision(output).unwrap();
    assert_eq!(decision, ModusDecision::Approve);
}

#[test]
fn test_parse_modus_approve_case_insensitive() {
    let output = "### Decision\napprove\n\n### Reasoning\nOK\n";
    let decision = parse_modus_decision(output).unwrap();
    assert_eq!(decision, ModusDecision::Approve);
}

#[test]
fn test_parse_modus_reject() {
    let output = "### Decision\nREJECT\n\n### Reasoning\n보안 관점에서 SQL 인젝션 취약점이 있습니다.\n";

    let decision = parse_modus_decision(output).unwrap();
    match decision {
        ModusDecision::Reject { reason } => {
            assert!(reason.contains("SQL 인젝션"));
        }
        _ => panic!("Expected Reject"),
    }
}

#[test]
fn test_parse_modus_revise() {
    let output = r#"### Decision
REVISE

### Reasoning
구체성이 부족합니다.

### Revised Hypothesis
### Hypothesis
- What: src/auth.rs에서 bcrypt 해시 길이 12로 변경
- Why: [R1] 보안 강화 필요
- Expected: 해시 강도 증가
- Risk: 기존 해시와 호환 불가
"#;

    let decision = parse_modus_decision(output).unwrap();
    match decision {
        ModusDecision::Revise { revised_hypothesis } => {
            assert!(revised_hypothesis.contains("bcrypt"));
            assert!(revised_hypothesis.contains("src/auth.rs"));
        }
        _ => panic!("Expected Revise"),
    }
}

#[test]
fn test_parse_modus_revise_extracts_last_hypothesis() {
    let output = r#"### Decision
REVISE

### Reasoning
Need more specificity.

### Revised Hypothesis
### Hypothesis
- What: Final revised hypothesis
- Why: Because
- Expected: improvement
- Risk: low
"#;

    let decision = parse_modus_decision(output).unwrap();
    match decision {
        ModusDecision::Revise { revised_hypothesis } => {
            assert!(revised_hypothesis.contains("Final revised hypothesis"));
        }
        _ => panic!("Expected Revise"),
    }
}

#[test]
fn test_parse_modus_missing_decision() {
    let output = "### Reasoning\nSome analysis\n";
    let result = parse_modus_decision(output);
    assert!(result.is_err());
}

#[test]
fn test_parse_modus_unknown_decision() {
    let output = "### Decision\nMAYBE\n\n### Reasoning\nNot sure\n";
    let result = parse_modus_decision(output);
    assert!(result.is_err());
}

#[test]
fn test_parse_modus_revise_missing_hypothesis() {
    let output = "### Decision\nREVISE\n\n### Reasoning\nNeed revision\n";
    let result = parse_modus_decision(output);
    assert!(result.is_err());
}

#[test]
fn test_parse_modus_reject_no_reasoning() {
    let output = "### Decision\nREJECT\n";
    let decision = parse_modus_decision(output).unwrap();
    match decision {
        ModusDecision::Reject { reason } => {
            assert_eq!(reason, "이유 없음");
        }
        _ => panic!("Expected Reject"),
    }
}
