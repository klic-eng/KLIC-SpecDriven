// tests/muse/markdown_types_test.rs
use gido::muse::markdown::{MarkdownType, MarkdownEntry};

#[test]
fn test_markdown_type_paths() {
    let base = std::path::PathBuf::from("/test/.gido/muse");

    assert_eq!(
        MarkdownType::Soul.path(&base),
        base.join("soul.md")
    );
    assert_eq!(
        MarkdownType::Memory.path(&base),
        base.join("memory.md")
    );
    assert_eq!(
        MarkdownType::Heartbeat.path(&base),
        base.join("heartbeat.md")
    );
}

#[test]
fn test_markdown_entry_creation() {
    let entry = MarkdownEntry {
        title: "Test Entry".to_string(),
        content: "Test content".to_string(),
        timestamp: "2026-02-08".to_string(),
        tags: vec!["test".to_string(), "example".to_string()],
    };

    assert_eq!(entry.title, "Test Entry");
    assert_eq!(entry.tags.len(), 2);
}

#[test]
fn test_markdown_entry_formatting() {
    let entry = MarkdownEntry {
        title: "Session Summary".to_string(),
        content: "Completed Phase 2 implementation".to_string(),
        timestamp: "2026-02-08 15:30".to_string(),
        tags: vec!["phase2".to_string(), "complete".to_string()],
    };

    let formatted = entry.to_markdown();
    assert!(formatted.contains("## Session Summary"));
    assert!(formatted.contains("2026-02-08 15:30"));
    assert!(formatted.contains("Tags: phase2, complete"));
}

#[test]
fn test_markdown_type_filenames() {
    assert_eq!(MarkdownType::Soul.filename(), "soul.md");
    assert_eq!(MarkdownType::Memory.filename(), "memory.md");
    assert_eq!(MarkdownType::Heartbeat.filename(), "heartbeat.md");
}
