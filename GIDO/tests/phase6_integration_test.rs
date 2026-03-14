//! Phase 6 Instincts & Evolution 완료 검증

use gido::muse::domains::{InstinctCategory, InstinctClusterer};
use gido::muse::evolve::EvolutionGenerator;
use gido::muse::instincts::{Instinct, InstinctSource, InstinctStore};
use gido::muse::security::SecurityFilter;
use tempfile::TempDir;

#[tokio::test]
async fn test_phase6_instinct_lifecycle() {
    let temp_dir = TempDir::new().unwrap();
    let store = InstinctStore::new(temp_dir.path());

    // 1. 본능 생성
    let instinct = Instinct::new(
        "test-001".to_string(),
        "testing".to_string(),
        "Write tests first".to_string(),
        0.8,
    );
    store.save(&instinct).unwrap();

    // 2. 본능 로드
    let loaded = store.load("test-001").unwrap();
    assert_eq!(loaded.action, "Write tests first");

    // 3. 목록 조회
    let all = store.list_all().unwrap();
    assert_eq!(all.len(), 1);
}

#[test]
fn test_phase6_domain_clustering() {
    // Use clusterer with low threshold for testing purposes
    let clusterer = InstinctClusterer::new().with_min_confidence(0.5);

    let mut instincts = vec![
        Instinct::new(
            "i1".to_string(),
            "testing".to_string(),
            "TDD".to_string(),
            0.95,
        ),
        Instinct::new(
            "i2".to_string(),
            "testing".to_string(),
            "Unit".to_string(),
            0.96,
        ),
        Instinct::new(
            "i3".to_string(),
            "testing".to_string(),
            "Mock".to_string(),
            0.97,
        ),
        Instinct::new(
            "i4".to_string(),
            "testing".to_string(),
            "Assert".to_string(),
            0.98,
        ),
        Instinct::new(
            "i5".to_string(),
            "testing".to_string(),
            "Coverage".to_string(),
            0.99,
        ),
    ];

    // Set occurrences to meet the 500 threshold
    for instinct in &mut instincts {
        instinct.occurrences = 600;
    }

    let clusters = clusterer.cluster(&instincts);

    // Testing 도메인에 5개 본능
    assert!(clusters.contains_key(&InstinctCategory::Testing));
    assert_eq!(clusters[&InstinctCategory::Testing].len(), 5);

    // 진화 가능 확인
    assert!(clusterer.is_evolution_ready(&InstinctCategory::Testing, &clusters, None));
}

#[test]
fn test_phase6_evolution_ready() {
    // Use generator with low threshold for testing purposes
    let mut generator = EvolutionGenerator::new();
    generator.clusterer = InstinctClusterer::new().with_min_confidence(0.5);

    let mut instincts = vec![
        Instinct::new(
            "i1".to_string(),
            "testing".to_string(),
            "TDD".to_string(),
            0.95,
        ),
        Instinct::new(
            "i2".to_string(),
            "testing".to_string(),
            "Unit".to_string(),
            0.96,
        ),
        Instinct::new(
            "i3".to_string(),
            "testing".to_string(),
            "Mock".to_string(),
            0.97,
        ),
        Instinct::new(
            "i4".to_string(),
            "testing".to_string(),
            "Assert".to_string(),
            0.98,
        ),
        Instinct::new(
            "i5".to_string(),
            "testing".to_string(),
            "Coverage".to_string(),
            0.99,
        ),
    ];

    // Set occurrences to meet the 500 threshold
    for instinct in &mut instincts {
        instinct.occurrences = 600;
    }

    let proposals = generator.generate(&instincts);

    // 진화 제안 생성됨
    assert_eq!(proposals.len(), 1);
    assert_eq!(proposals[0].domain, InstinctCategory::Testing);
    assert_eq!(proposals[0].instinct_count, 5);
}

