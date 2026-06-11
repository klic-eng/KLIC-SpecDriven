//! Feedback command handlers
//!
//! Accept/reject suggestion handling

use colored::Colorize;
use gido::muse::generators::{Suggestion, SuggestionType};
use std::path::{Path, PathBuf};

/// Accept suggestion handler
pub async fn accept_suggestion(id: &str, comment: Option<String>) -> Result<(), String> {
    use gido::muse::feedback::{Feedback, FeedbackAction, FeedbackStore};

    println!("{} Accepting suggestion: {}", "✅".green(), id.bold());

    // 1. Save feedback
    let feedback_store = FeedbackStore::new().await?;

    let feedback = Feedback::new(id.to_string(), FeedbackAction::Accept, comment);

    feedback_store.save(&feedback).await?;

    // 2. Load suggestion from memvid (reuse shared singleton to avoid double flock)
    let store = gido::muse::shared_store::shared_muse_store()?;
    let values = store.get_json_by_scope("gido://muse/suggestion/").await?;
    let suggestions: Vec<Suggestion> = values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect();

    let suggestion = suggestions
        .iter()
        .find(|s| s.id == id)
        .ok_or_else(|| format!("Suggestion {} not found", id))?;

    // 3. Update confidence
    let new_confidence = FeedbackAction::Accept.update_confidence(suggestion.confidence);

    println!(
        "   {} Confidence: {:.2} -> {:.2}",
        "📊".blue(),
        suggestion.confidence,
        new_confidence
    );

    // 4. Apply suggestion (by type)
    let applied_path = apply_accepted_suggestion(suggestion)?;
    match suggestion.suggestion_type {
        SuggestionType::Skill => {
            println!(
                "   {} Skill saved: {}",
                "📜".purple(),
                applied_path.display()
            );
            println!(
                "   {} Run '/gido:muse' to use the learned skill",
                "💡".yellow()
            );
        }
        SuggestionType::Rule => {
            println!("   {} Rule saved: {}", "📋".blue(), applied_path.display());
        }
        SuggestionType::Hook => {
            println!("   {} Hook saved: {}", "🪝".cyan(), applied_path.display());
        }
    }

    println!();
    println!(
        "{} Feedback saved. Continue using GIDO to improve suggestions!",
        "💾".yellow()
    );

    Ok(())
}

/// Reject suggestion handler
pub async fn reject_suggestion(id: &str, reason: Option<String>) -> Result<(), String> {
    use gido::muse::feedback::{Feedback, FeedbackAction, FeedbackStore};

    println!("{} Rejecting suggestion: {}", "❌".red(), id.bold());

    // 1. Save feedback
    let feedback_store = FeedbackStore::new().await?;

    let feedback = Feedback::new(id.to_string(), FeedbackAction::Reject, reason.clone());

    feedback_store.save(&feedback).await?;

    // 2. Load suggestion from memvid (reuse shared singleton to avoid double flock)
    let store = gido::muse::shared_store::shared_muse_store()?;
    let values = store.get_json_by_scope("gido://muse/suggestion/").await?;
    let suggestions: Vec<Suggestion> = values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect();

    let suggestion = suggestions
        .iter()
        .find(|s| s.id == id)
        .ok_or_else(|| format!("Suggestion {} not found", id))?;

    // 3. Update confidence
    let new_confidence = FeedbackAction::Reject.update_confidence(suggestion.confidence);

    println!(
        "   {} Confidence: {:.2} -> {:.2}",
        "📊".blue(),
        suggestion.confidence,
        new_confidence
    );

    if let Some(r) = reason {
        println!("   {} Reason: {}", "💬".blue(), r);
    }

    println!();
    println!(
        "{} Feedback saved. Thanks for helping improve GIDO!",
        "💾".yellow()
    );

    Ok(())
}

