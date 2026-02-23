//! Error KB BM25 Search Engine
//!
//! BM25-based search with confidence weighting for error solutions

use crate::muse::errordb::types::ErrorSolution;
use std::collections::HashMap;

/// Search result with score
#[derive(Debug, Clone)]
pub struct SuggestResult {
    pub solution: ErrorSolution,
    pub score: f64,
}

/// BM25 search engine for error knowledge base
pub struct ErrorDbSearch {
    k1: f64,
    b: f64,
}

impl ErrorDbSearch {
    /// Create a new search engine with default BM25 parameters
    pub fn new() -> Self {
        Self { k1: 1.5, b: 0.75 }
    }

    /// Tokenize a string into words
    fn tokenize(text: &str) -> Vec<String> {
        text.to_lowercase()
            .split_whitespace()
            .map(|s| s.to_string())
            .collect()
    }

    /// Calculate BM25 score for a query against a solution
    fn bm25_score(
        &self,
        query_terms: &[String],
        solution: &ErrorSolution,
        avgdl: f64,
        doc_freqs: &HashMap<String, usize>,
        n_docs: usize,
    ) -> f64 {
        let doc_terms = Self::tokenize(&solution.error_pattern);
        let doc_len = doc_terms.len() as f64;

        // Count term frequencies in this document
        let mut term_freqs: HashMap<String, usize> = HashMap::new();
        for term in &doc_terms {
            *term_freqs.entry(term.clone()).or_insert(0) += 1;
        }

        let mut score = 0.0;
        for term in query_terms {
            let tf = *term_freqs.get(term).unwrap_or(&0) as f64;
            let df = *doc_freqs.get(term).unwrap_or(&0) as f64;

            if tf > 0.0 {
                // IDF calculation
                let idf = ((n_docs as f64 - df + 0.5) / (df + 0.5) + 1.0).ln();

                // BM25 term score
                let numerator = tf * (self.k1 + 1.0);
                let denominator = tf + self.k1 * (1.0 - self.b + self.b * (doc_len / avgdl));
                score += idf * (numerator / denominator);
            }
        }

        // Boost by confidence
        score * (1.0 + solution.confidence)
    }

    /// Search for solutions matching a query
    pub fn search(
        &self,
        query: &str,
        solutions: &[ErrorSolution],
        limit: usize,
    ) -> Vec<SuggestResult> {
        if solutions.is_empty() || query.trim().is_empty() {
            return Vec::new();
        }

        let query_terms = Self::tokenize(query);
        if query_terms.is_empty() {
            return Vec::new();
        }

        let n_docs = solutions.len();

        // Calculate average document length
        let total_len: usize = solutions
            .iter()
            .map(|s| Self::tokenize(&s.error_pattern).len())
            .sum();
        let avgdl = total_len as f64 / n_docs as f64;

        // Build document frequency map
        let mut doc_freqs: HashMap<String, usize> = HashMap::new();
        for solution in solutions {
            let doc_terms = Self::tokenize(&solution.error_pattern);
            let mut seen: Vec<String> = Vec::new();
            for term in doc_terms {
                if !seen.contains(&term) {
                    *doc_freqs.entry(term.clone()).or_insert(0) += 1;
                    seen.push(term);
                }
            }
        }

        // Score all solutions
        let mut results: Vec<SuggestResult> = solutions
            .iter()
            .map(|s| {
                let score = self.bm25_score(&query_terms, s, avgdl, &doc_freqs, n_docs);
                SuggestResult {
                    solution: s.clone(),
                    score,
                }
            })
            .filter(|r| r.score > 0.0)
            .collect();

        // Sort by score descending
        results.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        results.truncate(limit);
        results
    }

    /// Format search results as a string
    pub fn format_suggestions(results: &[SuggestResult]) -> String {
        if results.is_empty() {
            return "[GIDO ErrorDB] No suggestions found".to_string();
        }

        let mut output = format!("[GIDO ErrorDB] Found {} suggestions:\n", results.len());
        for (i, result) in results.iter().enumerate() {
            output.push_str(&format!(
                "  {}. {} (score: {:.2}, confidence: {:.0}%)\n",
                i + 1,
                result.solution.solution,
                result.score,
                result.solution.confidence * 100.0
            ));
        }
        output
    }
}

impl Default for ErrorDbSearch {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_solutions() -> Vec<ErrorSolution> {
        vec![
            {
                let mut s = ErrorSolution::new(
                    "E0308 mismatched types".into(),
                    "Use `as` keyword".into(),
                    vec!["rust".into(), "E0308".into()],
                );
                s.record_apply(true);
                s.record_apply(true);
                s
            },
            {
                let mut s = ErrorSolution::new(
                    "E0308 Option vs direct type".into(),
                    "Use unwrap_or()".into(),
                    vec!["rust".into(), "E0308".into()],
                );
                s.record_apply(true);
                s
            },
            {
                let mut s = ErrorSolution::new(
                    "npm ERESOLVE dependency conflict".into(),
                    "Run npm install --legacy-peer-deps".into(),
                    vec!["npm".into()],
                );
                s.record_apply(true);
                s
            },
        ]
    }

    #[test]
    fn test_search_by_keyword() {
        let search = ErrorDbSearch::new();
        let solutions = make_solutions();
        let results = search.search("E0308 mismatched types", &solutions, 5);
        assert!(!results.is_empty());
        // Results should be sorted by score descending
        if results.len() > 1 {
            assert!(results[0].score >= results.last().unwrap().score);
        }
    }

    #[test]
    fn test_search_no_results() {
        let search = ErrorDbSearch::new();
        let solutions = make_solutions();
        let results = search.search("totally unrelated query xyz123", &solutions, 5);
        assert!(results.is_empty() || results[0].score < 0.01);
    }

    #[test]
    fn test_search_respects_limit() {
        let search = ErrorDbSearch::new();
        let solutions = make_solutions();
        let results = search.search("E0308", &solutions, 1);
        assert!(results.len() <= 1);
    }

    #[test]
    fn test_format_suggestions_output() {
        let search = ErrorDbSearch::new();
        let solutions = make_solutions();
        let results = search.search("E0308", &solutions, 3);
        let output = ErrorDbSearch::format_suggestions(&results);
        assert!(output.contains("[GIDO ErrorDB]"));
    }
}
