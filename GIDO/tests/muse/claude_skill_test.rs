//! MUSE Claude Skill Tests
//!
//! Unit tests for MuseSkill and integration tests for CLI commands

use gido::muse::claude::{MuseSkill, MuseStatus, ClaudeSuggestionType, SessionSummary};
use std::path::PathBuf;

#[test]
fn test_muse_skill_new() {
    let temp_dir = std::env::temp_dir().join("muse_skill_test");
    std::fs::create_dir_all(&temp_dir).ok();

    let skill = MuseSkill::new(temp_dir);
    assert!(skill.is_ok());
}

#[test]
fn test_muse_skill_dashboard_command() {
    let temp_dir = std::env::temp_dir().join("muse_dashboard_test");
    std::fs::create_dir_all(&temp_dir).ok();

    let skill = MuseSkill::new(temp_dir).unwrap();
    let result = skill.execute("", &[]);
    assert!(result.is_ok());
    assert!(result.unwrap().contains("MUSE Dashboard"));
}

#[test]
fn test_muse_skill_patterns_command() {
    let temp_dir = std::env::temp_dir().join("muse_patterns_test");
    std::fs::create_dir_all(&temp_dir).ok();

    let skill = MuseSkill::new(temp_dir).unwrap();
    let result = skill.execute("patterns", &[]);
    assert!(result.is_ok());
    assert!(result.unwrap().contains("MUSE Patterns"));
}

#[test]
fn test_muse_skill_instincts_command() {
    let temp_dir = std::env::temp_dir().join("muse_instincts_test");
    std::fs::create_dir_all(&temp_dir).ok();

    let skill = MuseSkill::new(temp_dir).unwrap();
    let result = skill.execute("instincts", &[]);
    assert!(result.is_ok());
    assert!(result.unwrap().contains("MUSE Instincts"));
}

#[test]
fn test_muse_skill_memory_command() {
    let temp_dir = std::env::temp_dir().join("muse_memory_test");
    std::fs::create_dir_all(&temp_dir).ok();

    // Create test memory file
    let memory_path = temp_dir.join("memory.md");
    std::fs::write(&memory_path, "# Test Memory\n\nTest content").ok();

    let skill = MuseSkill::new(temp_dir).unwrap();
    let result = skill.execute("memory", &[]);
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(output.contains("MUSE Memory"));
    assert!(output.contains("Test content"));
}

#[test]
fn test_muse_skill_search_command_requires_query() {
    let temp_dir = std::env::temp_dir().join("muse_search_test");
    std::fs::create_dir_all(&temp_dir).ok();

    let skill = MuseSkill::new(temp_dir).unwrap();
    let result = skill.execute("search", &[]);
    assert!(result.is_err());
}

#[test]
fn test_muse_skill_search_command_with_query() {
    let temp_dir = std::env::temp_dir().join("muse_search_test");
    std::fs::create_dir_all(&temp_dir).ok();

    let skill = MuseSkill::new(temp_dir).unwrap();
    let result = skill.execute("search", &["test".to_string()]);
    assert!(result.is_ok());
    assert!(result.unwrap().contains("MUSE Search"));
}

#[test]
fn test_muse_skill_evolve_command_requires_domain() {
    let temp_dir = std::env::temp_dir().join("muse_evolve_test");
    std::fs::create_dir_all(&temp_dir).ok();

    let skill = MuseSkill::new(temp_dir).unwrap();
    let result = skill.execute("evolve", &[]);
    assert!(result.is_err());
}

#[test]
fn test_muse_skill_evolve_command_with_domain() {
    let temp_dir = std::env::temp_dir().join("muse_evolve_test");
    std::fs::create_dir_all(&temp_dir).ok();

    let skill = MuseSkill::new(temp_dir).unwrap();
    let result = skill.execute("evolve", &["--domain=testing".to_string()]);
    // Should succeed even if no instincts exist (returns message about needing 3+ instincts)
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(output.contains("Evolution Suggestion") || output.contains("only"));
}

#[test]
fn test_context_injection() {
    let temp_dir = std::env::temp_dir().join("muse_context_test");
    std::fs::create_dir_all(&temp_dir).ok();

    // Create test soul and memory files
    let soul_path = temp_dir.join("soul.md");
    std::fs::write(&soul_path, "# Test SOUL").ok();

    let memory_path = temp_dir.join("memory.md");
    std::fs::write(&memory_path, "# Test MEMORY").ok();

    let skill = MuseSkill::new(temp_dir).unwrap();
    let injected = skill.inject_context(None);
    assert!(injected.contains("GIDO MUSE Context"));
    assert!(injected.contains("Test SOUL"));
    assert!(injected.contains("Test MEMORY"));
}

#[test]
fn test_session_summary_new() {
    let summary = SessionSummary::new();
    assert!(summary.tasks.is_empty());
    assert!(summary.problems.is_empty());
    assert!(summary.learnings.is_empty());
}

#[test]
fn test_session_summary_add_items() {
    let mut summary = SessionSummary::new();
    summary.add_task("Write tests");
    summary.add_problem("Build failed");
    summary.add_learning("TDD is important");

    assert_eq!(summary.tasks.len(), 1);
    assert_eq!(summary.problems.len(), 1);
    assert_eq!(summary.learnings.len(), 1);
}

#[test]
fn test_session_summary_default() {
    let summary = SessionSummary::default();
    assert!(summary.tasks.is_empty());
    assert!(summary.problems.is_empty());
    assert!(summary.learnings.is_empty());
}

#[test]
fn test_claude_suggestion_type_display() {
    assert_eq!(format!("{}", ClaudeSuggestionType::Skill), "skill");
    assert_eq!(format!("{}", ClaudeSuggestionType::Rule), "rule");
    assert_eq!(format!("{}", ClaudeSuggestionType::Hook), "hook");
}
