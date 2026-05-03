use gido::sponte::dispatch::{
    build_corpus_prompt, build_ratio_belief_update_prompt, build_ratio_prompt,
    extract_hypothesis_from_ratio_output, extract_mem_md_from_ratio_output, format_entries,
};
use gido::sponte::mem::Memory;

#[test]
fn test_build_ratio_prompt_includes_mem_sections() {
    let mem = Memory {
        confirmed_facts: vec!["[R1] fact one".to_string()],
        bad_patterns: vec!["bad pattern X".to_string()],
        active_hypotheses: vec!["active hyp".to_string()],
        ..Memory::default()
    };

    let program_md = "## 목표\n메트릭 최적화\n## 수정 가능한 파일\n- src/main.rs";
    let recent_results = r#"R1: KEEP (+5%), R2: DISCARD (-1%)"#;

    let prompt = build_ratio_prompt(&mem, program_md, recent_results, 3);

    assert!(prompt.contains("Confirmed Facts"));
    assert!(prompt.contains("[R1] fact one"));
    assert!(prompt.contains("Bad Patterns"));
    assert!(prompt.contains("bad pattern X"));
    assert!(prompt.contains("Round 3"));
    assert!(prompt.contains("Retrieval Reasoning"));
    assert!(prompt.contains("Hypothesis"));
}

#[test]
fn test_build_corpus_prompt_includes_hypothesis() {
    let hypothesis = "What: src/main.rs에서 캐시 추가\nWhy: [R1] 근거\nExpected: +10%";
    let program_md = "## 수정 가능한 파일\n- src/main.rs\n## 수정 불가 파일\n- eval/";

    let prompt = build_corpus_prompt(hypothesis, program_md, "code");

    assert!(prompt.contains("src/main.rs"));
    assert!(prompt.contains("캐시 추가"));
    assert!(prompt.contains("수정 불가"));
    assert!(prompt.contains("git commit"));
}

#[test]
fn test_build_corpus_prompt_spec_track_prefix() {
    let prompt = build_corpus_prompt("hypothesis text", "program content", "spec");
    assert!(prompt.contains("sponte[spec]"));
}

#[test]
fn test_build_corpus_prompt_code_track_prefix() {
    let prompt = build_corpus_prompt("hypothesis text", "program content", "code");
    assert!(prompt.contains("sponte:"));
    assert!(!prompt.contains("sponte[spec]"));
}

#[test]
fn test_build_belief_update_prompt() {
    let mem = Memory {
        confirmed_facts: vec!["[R1] old fact".to_string()],
        active_hypotheses: vec!["active hyp".to_string()],
        ..Memory::default()
    };

    let experiment_description = "캐시 추가";
    let verdict = "KEEP";
    let metric_before = 100.0;
    let metric_after = 90.0;

    let prompt = build_ratio_belief_update_prompt(
        &mem,
        experiment_description,
        verdict,
        metric_before,
        metric_after,
        3,
        "down",
    );

    assert!(prompt.contains("KEEP"));
    assert!(prompt.contains("100"));
    assert!(prompt.contains("90"));
    assert!(prompt.contains("[R3]"));
    assert!(prompt.contains("memory.md"));
}

#[test]
fn test_extract_hypothesis_from_ratio_output() {
    let output = r#"### Retrieval Reasoning
Some reasoning here.

### Analysis
Some analysis.

### Hypothesis
- What: Add cache to main.rs
- Why: [R1] evidence
- Expected: +10%
- Risk: May increase memory

### Extra
something
"#;

    let result = extract_hypothesis_from_ratio_output(output).unwrap();
    assert!(result.contains("Add cache to main.rs"));
    assert!(result.contains("Expected: +10%"));
    // Should not include the "### Extra" section
    assert!(!result.contains("Extra"));
}

#[test]
fn test_extract_hypothesis_missing() {
    let output = "### Retrieval Reasoning\nSome text\n### Analysis\nMore text\n";
    let result = extract_hypothesis_from_ratio_output(output);
    assert!(result.is_err());
}

#[test]
fn test_extract_mem_md_from_ratio_output() {
    let output = r#"Here is the updated memory:

# Sponte Memory

## Confirmed Facts
- [R1] fact one
- [R2] fact two

## Active Hypotheses
(없음)
"#;

    let result = extract_mem_md_from_ratio_output(output).unwrap();
    assert!(result.starts_with("# Sponte Memory"));
    assert!(result.contains("[R2] fact two"));
}

#[test]
fn test_extract_mem_md_missing() {
    let output = "Some random output without the marker";
    let result = extract_mem_md_from_ratio_output(output);
    assert!(result.is_err());
}

#[test]
fn test_format_entries_empty() {
    let entries: Vec<String> = vec![];
    assert_eq!(format_entries(&entries), "(없음)");
}

#[test]
fn test_format_entries_with_items() {
    let entries = vec!["item one".to_string(), "item two".to_string()];
    let result = format_entries(&entries);
    assert_eq!(result, "- item one\n- item two");
}
