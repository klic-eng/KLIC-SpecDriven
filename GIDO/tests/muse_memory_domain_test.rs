use std::fs;
use tempfile::TempDir;

#[test]
fn test_create_domain() {
    let tmp = TempDir::new().unwrap();
    let mgr = gido::muse::memory_domain::MemoryDomainManager::new(tmp.path().to_path_buf());
    mgr.create("specs", "Spec patterns", 20, 0.85).unwrap();

    assert!(tmp.path().join("domains/specs/config.toml").exists());
    assert!(tmp.path().join("domains/specs/instincts.jsonl").exists());
    assert!(tmp.path().join("domains/specs/memory.md").exists());
    assert!(tmp.path().join("domains/specs/skills").is_dir());
    assert!(tmp.path().join("domains/specs/rules").is_dir());
}

#[test]
fn test_list_domains() {
    let tmp = TempDir::new().unwrap();
    let mgr = gido::muse::memory_domain::MemoryDomainManager::new(tmp.path().to_path_buf());
    mgr.create("skills", "Code patterns", 500, 0.95).unwrap();
    mgr.create("specs", "Spec patterns", 20, 0.85).unwrap();

    let domains = mgr.list().unwrap();
    assert_eq!(domains.len(), 2);
}

#[test]
fn test_load_domain_config() {
    let tmp = TempDir::new().unwrap();
    let mgr = gido::muse::memory_domain::MemoryDomainManager::new(tmp.path().to_path_buf());
    mgr.create("skills", "Code patterns", 500, 0.95).unwrap();

    let domain = mgr.load("skills").unwrap();
    assert_eq!(domain.name, "skills");
    assert_eq!(domain.description, "Code patterns");
    assert_eq!(domain.thresholds.min_occurrences, 500);
    assert_eq!(domain.thresholds.min_confidence, 0.95);
    assert!(domain.promotion.enabled);
    assert_eq!(domain.promotion.target_key, "muse-skills");
}

#[test]
fn test_create_domain_idempotent() {
    let tmp = TempDir::new().unwrap();
    let mgr = gido::muse::memory_domain::MemoryDomainManager::new(tmp.path().to_path_buf());
    mgr.create("test", "Test domain", 100, 0.9).unwrap();
    // Creating again should not error (idempotent)
    mgr.create("test", "Test domain v2", 200, 0.8).unwrap();
    let domain = mgr.load("test").unwrap();
    assert_eq!(domain.thresholds.min_occurrences, 200); // updated
}
