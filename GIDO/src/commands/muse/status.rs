//! Status command handlers
//!
//! MUSE status, statistics, and evolution

use colored::Colorize;

/// Show MUSE status
pub async fn show_status(memory_domain: Option<String>) -> Result<(), String> {
    use gido::gido_paths;
    use std::path::Path;

    println!("{} MUSE System Status\n", "🔍".cyan());

    // Show memory domains if domains/ exists
    let muse_dir = gido_paths::muse_dir();
    if muse_dir.join("domains").exists() {
        let mgr = gido::muse::memory_domain::MemoryDomainManager::from_project();
        if let Ok(domains) = mgr.list() {
            if !domains.is_empty() {
                println!("\n## Memory Domains");
                for d in &domains {
                    let marker = if memory_domain.as_deref() == Some(&d.name) {
                        " ← filtered"
                    } else {
                        ""
                    };
                    println!(
                        "  {} — {} ({}+, {:.0}%+){}",
                        d.name,
                        d.description,
                        d.thresholds.min_occurrences,
                        d.thresholds.min_confidence * 100.0,
                        marker
                    );
                }
                println!();
            }
        }
    } else if muse_dir.join("instincts.jsonl").exists() {
        println!("⚠ MUSE data in legacy format. Run `gido muse migrate` to upgrade.\n");
    }

    // Check file existence
    let check_file = |name: &str, path: &Path| {
        let icon = if path.exists() { "✅" } else { "❌" };
        println!(
            "  {} {} ({} bytes)",
            icon,
            name,
            if path.exists() {
                std::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
            } else {
                0
            }
        );
    };

    // Instincts count — filter by memory_domain if specified
    let instinct_count = {
        use gido::muse::instincts::InstinctStore;
        let store = InstinctStore::from_project();
        if let Some(ref domain) = memory_domain {
            store.list_all_for_domain(domain).unwrap_or_default().len()
        } else {
            store.list_all().unwrap_or_default().len()
        }
    };

    println!("Data Files:");
    check_file("observations.jsonl", &gido_paths::muse_observations_jsonl());
    check_file("patterns.jsonl", &gido_paths::muse_patterns_jsonl());
    // Count instincts.jsonl separately for display
    let instincts_jsonl = gido_paths::muse_instincts_jsonl();
    let jsonl_count = if instincts_jsonl.exists() {
        std::fs::read_to_string(&instincts_jsonl)
            .map(|c| c.lines().filter(|l| !l.trim().is_empty()).count())
            .unwrap_or(0)
    } else {
        0
    };
    // personal_count = total - jsonl (since list_all() includes both)
    let personal_count = instinct_count.saturating_sub(jsonl_count);
    println!(
        "  {} instincts ({} total: {} in jsonl, {} in personal/)",
        if instinct_count > 0 { "✅" } else { "⚪" },
        instinct_count,
        jsonl_count,
        personal_count
    );
    check_file("suggestions.jsonl", &gido_paths::muse_suggestions_jsonl());
    check_file("feedback.jsonl", &gido_paths::muse_feedback_jsonl());

    check_file("context.jsonl", &gido_paths::muse_context_jsonl());

    println!("\nMarkdown Files:");
    check_file("SOUL.md", &gido_paths::soul_md());
    check_file("MEMORY.md", &gido_paths::memory_md());
    check_file("HEARTBEAT.md", &gido_paths::heartbeat_md());

    // 6-layer context status
    let context_path = gido_paths::muse_context_jsonl();
    if context_path.exists() {
        use gido::muse::context::{ContextCollectorService, ContextLayer};
        if let Ok(service) = ContextCollectorService::new() {
            if let Ok(status) = service.status() {
                if status.total_items > 0 {
                    println!("\n6-Layer Context ({} items):", status.total_items);
                    for layer in ContextLayer::all() {
                        let count = status.items_per_layer.get(layer.as_str()).unwrap_or(&0);
                        let icon = if *count > 0 { "  ✅" } else { "  ❌" };
                        println!(
                            "{} Layer {}: {} - {} items",
                            icon,
                            layer.priority(),
                            layer.korean_name(),
                            count
                        );
                    }
                    println!("\n  Run 'gido muse collect' to refresh context");
                } else {
                    println!("\n6-Layer Context: ⚪ Empty");
                    println!("  Run 'gido muse collect' to populate context");
                }
            }
        }
    } else {
        println!("\n6-Layer Context: ⚪ Not collected");
        println!("  Run 'gido muse collect' to start context collection");
    }

    Ok(())
}

