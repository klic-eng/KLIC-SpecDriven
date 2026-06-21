//! Suggest command handlers
//!
//! Suggestion generation and context collection

use colored::Colorize;

/// Generate suggestions from patterns
pub async fn run_suggest(self_correct: bool) -> Result<(), String> {
    use gido::muse::analyzers::AnalyzerResult;
    use gido::muse::generators::GeneratorEngine;
    use gido::muse::self_correction::rules::ValidationContext;
    use gido::muse::self_correction::SelfCorrectionEngine;

    println!(
        "{}",
        "\n═══════════════════════════════════════════════════════════════".cyan()
    );
    println!("{}", "  MUSE Pattern Generator".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    println!();

    println!("{} Loading pattern data...", "🔍".cyan());

    // 1. Load observations from memvid
    let mut patterns: Vec<serde_json::Value> = Vec::new();
    let mut obs_count = 0;

    let store = gido::muse::shared_store::shared_muse_store()?;
    if let Ok(data) = store
        .get_json_by_scope(gido::muse::scopes::ScopeRegistry::MUSE_OBSERVATION)
        .await
    {
        obs_count = data.len();
        patterns.extend(data);
    }

    // 2. Always load instincts (merge)
    let mut instinct_count = 0;

    if let Ok(instincts_json) = store
        .get_json_by_scope(gido::muse::scopes::ScopeRegistry::MUSE_INSTINCT)
        .await
    {
        instinct_count = instincts_json.len();
        for i in instincts_json {
            // Extract pattern, trigger, action fields from raw JSON
            let pattern = i.get("pattern").and_then(|v| v.as_str()).unwrap_or("");
            let trigger = i.get("trigger").and_then(|v| v.as_str()).unwrap_or("");
            let action = i.get("action").and_then(|v| v.as_str()).unwrap_or("");
            let domain = i.get("domain").and_then(|v| v.as_str()).unwrap_or("");
            let confidence = i.get("confidence").and_then(|v| v.as_f64()).unwrap_or(0.5);
            let occurrences = i.get("occurrences").and_then(|v| v.as_u64()).unwrap_or(1) as usize;
            let evidence = i.get("evidence").and_then(|v| v.as_str()).unwrap_or("");
            let id = i.get("id").and_then(|v| v.as_str()).unwrap_or("unknown");

            patterns.push(serde_json::json!({
                "id": id,
                "pattern": pattern,  // Use original pattern field
                "trigger": trigger,
                "action": action,
                "confidence": confidence,
                "occurrences": occurrences,
                "domain": domain,
                "evidence": evidence,
                "source": "instincts"
            }));
        }
    }

    // 3. Output results
    if patterns.is_empty() {
        println!("{} No pattern data found.", "ℹ".blue());
        println!("{} Run 'gido muse collect' first", "💡".yellow());
        return Ok(());
    }

    println!(
        "{} Loaded {} patterns (observations: {}, instincts: {})",
        "✓".green(),
        patterns.len(),
        obs_count,
        instinct_count
    );
    println!();

    // 4. Analyze patterns
    println!("{} Analyzing patterns...", "🔬".cyan());
    // Use low threshold for merged observations + instincts data (high diversity)
    let analysis_engine = gido::muse::analyzers::AnalysisEngine::new()
        .with_jaccard_threshold(0.15) // Very low threshold for similar pattern detection
        .with_min_confidence(0.05); // Allow low confidence (min 2/49 ≈ 0.04)
    let patterns_json =
        serde_json::to_value(&patterns).map_err(|e| format!("Data serialization failed: {}", e))?;

    let analyzed: Vec<AnalyzerResult> = analysis_engine.analyze_all(&patterns_json);

    if analyzed.is_empty() {
        println!("{} No new patterns detected in analysis.", "ℹ".blue());
        println!(
            "{} Check existing instincts.jsonl or suggestions.jsonl.",
            "💡".yellow()
        );
        println!(
            "{} Run 'gido muse suggestions' to view existing suggestions.",
            "💡".yellow()
        );
        return Ok(());
    }

    println!("{} {} patterns detected", "✓".green(), analyzed.len());

    // 5. Save patterns to memvid
    for (i, pattern) in analyzed.iter().enumerate() {
        let uri = format!("{}{}", gido::muse::scopes::ScopeRegistry::MUSE_PATTERN, i);
        let json = serde_json::to_value(pattern)
            .map_err(|e| format!("Failed to serialize pattern: {}", e))?;
        let content = json.to_string();
        store
            .put_and_commit(&uri, &uri, content.as_bytes(), vec![])
            .await
            .ok();
    }

    // 6. Run generator
    println!("{} Generating suggestions...", "🎨".purple());
    let engine = GeneratorEngine::new(store.clone());
    let mut suggestions = engine.generate_all(&analyzed);

    if suggestions.is_empty() {
        println!("{} No suggestions generated.", "ℹ".blue());
        println!(
            "{} Patterns may not meet thresholds (confidence >= 0.7).",
            "💡".yellow()
        );
        return Ok(());
    }

    // 7. Self-Correction validation (optional)
    if self_correct {
        println!("{} Running self-correction validation...", "🔄".cyan());

        let correction_engine = SelfCorrectionEngine::with_gido_rules();
        let mut validated = Vec::new();
        let mut rejected = Vec::<(gido::muse::generators::Suggestion, String)>::new();

        for suggestion in &suggestions {
            // Create context from suggestion
            let context = ValidationContext::new(&suggestion.title).with_spec(&suggestion.content);

            let feedback = correction_engine.get_feedback(&context);

            if feedback.is_empty() {
                validated.push(suggestion.clone());
            } else {
                // Get first feedback reason for rejection
                let reason = feedback
                    .first()
                    .map(|f| f.issue.clone())
                    .unwrap_or_else(|| "Rule violation detected".to_string());
                rejected.push((suggestion.clone(), reason));
            }
        }

        // Report rejected suggestions
        if !rejected.is_empty() {
            println!("{} {} suggestions pending:", "⚠".yellow(), rejected.len());
            for (sug, reason) in &rejected {
                println!("  - {} ({})", sug.title, reason);
            }
        }

        println!(
            "{} {} suggestions validated / {} pending",
            "✓".green(),
            validated.len(),
            rejected.len()
        );

        suggestions = validated;
    }

    if suggestions.is_empty() {
        println!(
            "{} No suggestions remaining after self-correction.",
            "ℹ".blue()
        );
        return Ok(());
    }

    // 8. Save to suggestions.jsonl
    println!("{} Saving suggestions...", "💾".yellow());
    engine.save_suggestions(&suggestions).await?;

    // 9. Output results
    println!();
    println!("{}", "✅ Generated Suggestions:".green().bold());

    for (i, suggestion) in suggestions.iter().enumerate() {
        let icon = match suggestion.suggestion_type {
            gido::muse::generators::SuggestionType::Skill => "📜",
            gido::muse::generators::SuggestionType::Rule => "📋",
            gido::muse::generators::SuggestionType::Hook => "🪝",
        };

        println!(
            "  {} {}. {} (confidence: {:.2})",
            icon,
            i + 1,
            suggestion.title.bold(),
            suggestion.confidence
        );
    }

    println!();
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    println!(
        "{} Saved to {}",
        "💾".yellow(),
        ".gido/muse/runtime/suggestions.jsonl".cyan()
    );
    println!(
        "{} Run 'gido muse suggestions' to view details",
        "💡".yellow()
    );
    println!(
        "{} Run 'gido muse accept <id>' to apply a suggestion (Phase 5)",
        "💡".yellow()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );

    // === Deficiency Pattern Learning ===
    {
        use gido::lacuna::learner::DeficiencyLearner;
        use gido::lacuna::store::DeficiencyStore;

        let store = DeficiencyStore::from_project();
        let all_events = store.load_all_events().unwrap_or_default();
        if !all_events.is_empty() {
            let learner = DeficiencyLearner::new();
            let instincts = learner.learn_from_events(&all_events);
            if !instincts.is_empty() {
                println!();
                println!("{}", "  📌 스펙 결핍 패턴 (Eros Cycle)".yellow().bold());
                println!("{}", "  ─────────────────────────────".dimmed());
                for inst in &instincts {
                    println!("    • {} ({:.0}%)", inst.action, inst.confidence * 100.0);
                }
                println!();
            }
        }
    }

    // === Deficiency Suggestions from latest gap analysis ===
    {
        use gido::lacuna::suggestions::generate_suggestions;

        let specs_dir = crate::gido_paths::specs_dir();
        if specs_dir.exists() {
            if let Ok(entries) = std::fs::read_dir(&specs_dir) {
                let mut any_suggestions = false;
                for entry in entries.filter_map(|e| e.ok()) {
                    let spec_dir = entry.path();
                    if !spec_dir.is_dir() {
                        continue;
                    }
                    if let Ok(gap_result) = crate::commands::gap::analyze_spec(&spec_dir) {
                        if let Some(ref lacuna) = gap_result.lacuna {
                            let suggestions = generate_suggestions(lacuna);
                            if !suggestions.is_empty() {
                                if !any_suggestions {
                                    println!(
                                        "{}",
                                        "  💡 결핍 개선 제안 (DeficiencySuggestion)"
                                            .yellow()
                                            .bold()
                                    );
                                    println!(
                                        "{}",
                                        "  ─────────────────────────────────────".dimmed()
                                    );
                                    any_suggestions = true;
                                }
                                let spec_name = spec_dir
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .unwrap_or("unknown");
                                println!("    {} {}:", "📜".cyan(), spec_name.bold());
                                for s in suggestions.iter().take(5) {
                                    let icon = match s.suggestion_type {
                                        gido::lacuna::types::DeficiencySuggestionType::AddRequirement => "🔴",
                                        gido::lacuna::types::DeficiencySuggestionType::FixLayer => "🔒",
                                        gido::lacuna::types::DeficiencySuggestionType::BacklogDefer => "📋",
                                    };
                                    println!("      {} [P{}] {}", icon, s.priority, s.description);
                                }
                            }
                        }
                    }
                }
                if any_suggestions {
                    println!();
                }
            }
        }
    }

    Ok(())
}

fn observations_to_value(observations: &[serde_json::Value]) -> Result<serde_json::Value, String> {
    serde_json::to_value(observations)
        .map_err(|e| format!("Observation serialization failed: {}", e))
}

fn json_pretty_string<T: serde::Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|e| format!("JSON serialization failed: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observations_to_value_serializes_observation_list() {
        let observations = vec![serde_json::json!({"event": "test"})];

        let value = observations_to_value(&observations).expect("observations should serialize");

        assert!(value.is_array());
    }
}