#[test]
fn test_phase6_security_filter() {
    let filter = SecurityFilter::new();

    let text_with_pii = "Contact admin@test.com for API key: sk-proj-12345";

    assert!(filter.contains_pii(text_with_pii));
    assert!(!filter.is_safe_to_export(text_with_pii));

    let redacted = filter.redact_pii(text_with_pii);
    assert!(redacted.contains("[REDACTED]"));
}

#[test]
fn test_phase6_evolution_not_ready_low_count() {
    let generator = EvolutionGenerator::new();

    let instincts = vec![
        Instinct::new(
            "i1".to_string(),
            "testing".to_string(),
            "TDD".to_string(),
            0.8,
        ),
        // Only 1 instinct, not enough for evolution
    ];

    let proposals = generator.generate(&instincts);

    // 진화 제안 없음
    assert_eq!(proposals.len(), 0);
}

#[test]
fn test_phase6_evolution_not_ready_low_confidence() {
    let clusterer = InstinctClusterer::new();

    let instincts = vec![
        Instinct::new(
            "i1".to_string(),
            "testing".to_string(),
            "TDD".to_string(),
            0.4,
        ),
        Instinct::new(
            "i2".to_string(),
            "testing".to_string(),
            "Unit".to_string(),
            0.4,
        ),
        Instinct::new(
            "i3".to_string(),
            "testing".to_string(),
            "Mock".to_string(),
            0.4,
        ),
        Instinct::new(
            "i4".to_string(),
            "testing".to_string(),
            "Assert".to_string(),
            0.4,
        ),
        Instinct::new(
            "i5".to_string(),
            "testing".to_string(),
            "Coverage".to_string(),
            0.4,
        ),
    ];

    let clusters = clusterer.cluster(&instincts);

    // 평균 confidence가 낮아서 진화 불가
    assert!(!clusterer.is_evolution_ready(&InstinctCategory::Testing, &clusters, None));
}

#[test]
fn test_phase6_domain_keyword_inference() {
    assert_eq!(
        InstinctCategory::from_keyword("run tests"),
        InstinctCategory::Testing
    );
    assert_eq!(
        InstinctCategory::from_keyword("fix bug"),
        InstinctCategory::Debugging
    );
    assert_eq!(
        InstinctCategory::from_keyword("format code"),
        InstinctCategory::CodeStyle
    );
    assert_eq!(
        InstinctCategory::from_keyword("git push"),
        InstinctCategory::Git
    );
    assert_eq!(
        InstinctCategory::from_keyword("compile project"),
        InstinctCategory::Build
    );
}

#[test]
fn test_phase6_instinct_promotion() {
    let instinct = Instinct::new(
        "test-001".to_string(),
        "testing".to_string(),
        "TDD".to_string(),
        0.8,
    );

    // 0.7 이상이면 승격 가능
    assert!(instinct.can_promote(0.7));

    // 0.9 미만은 승격 불가
    assert!(!instinct.can_promote(0.9));
}

#[tokio::test]
async fn test_phase6_export_import_roundtrip() {
    use gido::muse::export_import::{InstinctExporter, InstinctImporter};

    let temp_dir = TempDir::new().unwrap();
    let store = InstinctStore::new(temp_dir.path());

    // 본능 저장
    let instinct = Instinct::new(
        "test-001".to_string(),
        "testing".to_string(),
        "TDD".to_string(),
        0.8,
    );
    store.save(&instinct).unwrap();

    // 내보내기
    let exporter = InstinctExporter::new(temp_dir.path());
    let export_path = temp_dir.path().join("export.tar.gz");
    exporter.export(&export_path).await.unwrap();

    assert!(export_path.exists());

    // 가져오기
    let import_dir = TempDir::new().unwrap();
    let importer = InstinctImporter::new(import_dir.path());

    let imported = importer.import(&export_path).await.unwrap();

    assert_eq!(imported.len(), 1);
    assert!(imported[0].id.starts_with("imported-"));
    assert_eq!(imported[0].source, InstinctSource::Inherited);
}
