//! Phase 3 Pattern Analyzers 완료 검증

use gido::muse::analyzers::{AnalysisEngine, ErrorAnalyzer, GspAnalyzer, JaccardAnalyzer};
use serde_json::json;

#[test]
fn test_phase3_jaccard_clustering() {
    let analyzer = JaccardAnalyzer::new(0.6);

    let prompts = vec![
        ("id-1", "write test for login"),
        ("id-2", "write test for register"),
        ("id-3", "create database schema"),
    ];

    let clusters = analyzer.cluster(&prompts);
    assert!(!clusters.is_empty());
}

#[test]
fn test_phase3_sequence_mining() {
    let analyzer = GspAnalyzer::new(2);

    let observations = vec![
        json!({"event_type": "PostToolUse", "data": {"tool": "Read"}}),
        json!({"event_type": "PostToolUse", "data": {"tool": "Edit"}}),
        json!({"event_type": "PostToolUse", "data": {"tool": "Read"}}),
        json!({"event_type": "PostToolUse", "data": {"tool": "Edit"}}),
    ];

    let sequences = analyzer.extract_tool_sequences(&observations);
    assert!(!sequences.is_empty());
}

#[test]
fn test_phase3_error_analysis() {
    let analyzer = ErrorAnalyzer::new();

    let errors = vec![
        json!({"error": "missing semicolon at line 10"}),
        json!({"error": "missing semicolon at line 20"}),
    ];

    let patterns = analyzer.group_by_pattern(&errors);
    // 같은 패턴으로 그룹화됨
    assert!(patterns.len() >= 1);
}

#[test]
fn test_phase3_full_analysis_workflow() {
    let observations = vec![
        json!({"id": "1", "event_type": "UserPromptSubmit", "data": {"prompt": "write test for auth"}}),
        json!({"id": "2", "event_type": "UserPromptSubmit", "data": {"prompt": "write test for login"}}),
        json!({"id": "3", "event_type": "PostToolUse", "data": {"tool": "Read"}}),
        json!({"id": "4", "event_type": "PostToolUse", "data": {"tool": "Edit"}}),
        json!({"id": "5", "event_type": "PostToolUse", "data": {"tool": "Read"}}),
        json!({"id": "6", "event_type": "PostToolUse", "data": {"tool": "Edit"}}),
        json!({"id": "7", "event_type": "PostToolUseFailure", "data": {"error": "missing semicolon at line 5"}}),
        json!({"id": "8", "event_type": "PostToolUseFailure", "data": {"error": "missing semicolon at line 15"}}),
    ];

    let engine = AnalysisEngine::new();
    let results = engine.analyze_all(&json!(observations));

    // Jaccard 클러스터 + GSP 시퀀스 + 에러 패턴
    assert!(!results.is_empty());

    // 적어도 하나의 패턴 타입이 감지되어야 함
    let has_pattern = results.iter().any(|r| {
        matches!(
            r,
            gido::muse::analyzers::AnalyzerResult::PatternDetected { .. }
        )
    });
    let has_sequence = results.iter().any(|r| {
        matches!(
            r,
            gido::muse::analyzers::AnalyzerResult::SequencePattern { .. }
        )
    });
    let has_error = results.iter().any(|r| {
        matches!(
            r,
            gido::muse::analyzers::AnalyzerResult::ErrorPattern { .. }
        )
    });

    assert!(has_pattern || has_sequence || has_error);
}
