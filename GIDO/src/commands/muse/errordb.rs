//! ErrorDb CLI Command Handler
//!
//! CLI subcommands for Error Knowledge Base management.
//! Integrates with hooks for automated error tracking and suggestion.

use gido::gido_paths;
use gido::muse::errordb::classifier::ErrorClassifier;
use gido::muse::errordb::search::ErrorDbSearch;
use gido::muse::errordb::store::ErrorDbStore;
use gido::muse::errordb::types::{ErrorEntry, ErrorSolution};
use std::collections::HashMap;

fn get_store() -> ErrorDbStore {
    ErrorDbStore::new(gido_paths::muse_dir())
}

/// Track an error (called by hooks)
pub async fn run_track(
    tool: String,
    error_type: Option<String>,
    message: String,
    file: Option<String>,
    context: Option<String>,
) -> Result<(), String> {
    let store = get_store();
    let classified = ErrorClassifier::classify(&message);
    let actual_type = error_type
        .filter(|t| t != "auto")
        .unwrap_or_else(|| classified.error_type.clone());

    // Parse line number from context if present (format: "tags:xxx,line:42")
    let line_number = context.as_ref().and_then(|c| {
        c.split(',')
            .find_map(|part| part.strip_prefix("line:").and_then(|n| n.parse().ok()))
    });

    let entry = ErrorEntry::new(tool, actual_type, message, file, Some(line_number.unwrap_or(0)));
    store.track(entry).await?;
    Ok(())
}

/// Suggest solutions (stdout for hooks)
pub async fn run_suggest(
    query: Option<String>,
    file: Option<String>,
    limit: usize,
) -> Result<(), String> {
    let store = get_store();
    let solutions = store.load_solutions().await?;

    if solutions.is_empty() {
        return Ok(());
    }

    let search_query = if let Some(q) = query {
        q
    } else if let Some(ref fp) = file {
        let recent = store.recent_errors_by_file(fp, 1).await?;
        match recent.first() {
            Some(e) => e.error_message.clone(),
            None => return Ok(()),
        }
    } else {
        return Ok(());
    };

    let search = ErrorDbSearch::new();
    let results = search.search(&search_query, &solutions, limit);

    if !results.is_empty() {
        print!("{}", ErrorDbSearch::format_suggestions(&results));
    }

    Ok(())
}

/// Record error resolution
pub async fn run_resolve(error_id: String, resolution: String) -> Result<(), String> {
    let store = get_store();
    store.resolve_error(&error_id, resolution).await?;
    println!("Resolved: {}", error_id);
    Ok(())
}

/// Analyze error patterns and generate solutions
pub async fn run_analyze(auto: bool) -> Result<(), String> {
    let store = get_store();
    let errors = store.load_errors().await?;
    let mut solutions = store.load_solutions().await?;

    if errors.is_empty() {
        if !auto {
            println!("No errors to analyze.");
        }
        return Ok(());
    }

    // Group resolved errors by type+tags
    let resolved: Vec<&ErrorEntry> = errors.iter().filter(|e| e.resolved).collect();
    let mut groups: HashMap<String, Vec<&ErrorEntry>> = HashMap::new();

    for entry in &resolved {
        let key = format!("{}:{}", entry.error_type, entry.file_path.as_deref().unwrap_or(""));
        groups.entry(key).or_default().push(entry);
    }

    let mut new_solutions = 0;
    for (_key, group) in &groups {
        // Only create solutions for patterns with 3+ occurrences
        if group.len() < 3 {
            continue;
        }

        let pattern = &group[0].error_message;
        let resolution = group
            .iter()
            .filter_map(|e| e.resolution.as_ref())
            .next()
            .cloned()
            .unwrap_or_default();

        if resolution.is_empty() {
            continue;
        }

        // Check if solution already exists
        let exists = solutions
            .iter()
            .any(|s| s.error_pattern == *pattern || s.solution == resolution);

        if !exists {
            let mut solution = ErrorSolution::new(
                pattern.clone(),
                resolution,
                vec![group[0].error_type.clone()],
            );
            // Record apply count based on group size
            for _ in 0..group.len() {
                solution.record_apply(true);
            }
            solutions.push(solution);
            new_solutions += 1;
        }
    }

    if new_solutions > 0 {
        store.save_all_solutions(&solutions).await?;
    }

    if !auto {
        let stats = store.stats().await?;
        println!("Error DB Analysis Complete:");
        println!("  Total errors: {}", stats.total_errors);
        println!("  Resolved: {}", stats.resolved_count);
        // H1 FIX: stats() reads from disk AFTER save_all_solutions, so total_solutions already includes new_solutions
        println!(
            "  Solutions: {} ({} new)",
            stats.total_solutions, new_solutions
        );
    }

    Ok(())
}