/// List pending suggestions
pub async fn run_suggestions() -> Result<(), String> {
    use gido::muse::generators::GeneratorEngine;

    println!(
        "{}",
        "\n═══════════════════════════════════════════════════════════════".cyan()
    );
    println!("{}", "  Pending Suggestions".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    println!();

    let store = gido::muse::shared_store::shared_muse_store()?;
    let engine = GeneratorEngine::new(store);
    let suggestions = engine.load_suggestions().await?;

    if suggestions.is_empty() {
        println!("{} No pending suggestions.", "ℹ".blue());
        println!(
            "{} Run 'gido muse suggest' to generate suggestions.",
            "💡".yellow()
        );
        return Ok(());
    }

    for (i, suggestion) in suggestions.iter().enumerate() {
        let icon = match suggestion.suggestion_type {
            gido::muse::generators::SuggestionType::Skill => "📜",
            gido::muse::generators::SuggestionType::Rule => "📋",
            gido::muse::generators::SuggestionType::Hook => "🪝",
        };

        println!(
            "{} {}. {}",
            icon,
            (i + 1).to_string().bold(),
            suggestion.title.bold()
        );
        println!("   {} ID: {}", "📌".blue(), suggestion.id);
        println!(
            "   {} Confidence: {:.2}",
            "📊".blue(),
            suggestion.confidence
        );
        println!("   {} Type: {:?}", "🏷️ ".blue(), suggestion.suggestion_type);
        println!();
    }

    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );

    Ok(())
}

