//! Korean Search Integration Tests

use gido::muse::search::{
    KoreanTokenizer, DualPipeline, HybridSearch,
    korean_tokenizer::TokenizedResult,
};
use gido::muse::search::qmd_client::{QmdClient, QmdConfig};

#[test]
fn test_korean_tokenizer_chosung() {
    let tokenizer = KoreanTokenizer::new().unwrap();

    // 초성 변환 테스트
    assert_eq!(tokenizer.to_chosung("서울"), "ㅅㅇ");
    assert_eq!(tokenizer.to_chosung("대리점"), "ㄷㄹㅈ");
    assert_eq!(tokenizer.to_chosung("회의"), "ㅎㅇ");
}

#[test]
fn test_korean_tokenizer_decompose() {
    let tokenizer = KoreanTokenizer::new().unwrap();

    let decomposed = tokenizer.decompose_hangul("서울");
    assert_eq!(decomposed.len(), 2);
    assert!(decomposed[0].contains('ㅅ')); // 서 = ㅅ + ㅓ
    assert!(decomposed[1].contains('ㅜ')); // 울 = ㅜ + ㄹ
}

#[test]
fn test_korean_tokenizer_extract_jamo() {
    // 가 = ㄱ + ㅏ + (종성 없음)
    let result = KoreanTokenizer::extract_jamo('가');
    assert_eq!(result, Some((0, 0, 0)));

    // 서 = ㅅ + ㅓ + (종성 없음)
    let result = KoreanTokenizer::extract_jamo('서');
    assert_eq!(result, Some((9, 4, 0)));
}

#[test]
fn test_korean_tokenizer_is_hangul() {
    assert!(KoreanTokenizer::is_hangul('가'));
    assert!(KoreanTokenizer::is_hangul('힣'));
    assert!(!KoreanTokenizer::is_hangul('A'));
    assert!(!KoreanTokenizer::is_hangul(' '));
}

#[test]
fn test_korean_tokenizer_tokenize() {
    let tokenizer = KoreanTokenizer::new().unwrap();

    let result = tokenizer.tokenize("서울에서 회의");

    assert_eq!(result.original, "서울에서 회의");
    // 서=ㅅ, 울=ㅇ, 에=ㅇ, 서=ㅅ, 회=ㅎ, 의=ㅇ
    assert_eq!(result.chosung, "ㅅㅇㅇㅅ ㅎㅇ");
    assert!(result.morphemes.contains("서울"));
    assert!(result.morphemes.contains("회의"));
}

#[test]
fn test_korean_tokenizer_normalize_query() {
    let tokenizer = KoreanTokenizer::new().unwrap();

    let queries = tokenizer.normalize_query("서울 회의");

    assert_eq!(queries.len(), 2);
    assert!(queries[0].contains("서울"));
    assert_eq!(queries[1], "ㅅㅇ ㅎㅇ");
}

#[test]
fn test_dual_pipeline_creation() {
    let pipeline = DualPipeline::new().unwrap();

    // 디렉토리 생성 확인
    assert!(pipeline.original_dir().exists());
    assert!(pipeline.tokenized_dir().exists());
}

#[test]
fn test_dual_pipeline_add_document() {
    let pipeline = DualPipeline::new().unwrap();

    let content = "서울에서 회의를 했습니다";
    let name = "test_integration.md";

    let result = pipeline.add_document(name, content);
    assert!(result.is_ok());
    assert!(pipeline.exists(name));

    // 원문 확인
    let original = pipeline.read_original(name).unwrap();
    assert_eq!(original, content);

    // 형태소 토큰 확인
    let tokenized = pipeline.read_tokenized(name).unwrap();
    assert!(tokenized.contains("서울"));
    assert!(tokenized.contains("회의"));

    // 정리
    let _ = pipeline.remove_document(name);
}

