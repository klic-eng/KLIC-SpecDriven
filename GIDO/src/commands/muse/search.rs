//! Search command handlers
//!
//! BM25, Vector, and Hybrid search

use colored::Colorize;

/// Keyword search (BM25)
pub async fn run_search(query: &str) -> Result<(), String> {
    use gido::muse::search::{HybridSearch, QmdClient};

    println!(
        "{}",
        "\n═══════════════════════════════════════════════════════════════".cyan()
    );
    println!("{}", "  MUSE Search (BM25)".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    println!();

    let client = QmdClient::from_project();
    let mut search = HybridSearch::new(client);

    println!("{} Searching for: {}", "🔍".cyan(), query);
    println!();

    match search.search(query).await {
        Ok(results) => {
            if results.is_empty() {
                println!("{} No results found", "ℹ".blue());
            } else {
                println!("{} Found {} results:\n", "✅".green(), results.len());
                for (i, result) in results.iter().enumerate() {
                    println!(
                        "{}. [{}]",
                        i + 1,
                        match result.source {
                            gido::muse::search::SearchSource::Qmd => "QMD",
                            gido::muse::search::SearchSource::Fallback => "Fallback",
                        }
                    );
                    println!("   Score: {:.2}", result.score);
                    println!(
                        "   Content: {}",
                        result.content.chars().take(100).collect::<String>()
                    );
                    println!();
                }
            }
        }
        Err(e) => {
            println!("{} Search failed: {}", "✗".red(), e);
        }
    }

    Ok(())
}

/// Semantic search (Vector)
pub async fn run_vsearch(query: &str) -> Result<(), String> {
    use gido::muse::search::{HybridSearch, QmdClient};

    println!(
        "{}",
        "\n═══════════════════════════════════════════════════════════════".cyan()
    );
    println!("{}", "  MUSE Vector Search".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    println!();

    let client = QmdClient::from_project();
    let mut search = HybridSearch::new(client);

    println!("{} Vector searching for: {}", "🔍".cyan(), query);
    println!();

    match search.vsearch(query).await {
        Ok(results) => {
            if results.is_empty() {
                println!("{} No results found", "ℹ".blue());
            } else {
                println!("{} Found {} results:\n", "✅".green(), results.len());
                for (i, result) in results.iter().enumerate() {
                    println!("{}. {}", i + 1, result.id);
                    println!("   Score: {:.2}", result.score);
                    println!(
                        "   Content: {}",
                        result.content.chars().take(100).collect::<String>()
                    );
                    println!();
                }
            }
        }
        Err(e) => {
            println!("{} Vector search failed: {}", "✗".red(), e);
            println!(
                "{} Note: Vector search requires QMD to be available",
                "💡".yellow()
            );
            println!("{} Start QMD: docker-compose up -d qmd", "💡".yellow());
        }
    }

    Ok(())
}

/// Hybrid search (Re-ranking)
pub async fn run_query(query: &str) -> Result<(), String> {
    use gido::muse::search::{HybridSearch, QmdClient};

    println!(
        "{}",
        "\n═══════════════════════════════════════════════════════════════".cyan()
    );
    println!("{}", "  MUSE Hybrid Search (Re-ranking)".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    println!();

    let client = QmdClient::from_project();
    let mut search = HybridSearch::new(client);

    println!("{} Hybrid searching for: {}", "🔍".cyan(), query);
    println!();

    match search.query(query).await {
        Ok(results) => {
            if results.is_empty() {
                println!("{} No results found", "ℹ".blue());
            } else {
                println!("{} Found {} results:\n", "✅".green(), results.len());
                for (i, result) in results.iter().enumerate() {
                    println!("{}. {}", i + 1, result.id);
                    println!("   Score: {:.2}", result.score);
                    println!(
                        "   Content: {}",
                        result.content.chars().take(100).collect::<String>()
                    );
                    println!();
                }
            }
        }
        Err(e) => {
            println!("{} Hybrid search failed: {}", "✗".red(), e);
            println!(
                "{} Note: Hybrid search requires QMD to be available",
                "💡".yellow()
            );
            println!("{} Start QMD: docker-compose up -d qmd", "💡".yellow());
        }
    }

    Ok(())
}
