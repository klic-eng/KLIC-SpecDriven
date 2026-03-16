use gido::sponte::cross_track::{append_insight, extract_insights, load_insights, Insight};
use tempfile::TempDir;

#[test]
fn test_extract_insights_from_spec_to_code() {
    let spec_mem_confirmed = vec![
        "[R5] MUST 키워드 명시가 TRUST+ 점수에 +3점 기여".to_string(),
        "[R8] 인증 요구사항 분리가 갭 점수를 20% 개선".to_string(),
    ];

    let insights = extract_insights(&spec_mem_confirmed, "spec", "code");

    // Insights that could be relevant to code track
    assert!(!insights.is_empty());
    assert!(insights.iter().all(|i| i.source_track == "spec"));
    assert!(insights.iter().all(|i| i.target_track == "code"));
}

#[test]
fn test_insight_persistence() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("cross_track_insights.jsonl");

    let insight = Insight {
        source_track: "spec".to_string(),
        target_track: "code".to_string(),
        source_round: "S5".to_string(),
        description: "인증 모듈 분리가 스펙 품질 개선 → 코드에서도 모듈 분리 시도 가치".to_string(),
        relevance: 0.7,
    };

    append_insight(&path, &insight).unwrap();

    let loaded = load_insights(&path).unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].source_track, "spec");
}
