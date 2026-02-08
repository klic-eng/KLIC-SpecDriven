//! Export/Import tests

use gido::muse::export_import::{InstinctExporter, InstinctImporter};
use gido::muse::instincts::{Instinct, InstinctStore};
use tempfile::TempDir;

#[tokio::test]
async fn test_export_instincts() {
    let temp_dir = TempDir::new().unwrap();
    let store = InstinctStore::new(temp_dir.path());

    // 테스트 본능 저장
    let instinct = Instinct::new(
        "test-001".to_string(),
        "testing".to_string(),
        "TDD".to_string(),
        0.8
    );
    store.save(&instinct).unwrap();

    // 내보내기
    let exporter = InstinctExporter::new(temp_dir.path());
    let export_path = temp_dir.path().join("export.tar.gz");

    exporter.export(&export_path).await.unwrap();

    assert!(export_path.exists());
}

#[tokio::test]
async fn test_import_instincts() {
    let temp_dir = TempDir::new().unwrap();

    // 먼저 내보내기
    let store = InstinctStore::new(temp_dir.path());
    let instinct = Instinct::new(
        "test-002".to_string(),
        "debugging".to_string(),
        "Debug".to_string(),
        0.7
    );
    store.save(&instinct).unwrap();

    let exporter = InstinctExporter::new(temp_dir.path());
    let export_path = temp_dir.path().join("export.tar.gz");
    exporter.export(&export_path).await.unwrap();

    // 다른 디렉토리로 가져오기
    let import_dir = TempDir::new().unwrap();
    let importer = InstinctImporter::new(import_dir.path());

    let imported = importer.import(&export_path).await.unwrap();

    assert_eq!(imported.len(), 1);
    assert_eq!(imported[0].action, "Debug");
}