/// Show error statistics
pub async fn run_stats() -> Result<(), String> {
    let store = get_store();
    let stats = store.stats().await?;

    println!("Error Knowledge Base Stats:");
    println!("  Total errors tracked: {}", stats.total_errors);
    println!(
        "  Resolved: {} | Unresolved: {}",
        stats.resolved_count, stats.unresolved_count
    );
    println!("  Solutions in KB: {}", stats.total_solutions);

    println!("\n  By error type:");
    for (t, c) in &stats.by_type {
        println!("    {}: {}", t, c);
    }

    println!("\n  By tool:");
    for (t, c) in &stats.by_tool {
        println!("    {}: {}", t, c);
    }

    Ok(())
}

/// Search error KB
pub async fn run_search(query: String) -> Result<(), String> {
    let store = get_store();
    let solutions = store.load_solutions().await?;

    if solutions.is_empty() {
        println!("Error KB is empty. Track some errors first.");
        return Ok(());
    }

    let search = ErrorDbSearch::new();
    let results = search.search(&query, &solutions, 10);

    if results.is_empty() {
        println!("No matching solutions found for: {}", query);
    } else {
        print!("{}", ErrorDbSearch::format_suggestions(&results));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use tempfile::TempDir;

    // Mutex to prevent parallel test execution that could cause env var race conditions
    static TEST_MUTEX: Mutex<()> = Mutex::new(());

    #[tokio::test]
    async fn test_run_track() {
        let _lock = TEST_MUTEX.lock().unwrap();
        let tmp = TempDir::new().unwrap();
        let gido_home = tmp.path().to_path_buf();
        std::fs::create_dir_all(gido_home.join(".gido/muse")).unwrap();
        std::env::set_var("GIDO_HOME", &gido_home);

        let result = run_track(
            "Bash".to_string(),
            Some("auto".to_string()),
            "error[E0308]: mismatched types".to_string(),
            Some("src/main.rs".to_string()),
            None,
        )
        .await;

        assert!(result.is_ok());
        std::env::remove_var("GIDO_HOME");
    }

    #[tokio::test]
    async fn test_run_suggest_empty() {
        let _lock = TEST_MUTEX.lock().unwrap();
        let tmp = TempDir::new().unwrap();
        std::env::set_var("GIDO_HOME", tmp.path());
        std::fs::create_dir_all(tmp.path().join(".gido/muse")).unwrap();

        let result = run_suggest(Some("test".to_string()), None, 3).await;

        assert!(result.is_ok());
        std::env::remove_var("GIDO_HOME");
    }

    #[tokio::test]
    async fn test_run_stats() {
        let _lock = TEST_MUTEX.lock().unwrap();
        let tmp = TempDir::new().unwrap();
        std::env::set_var("GIDO_HOME", tmp.path());
        std::fs::create_dir_all(tmp.path().join(".gido/muse")).unwrap();

        let result = run_stats().await;

        assert!(result.is_ok());
        std::env::remove_var("GIDO_HOME");
    }

    #[tokio::test]
    async fn test_run_analyze_empty() {
        let _lock = TEST_MUTEX.lock().unwrap();
        let tmp = TempDir::new().unwrap();
        std::env::set_var("GIDO_HOME", tmp.path());
        std::fs::create_dir_all(tmp.path().join(".gido/muse")).unwrap();

        let result = run_analyze(true).await;

        assert!(result.is_ok());
        std::env::remove_var("GIDO_HOME");
    }

    #[tokio::test]
    async fn test_run_search_empty() {
        let _lock = TEST_MUTEX.lock().unwrap();
        let tmp = TempDir::new().unwrap();
        std::env::set_var("GIDO_HOME", tmp.path());
        std::fs::create_dir_all(tmp.path().join(".gido/muse")).unwrap();

        let result = run_search("test".to_string()).await;

        assert!(result.is_ok());
        std::env::remove_var("GIDO_HOME");
    }

    #[tokio::test]
    async fn test_run_resolve_not_found() {
        let _lock = TEST_MUTEX.lock().unwrap();
        let tmp = TempDir::new().unwrap();
        std::env::set_var("GIDO_HOME", tmp.path());
        std::fs::create_dir_all(tmp.path().join(".gido/muse")).unwrap();

        let result = run_resolve("nonexistent-id".to_string(), "fixed".to_string()).await;

        assert!(result.is_err());
        std::env::remove_var("GIDO_HOME");
    }
}
