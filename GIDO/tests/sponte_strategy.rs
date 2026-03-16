use gido::sponte::dispatch::{build_contra_prompt, build_radix_prompt};

#[test]
fn test_build_contra_prompt() {
    let experiment_summary = "30 rounds: 15 KEEP, 12 DISCARD, 3 CRASH";
    let mem_summary = "Bad: 3 patterns, Confirmed: 8 facts";
    let efficiency_summary = "reasoning_quality avg: 0.7, wasted: 3, belief_changes avg: 1.5";

    let prompt = build_contra_prompt(experiment_summary, mem_summary, efficiency_summary, false);

    assert!(prompt.contains("수렴 판정"));
    assert!(prompt.contains("Risk Catalogue"));
    assert!(!prompt.contains("Lateral Thinking")); // not in lateral mode
}

#[test]
fn test_build_contra_prompt_lateral_mode() {
    let prompt = build_contra_prompt("summary", "mem", "eff", true);

    assert!(prompt.contains("Lateral Thinking"));
    assert!(prompt.contains("Contrarian"));
    assert!(prompt.contains("Hacker"));
    assert!(prompt.contains("Simplifier"));
    assert!(prompt.contains("Researcher"));
    assert!(prompt.contains("Architect"));
}

#[test]
fn test_build_radix_prompt() {
    let risk_catalogue = "Risk 1: 정체\nRisk 2: 포화";

    let prompt = build_radix_prompt(risk_catalogue, "program.md content", "mem summary");

    assert!(prompt.contains("택 1"));
    assert!(prompt.contains("program.md"));
    assert!(prompt.contains("Risk 1"));
    assert!(prompt.contains("mem summary"));
}
