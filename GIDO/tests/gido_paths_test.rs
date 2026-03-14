#[test]
fn test_muse_domain_paths() {
    let domains_dir = gido::gido_paths::muse_domains_dir();
    assert!(domains_dir.ends_with("muse/domains"));

    let skills_dir = gido::gido_paths::muse_domain_dir("skills");
    assert!(skills_dir.ends_with("muse/domains/skills"));

    let shared_dir = gido::gido_paths::muse_shared_dir();
    assert!(shared_dir.ends_with("muse/shared"));
}

#[test]
fn test_muse_promotion_target_local() {
    let target = gido::gido_paths::muse_promotion_target_local("muse-skills");
    let path_str = target.to_string_lossy();
    assert!(
        path_str.contains("plugins")
            && path_str.contains("gido")
            && path_str.contains("skills")
            && path_str.contains("muse-skills")
    );
}

#[test]
fn test_muse_promotion_target_cache() {
    let target = gido::gido_paths::muse_promotion_target_cache("muse-skills");
    assert!(target.is_some());
    let path_str = target.unwrap().to_string_lossy().to_string();
    assert!(path_str.contains(".claude/plugins/cache"));
    assert!(path_str.contains("muse-skills"));
}

#[test]
fn test_muse_instincts_file_returns_valid_path() {
    // Should return a path ending with instincts.jsonl
    // If legacy file exists, returns legacy; if domain file exists, returns domain; else domain
    let path = gido::gido_paths::muse_instincts_file("skills");
    let path_str = path.to_string_lossy();
    assert!(
        path_str.ends_with("instincts.jsonl"),
        "Expected path ending with instincts.jsonl, got: {}",
        path_str
    );
    // Should be under muse/ directory
    assert!(
        path_str.contains("muse"),
        "Expected path containing 'muse', got: {}",
        path_str
    );
}

#[test]
fn test_muse_instincts_file_nonexistent_domain() {
    // For a domain that definitely doesn't exist, should fall back correctly
    let path = gido::gido_paths::muse_instincts_file("nonexistent_test_domain_xyz");
    let path_str = path.to_string_lossy();
    assert!(path_str.ends_with("instincts.jsonl"));
    // If legacy exists, returns legacy path; otherwise returns domain path
    assert!(
        path_str.contains("muse/domains/nonexistent_test_domain_xyz/instincts.jsonl")
            || path_str.contains("muse/instincts.jsonl"),
        "Expected either domain or legacy path, got: {}",
        path_str
    );
}