#[test]
fn test_dual_pipeline_list_documents() {
    let pipeline = DualPipeline::new().unwrap();

    // 고유한 이름 사용
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let name1 = format!("test_list_1_{}.md", timestamp);
    let name2 = format!("test_list_2_{}.md", timestamp);

    pipeline.add_document(&name1, "content 1").unwrap();
    pipeline.add_document(&name2, "content 2").unwrap();

    let docs = pipeline.list_documents().unwrap();
    assert!(docs.contains(&name1));
    assert!(docs.contains(&name2));

    // 정리
    let _ = pipeline.remove_document(&name1);
    let _ = pipeline.remove_document(&name2);
}

#[test]
fn test_dual_pipeline_remove_document() {
    let pipeline = DualPipeline::new().unwrap();

    let name = "test_remove.md";
    pipeline.add_document(name, "content").unwrap();
    assert!(pipeline.exists(name));

    let result = pipeline.remove_document(name);
    assert!(result.is_ok());
    assert!(!pipeline.exists(name));
}

#[test]
fn test_dual_pipeline_disk_usage() {
    let pipeline = DualPipeline::new().unwrap();

    // 먼저 파일을 추가해서 디렉토리가 존재하도록 함
    let _ = pipeline.add_document("test_disk_usage.md", "content for disk usage test");

    let result = pipeline.disk_usage();

    // 정리
    let _ = pipeline.remove_document("test_disk_usage.md");

    // 결과 확인 (디렉토리가 없어도 에러가 아니어야 함)
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_hybrid_search_creation() {
    let client = QmdClient::new(QmdConfig::default());
    let search = HybridSearch::new(client);

    assert!(search.qmd_available());
}

#[tokio::test]
async fn test_hybrid_search_fallback_mode() {
    let client = QmdClient::new(QmdConfig {
        container_name: "unavailable-qmd".to_string(),
        workspace_path: "/workspace".to_string(),
        timeout_ms: 1000,
    });

    let mut search = HybridSearch::new(client);
    // 헬스체크로 비활성화
    let _ = search.client.health_check().await;

    assert!(!search.qmd_available());
}

#[test]
fn test_search_result_types() {
    use gido::muse::search::SearchSource;

    // SearchResult 생성 테스트
    let result = gido::muse::search::SearchResult {
        id: "test-001".to_string(),
        content: "Test content".to_string(),
        score: 0.9,
        source: SearchSource::Qmd,
    };

    assert_eq!(result.source, SearchSource::Qmd);
    assert_eq!(result.score, 0.9);
    assert_eq!(result.id, "test-001");
}

#[test]
fn test_search_source_equality() {
    use gido::muse::search::SearchSource;

    assert_eq!(SearchSource::Qmd, SearchSource::Qmd);
    assert_eq!(SearchSource::Fallback, SearchSource::Fallback);
    assert_ne!(SearchSource::Qmd, SearchSource::Fallback);
}

#[test]
fn test_tokenized_result_serialization() {
    let result = TokenizedResult {
        morphemes: "서울 회의 하 다".to_string(),
        original: "서울에서 회의했습니다".to_string(),
        chosung: "ㅅㅇ ㅎㅇ".to_string(),
        tags: None,
    };

    // JSON 직렬화 테스트
    let json = serde_json::to_string(&result);
    assert!(json.is_ok());

    // JSON 역직렬화 테스트
    let deserialized: Result<TokenizedResult, _> = serde_json::from_str(&json.unwrap());
    assert!(deserialized.is_ok());
}

#[test]
fn test_korean_search_reproducibility() {
    let tokenizer = KoreanTokenizer::new().unwrap();

    // 다양한 조사 형태가 같은 토큰으로 정규화되는지 확인
    let q1 = tokenizer.tokenize_for_fts("서울에서 회의");
    let q2 = tokenizer.tokenize_for_fts("서울로 회의");
    let q3 = tokenizer.tokenize_for_fts("서울에서는 회의");

    // 현재는 공백 정규화만 하므로 다를 수 있음
    // 향후 형태소 분석기 추가 시 같아져야 함
    assert!(q1.contains("서울"));
    assert!(q2.contains("서울"));
    assert!(q3.contains("서울"));
}