fn apply_accepted_suggestion(suggestion: &Suggestion) -> Result<PathBuf, String> {
    write_accepted_suggestion_at(
        &gido::gido_paths::muse_generated_dir(),
        &gido::gido_paths::hooks_muse_dir(),
        suggestion,
    )
}

fn write_accepted_suggestion_at(
    muse_generated_dir: &Path,
    hooks_muse_dir: &Path,
    suggestion: &Suggestion,
) -> Result<PathBuf, String> {
    let path = accepted_suggestion_path(muse_generated_dir, hooks_muse_dir, suggestion);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {}", parent.display(), e))?;
    }
    std::fs::write(&path, &suggestion.content)
        .map_err(|e| format!("Failed to write {}: {}", path.display(), e))?;
    Ok(path)
}

fn accepted_suggestion_path(
    muse_generated_dir: &Path,
    hooks_muse_dir: &Path,
    suggestion: &Suggestion,
) -> PathBuf {
    let slug = suggestion_slug(suggestion);
    match suggestion.suggestion_type {
        SuggestionType::Skill => muse_generated_dir
            .join("skills")
            .join(&slug)
            .join("SKILL.md"),
        SuggestionType::Rule => muse_generated_dir
            .join("rules")
            .join(format!("{}.md", slug)),
        SuggestionType::Hook => hooks_muse_dir.join(format!("{}.md", slug)),
    }
}

fn suggestion_slug(suggestion: &Suggestion) -> String {
    let value = format!("{}-{}", suggestion.title, suggestion.id);
    let mut slug = String::new();
    let mut last_was_dash = false;

    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_was_dash = false;
        } else if !last_was_dash {
            slug.push('-');
            last_was_dash = true;
        }
    }

    let slug = slug.trim_matches('-');
    if slug.is_empty() {
        "suggestion".to_string()
    } else {
        slug.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use tempfile::TempDir;

    fn suggestion(suggestion_type: SuggestionType, title: &str) -> Suggestion {
        Suggestion {
            id: "sug-123".to_string(),
            suggestion_type,
            title: title.to_string(),
            content: "accepted content".to_string(),
            confidence: 0.9,
            source_pattern_id: None,
            created_at: Utc::now(),
        }
    }

    #[test]
    fn accepted_suggestion_path_routes_rule_to_generated_rules() {
        let path = accepted_suggestion_path(
            Path::new("/tmp/generated"),
            Path::new("/tmp/hooks"),
            &suggestion(SuggestionType::Rule, "Code Style Rule"),
        );

        assert_eq!(
            path,
            Path::new("/tmp/generated")
                .join("rules")
                .join("code-style-rule-sug-123.md")
        );
    }

    #[test]
    fn accepted_suggestion_path_routes_skill_to_skill_file() {
        let path = accepted_suggestion_path(
            Path::new("/tmp/generated"),
            Path::new("/tmp/hooks"),
            &suggestion(SuggestionType::Skill, "Rust Skill"),
        );

        assert_eq!(
            path,
            Path::new("/tmp/generated")
                .join("skills")
                .join("rust-skill-sug-123")
                .join("SKILL.md")
        );
    }

    #[test]
    fn write_accepted_suggestion_creates_parent_and_file() {
        let dir = TempDir::new().expect("temp dir");
        let generated = dir.path().join("generated");
        let hooks = dir.path().join("hooks");
        let suggestion = suggestion(SuggestionType::Hook, "PreTool Hook");

        let path = write_accepted_suggestion_at(&generated, &hooks, &suggestion)
            .expect("suggestion should be written");

        assert_eq!(path, hooks.join("pretool-hook-sug-123.md"));
        assert_eq!(
            std::fs::read_to_string(path).expect("suggestion content"),
            "accepted content"
        );
    }

    #[test]
    fn suggestion_slug_falls_back_for_non_ascii_titles() {
        let suggestion = suggestion(SuggestionType::Rule, "규칙");

        assert_eq!(suggestion_slug(&suggestion), "sug-123");
    }
}
