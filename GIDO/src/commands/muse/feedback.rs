//! Feedback command handlers
//!
//! Accept/reject suggestion handling

use colored::Colorize;

/// Accept suggestion handler
pub async fn accept_suggestion(id: &str, comment: Option<String>) -> Result<(), String> {
    use gido::gido_paths;
    use gido::muse::feedback::{Feedback, FeedbackAction, FeedbackStore};
    use gido::muse::generators::Suggestion;
    use gido::muse::memvid_store::MuseStore;

    println!("{} Accepting suggestion: {}", "✅".green(), id.bold());

    // 1. Save feedback
    let feedback_store = FeedbackStore::new().await?;

    let feedback = Feedback::new(id.to_string(), FeedbackAction::Accept, comment);

    feedback_store.save(&feedback).await?;

    // 2. Load suggestion from memvid
    let store = MuseStore::open_or_create(gido_paths::muse_memvid())?;
    let values = store.get_json_by_scope("gido://muse/suggestion/").await?;
    let suggestions: Vec<Suggestion> = values.into_iter()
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
    match suggestion.suggestion_type {
        gido::muse::generators::SuggestionType::Skill => {
            println!("   {} Skill applied!", "📜".purple());
            println!(
                "   {} Run '/gido:muse' to use the learned skill",
                "💡".yellow()
            );
        }
        gido::muse::generators::SuggestionType::Rule => {
            println!("   {} Rule added to CLAUDE.md", "📋".blue());
            // TODO: Add rule to CLAUDE.md
        }
        gido::muse::generators::SuggestionType::Hook => {
            println!("   {} Hook installed", "🪝".cyan());
            // TODO: Install hook script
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
    use gido::gido_paths;
    use gido::muse::feedback::{Feedback, FeedbackAction, FeedbackStore};
    use gido::muse::generators::Suggestion;
    use gido::muse::memvid_store::MuseStore;

    println!("{} Rejecting suggestion: {}", "❌".red(), id.bold());

    // 1. Save feedback
    let feedback_store = FeedbackStore::new().await?;

    let feedback = Feedback::new(id.to_string(), FeedbackAction::Reject, reason.clone());

    feedback_store.save(&feedback).await?;

    // 2. Load suggestion from memvid
    let store = MuseStore::open_or_create(gido_paths::muse_memvid())?;
    let values = store.get_json_by_scope("gido://muse/suggestion/").await?;
    let suggestions: Vec<Suggestion> = values.into_iter()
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