/// Show MUSE statistics
pub async fn show_stats() -> Result<(), String> {
    use gido::gido_paths;
    use gido::muse::feedback::{FeedbackAction, FeedbackStore};
    use gido::muse::generators::Suggestion;
    use gido::muse::storage::JsonlStorage;

    println!("{} MUSE Statistics\n", "📊".cyan());

    let feedback_store = FeedbackStore::new(&gido_paths::muse_feedback_jsonl());

    // Overall feedback statistics
    let all_feedback = feedback_store.load_all().await?;

    let accept_count = all_feedback
        .iter()
        .filter(|f| f.action == FeedbackAction::Accept)
        .count();

    let reject_count = all_feedback
        .iter()
        .filter(|f| f.action == FeedbackAction::Reject)
        .count();

    println!("Feedback:");
    println!("  Total: {}", all_feedback.len());
    println!("  {} Accept: {}", "✅".green(), accept_count);
    println!("  {} Reject: {}", "❌".red(), reject_count);

    if !all_feedback.is_empty() {
        let rate = accept_count as f64 / all_feedback.len() as f64;
        println!("  Accept Rate: {:.1}%", rate * 100.0);
    }

    // Pattern/suggestion counts
    let pattern_storage = JsonlStorage::new(gido_paths::muse_patterns_jsonl());
    let suggestion_storage = JsonlStorage::new(gido_paths::muse_suggestions_jsonl());

    let pattern_count: Vec<serde_json::Value> =
        pattern_storage.load_all().await.unwrap_or_default();
    let suggestion_count: Vec<Suggestion> = suggestion_storage.load_all().await.unwrap_or_default();

    println!("\nPatterns & Suggestions:");
    println!("  Patterns Detected: {}", pattern_count.len());
    println!("  Suggestions Generated: {}", suggestion_count.len());

    Ok(())
}

/// Generate evolution proposals
pub async fn evolve(domain_filter: Option<String>) -> Result<(), String> {
    use gido::muse::domains::InstinctClusterer;
    use gido::muse::evolve::EvolutionGenerator;
    use gido::muse::instincts::InstinctStore;

    println!("{} Analyzing instincts for evolution...\n", "🧬".cyan());

    // 1. Load instincts
    let store = InstinctStore::from_project();
    let instincts = store.list_all()?;

    if instincts.is_empty() {
        println!(
            "{} No instincts found. Learn more patterns first!",
            "ℹ".blue()
        );
        println!("   Run 'gido muse analyze' to detect patterns.");
        return Ok(());
    }

    println!("{} Loaded {} instincts\n", "📊".blue(), instincts.len());

    // 2. Run evolution generator
    let generator = EvolutionGenerator::new();

    let proposals = if let Some(domain_name) = domain_filter {
        // Validate domain name by parsing it
        let clusterer = InstinctClusterer::new();
        let _domain = clusterer.parse_domain(&domain_name);

        let filtered: Vec<_> = instincts
            .iter()
            .filter(|i| i.category == domain_name)
            .cloned()
            .collect();

        generator.generate(&filtered)
    } else {
        // All domains
        generator.generate(&instincts)
    };

    if proposals.is_empty() {
        println!("{} No domains ready for evolution.", "ℹ".blue());
        println!("   Requirements: 500+ occurrences, 95%+ confidence (or per-domain config)\n");

        // Domain status
        let clusters = generator.clusterer.cluster(&instincts);

        for (domain, instincts) in clusters {
            println!("  {} ({} instincts)", domain, instincts.len());
        }

        return Ok(());
    }

    // 3. Output proposals
    println!(
        "{} Found {} evolution proposals:\n",
        "✅".green(),
        proposals.len()
    );

    for (i, proposal) in proposals.iter().enumerate() {
        println!("{}. {}", i + 1, proposal.suggested_skill_name);
        println!("   {}", proposal.description());
        println!("   Instincts: {}", proposal.instincts.join(", "));
        println!();
    }

    // 4. Save
    generator.save_proposals(&proposals).await?;

    println!(
        "{} Proposals saved to .gido/muse/proposals.jsonl",
        "💾".yellow()
    );
    println!(
        "{} Review proposals and accept applicable ones",
        "💡".yellow()
    );

    Ok(())
}