/// Context collection command
pub async fn run_collect(layer: Option<String>, parallel: bool, reset: bool) -> Result<(), String> {
    use gido::muse::context::{ContextCollectorService, ContextLayer};

    println!(
        "{}",
        "\n═══════════════════════════════════════════════════════════════".cyan()
    );
    println!("{}", "  MUSE Context Collector".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    println!();

    let service = ContextCollectorService::new()?;

    // Reset if requested
    if reset {
        println!("{} Clearing existing context...", "[INFO]".yellow());
        service.clear().await?;
        println!();
    }

    let summary = if let Some(layer_name) = layer {
        // Collect specific layer
        let layer_enum = ContextLayer::parse(&layer_name)
            .ok_or_else(|| format!("Unknown layer: {}", layer_name))?;

        println!(
            "{} Collecting layer: {}",
            "[INFO]".cyan(),
            layer_enum.korean_name()
        );
        println!();

        let mut items_per_layer = std::collections::HashMap::new();
        let count = service.collect_layer(layer_enum).await?;
        items_per_layer.insert(layer_enum.as_str().to_string(), count);

        gido::muse::context::ContextCollectionSummary::new(items_per_layer)
    } else if parallel {
        // Collect all layers in parallel
        service.collect_layers_parallel(ContextLayer::all()).await?
    } else {
        // Collect all layers sequentially
        service.collect_all().await?
    };

    println!();
    println!("{}", "Collection Summary:".bold());
    println!("  Total Items: {}", summary.total_items);
    println!("  Layers Collected: {}", summary.layers_collected.len());
    for layer in &summary.layers_collected {
        let count = summary.items_per_layer.get(layer).unwrap_or(&0);
        println!("    - {}: {} items", layer, count);
    }

    // Generate observations.jsonl
    println!();
    println!("{} Generating observation data...", "🔍".cyan());
    let observations_count = generate_observations_from_context().await?;

    println!();
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    println!("{} Saved context to memvid store", "💾".yellow());
    println!(
        "{} Generated {} observations to {}",
        "💾".yellow(),
        observations_count,
        ".gido/muse/observations.jsonl".cyan()
    );
    println!(
        "{} Run 'gido muse status' to view collection status",
        "💡".yellow()
    );
    println!(
        "{} Run 'gido analyze muse' to analyze patterns",
        "💡".yellow()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );

    Ok(())
}

/// Generate observations from context into memvid
async fn generate_observations_from_context() -> Result<usize, String> {
    use gido::muse::scopes::ScopeRegistry;
    use serde_json::json;

    let store = gido::muse::shared_store::shared_muse_store()?;

    // Load context from memvid
    let contexts = store.get_json_by_scope(ScopeRegistry::MUSE_CONTEXT).await?;

    if contexts.is_empty() {
        println!("{} context is empty", "⚠".yellow());
        return Ok(0);
    }

    // Convert context → observations
    let mut count = 0;
    for (i, ctx) in contexts.iter().enumerate() {
        let layer = ctx
            .get("layer")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        let content = ctx.get("content").and_then(|v| v.as_str()).unwrap_or("");
        let source = ctx.get("source").and_then(|v| v.as_str()).unwrap_or("");
        let confidence = ctx
            .get("metadata")
            .and_then(|m| m.get("confidence"))
            .and_then(|v| v.as_f64())
            .unwrap_or(0.5);

        // Extract specific pattern name from ID (e.g., "ctx-result<t,e>-001" → "result<t,e>")
        let ctx_id = ctx.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let specific_pattern = if ctx_id.starts_with("ctx-") {
            // Extract "pattern-name" from "ctx-pattern-name-xxxx" format
            ctx_id
                .trim_start_matches("ctx-")
                .rsplit_once('-')
                .map(|(name, _)| name.to_string())
                .unwrap_or_else(|| layer.to_string())
        } else {
            layer.to_string()
        };

        let obs = json!({
            "id": format!("obs_{:04x}", i),
            "pattern": specific_pattern,
            "trigger": source,
            "action": content,
            "confidence": confidence,
            "occurrences": 1,
            "domain": layer,
            "evidence": [],
            "source": "context",
            "created_at": chrono::Utc::now().to_rfc3339()
        });

        let json_str = serde_json::to_string(&obs)
            .map_err(|e| format!("Failed to serialize observation: {}", e))?;

        store
            .put_and_commit(
                &format!("{}{:04x}", ScopeRegistry::MUSE_OBSERVATION, i),
                &format!("obs_{:04x}", i),
                json_str.as_bytes(),
                vec![("type", "observation"), ("domain", layer)],
            )
            .await?;
        count += 1;
    }

    println!("{} Generated {} observation records", "✓".green(), count);

    Ok(count)
}

/// Analyze observation data (pattern extraction)
pub async fn run_analyze(
    min_confidence: f64,
    jaccard_threshold: f64,
    min_support: usize,
    json_output: bool,
) -> Result<(), String> {
    use gido::muse::analyzers::AnalysisEngine;

    if !json_output {
        println!(
            "{}",
            "\n═══════════════════════════════════════════════════════════════".cyan()
        );
        println!("{}", "  MUSE Pattern Analysis".cyan().bold());
        println!(
            "{}",
            "═══════════════════════════════════════════════════════════════".cyan()
        );
        println!();
    }

    // Load observations from memvid
    let store = gido::muse::shared_store::shared_muse_store()?;
    let observations = store
        .get_json_by_scope(gido::muse::scopes::ScopeRegistry::MUSE_OBSERVATION)
        .await?;

    if observations.is_empty() {
        if json_output {
            println!("[]");
        } else {
            println!("{} observations is empty", "ℹ".blue());
            println!("{} Run 'gido muse collect' first", "💡".yellow());
        }
        return Ok(());
    }

    if !json_output {
        println!(
            "{} Loaded {} observation records",
            "✓".green(),
            observations.len()
        );
        println!();
    }

    // Create analysis engine
    if !json_output {
        println!("{} Analyzing patterns...", "🔬".cyan());
    }
    let engine = AnalysisEngine::new()
        .with_min_confidence(min_confidence)
        .with_jaccard_threshold(jaccard_threshold)
        .with_gsp_support(min_support);

    // Run analysis
    let observations_value = observations_to_value(&observations)?;
    let results = engine.analyze_all(&observations_value);

    if results.is_empty() {
        if json_output {
            println!("[]");
        } else {
            println!("{} No new patterns detected", "ℹ".blue());
            println!("{} Collect more data or lower thresholds", "💡".yellow());
        }
        return Ok(());
    }

    // Output results
    if json_output {
        println!("{}", json_pretty_string(&results)?);
    } else {
        println!("{} {} patterns detected", "✓".green(), results.len());
        for (i, result) in results.iter().enumerate() {
            let type_name = match result {
                gido::muse::analyzers::AnalyzerResult::PatternDetected { .. } => "Pattern",
                gido::muse::analyzers::AnalyzerResult::SequencePattern { .. } => "Sequence",
                gido::muse::analyzers::AnalyzerResult::ErrorPattern { .. } => "Error",
            };
            println!(
                "  {}. {} [{}] (confidence: {:.2})",
                i + 1,
                result.id(),
                type_name,
                result.confidence()
            );
        }
    }

    // Save to memvid-backed store via shared MuseStore
    let store = gido::muse::shared_store::shared_muse_store()?;
    for result in results.iter() {
        let uri = format!(
            "{}{}",
            gido::muse::scopes::ScopeRegistry::MUSE_PATTERN,
            result.id()
        );
        let json = serde_json::to_string(result)
            .map_err(|e| format!("Failed to serialize pattern: {}", e))?;
        store
            .put_and_commit(&uri, result.id(), json.as_bytes(), vec![])
            .await?;
    }

    println!();
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    println!(
        "{} Saved {} patterns to {}",
        "💾".yellow(),
        results.len(),
        "knowledge.muse".cyan()
    );
    println!(
        "{} Run 'gido muse suggest' to generate suggestions",
        "💡".yellow()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );

    Ok(())
}
