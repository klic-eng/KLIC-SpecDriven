use std::fs;
use tempfile::TempDir;

#[test]
fn test_migrate_creates_backup() {
    let tmp = TempDir::new().unwrap();
    let muse_dir = tmp.path().join("muse");
    fs::create_dir_all(&muse_dir).unwrap();
    fs::write(muse_dir.join("instincts.jsonl"), r#"{"id":"i1"}"#).unwrap();

    gido::muse::memory_domain::migrate_to_domains(&muse_dir).unwrap();

    let backup = tmp.path().join("muse.bak");
    assert!(backup.exists(), "backup directory should exist");
    assert!(
        backup.join("instincts.jsonl").exists(),
        "backup should contain original files"
    );
}

#[test]
fn test_migrate_creates_skills_domain() {
    let tmp = TempDir::new().unwrap();
    let muse_dir = tmp.path().join("muse");
    fs::create_dir_all(&muse_dir).unwrap();

    gido::muse::memory_domain::migrate_to_domains(&muse_dir).unwrap();

    let skills_dir = muse_dir.join("domains/skills");
    assert!(skills_dir.join("config.toml").exists());
    assert!(skills_dir.join("skills").is_dir());
    assert!(skills_dir.join("rules").is_dir());

    let config_content = fs::read_to_string(skills_dir.join("config.toml")).unwrap();
    assert!(config_content.contains("name = \"skills\""));
    assert!(config_content.contains("min_occurrences = 500"));
}

#[test]
fn test_migrate_moves_data_files() {
    let tmp = TempDir::new().unwrap();
    let muse_dir = tmp.path().join("muse");
    fs::create_dir_all(&muse_dir).unwrap();
    fs::write(muse_dir.join("instincts.jsonl"), "data1").unwrap();
    fs::write(muse_dir.join("patterns.jsonl"), "data2").unwrap();
    fs::write(muse_dir.join("suggestions.jsonl"), "data3").unwrap();

    gido::muse::memory_domain::migrate_to_domains(&muse_dir).unwrap();

    let skills_dir = muse_dir.join("domains/skills");
    assert!(skills_dir.join("instincts.jsonl").exists());
    assert!(skills_dir.join("patterns.jsonl").exists());
    assert!(skills_dir.join("suggestions.jsonl").exists());
}

#[test]
fn test_migrate_moves_shared_files() {
    let tmp = TempDir::new().unwrap();
    let muse_dir = tmp.path().join("muse");
    fs::create_dir_all(&muse_dir).unwrap();
    fs::write(muse_dir.join("context.jsonl"), "ctx").unwrap();
    fs::write(muse_dir.join("observations.jsonl"), "obs").unwrap();

    gido::muse::memory_domain::migrate_to_domains(&muse_dir).unwrap();

    let shared = muse_dir.join("shared");
    assert!(shared.join("context.jsonl").exists());
    assert!(shared.join("observations.jsonl").exists());
}

#[test]
fn test_migrate_converts_skill_files() {
    let tmp = TempDir::new().unwrap();
    let muse_dir = tmp.path().join("muse");
    let skills_src = muse_dir.join("skills");
    fs::create_dir_all(&skills_src).unwrap();

    let skill_content = "---\nname: error-handling\n---\n# Error Handling";
    fs::write(
        skills_src.join("muse:skill:error-handling.md"),
        skill_content,
    )
    .unwrap();

    gido::muse::memory_domain::migrate_to_domains(&muse_dir).unwrap();

    let converted = muse_dir
        .join("domains/skills/skills/error-handling/SKILL.md");
    assert!(converted.exists(), "converted SKILL.md should exist");
    let content = fs::read_to_string(&converted).unwrap();
    assert!(
        content.contains("name: muse-skills:error-handling"),
        "name field should be updated"
    );
}

#[test]
fn test_migrate_creates_archive() {
    let tmp = TempDir::new().unwrap();
    let muse_dir = tmp.path().join("muse");
    fs::create_dir_all(&muse_dir).unwrap();

    gido::muse::memory_domain::migrate_to_domains(&muse_dir).unwrap();

    assert!(muse_dir.join("archive").is_dir());
}

#[test]
fn test_migrate_idempotent_backup() {
    let tmp = TempDir::new().unwrap();
    let muse_dir = tmp.path().join("muse");
    fs::create_dir_all(&muse_dir).unwrap();
    fs::write(muse_dir.join("instincts.jsonl"), "original").unwrap();

    // First migration
    gido::muse::memory_domain::migrate_to_domains(&muse_dir).unwrap();

    // Modify source
    fs::write(muse_dir.join("instincts.jsonl"), "modified").unwrap();

    // Remove domains to allow second migration
    fs::remove_dir_all(muse_dir.join("domains")).unwrap();

    // Second migration should not overwrite backup
    gido::muse::memory_domain::migrate_to_domains(&muse_dir).unwrap();

    let backup_content =
        fs::read_to_string(tmp.path().join("muse.bak/instincts.jsonl")).unwrap();
    assert_eq!(backup_content, "original", "backup should not be overwritten");
}
