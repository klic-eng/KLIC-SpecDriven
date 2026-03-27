//! Multi-stage fuzzy matching for spec-to-implementation gap analysis.
//! 5 stages: exact -> whitespace normalized -> unicode normalized -> core keyword order -> Levenshtein

use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MatchStage {
    Exact,
    WhitespaceNorm,
    UnicodeNorm,
    KeywordOrder,
    Levenshtein,
}

#[derive(Debug, Clone)]
pub struct MatchResult {
    pub matched: bool,
    pub stage: MatchStage,
    pub confidence: f64,
}

impl MatchResult {
    pub fn no_match() -> Self {
        Self {
            matched: false,
            stage: MatchStage::Exact,
            confidence: 0.0,
        }
    }
}

/// Run progressive matching: return at first stage that succeeds.
pub fn progressive_match(
    req_keywords: &[String],
    impl_keywords: &HashSet<String>,
    threshold: f64,
) -> MatchResult {
    if req_keywords.is_empty() {
        return MatchResult::no_match();
    }

    // Stage 1: Exact
    let exact_ratio = exact_match_ratio(req_keywords, impl_keywords);
    if exact_ratio >= threshold {
        return MatchResult {
            matched: true,
            stage: MatchStage::Exact,
            confidence: exact_ratio,
        };
    }

    // Stage 2: Whitespace normalized
    let norm_impl: HashSet<String> = impl_keywords
        .iter()
        .map(|k| normalize_whitespace(k))
        .collect();
    let norm_req: Vec<String> = req_keywords
        .iter()
        .map(|k| normalize_whitespace(k))
        .collect();
    let ws_ratio = exact_match_ratio(&norm_req, &norm_impl);
    if ws_ratio >= threshold {
        return MatchResult {
            matched: true,
            stage: MatchStage::WhitespaceNorm,
            confidence: ws_ratio,
        };
    }

    // Stage 3: Unicode normalization
    let uni_impl: HashSet<String> = norm_impl.iter().map(|k| strip_non_alnum(k)).collect();
    let uni_req: Vec<String> = norm_req.iter().map(|k| strip_non_alnum(k)).collect();
    let uni_ratio = exact_match_ratio(&uni_req, &uni_impl);
    if uni_ratio >= threshold {
        return MatchResult {
            matched: true,
            stage: MatchStage::UnicodeNorm,
            confidence: uni_ratio,
        };
    }

    // Stage 4: Core keyword order (substring matching)
    let order_ratio = keyword_order_match(&uni_req, &uni_impl);
    if order_ratio >= threshold {
        return MatchResult {
            matched: true,
            stage: MatchStage::KeywordOrder,
            confidence: order_ratio,
        };
    }

    // Stage 5: Levenshtein fuzzy match
    let lev_ratio = levenshtein_match(&uni_req, &uni_impl, 0.8);
    if lev_ratio >= threshold {
        return MatchResult {
            matched: true,
            stage: MatchStage::Levenshtein,
            confidence: lev_ratio,
        };
    }

    MatchResult::no_match()
}

fn exact_match_ratio(req: &[String], impl_kw: &HashSet<String>) -> f64 {
    if req.is_empty() {
        return 0.0;
    }
    let count = req.iter().filter(|k| impl_kw.contains(*k)).count();
    count as f64 / req.len() as f64
}

fn normalize_whitespace(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn strip_non_alnum(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace() || *c == '_')
        .collect()
}

fn keyword_order_match(req: &[String], impl_kw: &HashSet<String>) -> f64 {
    if req.is_empty() {
        return 0.0;
    }
    let count = req
        .iter()
        .filter(|rk| {
            impl_kw
                .iter()
                .any(|ik| ik.contains(rk.as_str()) || rk.contains(ik.as_str()))
        })
        .count();
    count as f64 / req.len() as f64
}

fn levenshtein_match(req: &[String], impl_kw: &HashSet<String>, sim_threshold: f64) -> f64 {
    if req.is_empty() {
        return 0.0;
    }
    let count = req
        .iter()
        .filter(|rk| {
            impl_kw
                .iter()
                .any(|ik| strsim::normalized_levenshtein(rk, ik) >= sim_threshold)
        })
        .count();
    count as f64 / req.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kw_set(words: &[&str]) -> HashSet<String> {
        words.iter().map(|s| s.to_string()).collect()
    }

    fn kw_vec(words: &[&str]) -> Vec<String> {
        words.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn test_exact_match() {
        let req = kw_vec(&["auth", "user", "login"]);
        let imp = kw_set(&["auth", "user", "login", "session"]);
        let result = progressive_match(&req, &imp, 0.5);
        assert!(result.matched);
        assert_eq!(result.stage, MatchStage::Exact);
        assert!((result.confidence - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_whitespace_normalized() {
        let req = kw_vec(&["User Auth"]);
        let imp = kw_set(&["user auth", "session"]);
        let result = progressive_match(&req, &imp, 0.5);
        assert!(result.matched);
        assert_eq!(result.stage, MatchStage::WhitespaceNorm);
    }

    #[test]
    fn test_unicode_normalized() {
        let req = kw_vec(&["user-auth"]);
        let imp = kw_set(&["userauth"]);
        let result = progressive_match(&req, &imp, 0.5);
        assert!(result.matched);
        assert_eq!(result.stage, MatchStage::UnicodeNorm);
    }

    #[test]
    fn test_keyword_order_substring() {
        let req = kw_vec(&["auth"]);
        let imp = kw_set(&["authentication", "session"]);
        let result = progressive_match(&req, &imp, 0.5);
        assert!(result.matched);
        assert_eq!(result.stage, MatchStage::KeywordOrder);
    }

    #[test]
    fn test_levenshtein_typo() {
        let req = kw_vec(&["authenticaton"]); // typo
        let imp = kw_set(&["authentication"]);
        let result = progressive_match(&req, &imp, 0.5);
        assert!(result.matched);
        assert_eq!(result.stage, MatchStage::Levenshtein);
    }

    #[test]
    fn test_no_match() {
        let req = kw_vec(&["database", "migration"]);
        let imp = kw_set(&["render", "component", "button"]);
        let result = progressive_match(&req, &imp, 0.5);
        assert!(!result.matched);
    }

    #[test]
    fn test_empty_keywords() {
        let req: Vec<String> = vec![];
        let imp = kw_set(&["auth"]);
        let result = progressive_match(&req, &imp, 0.5);
        assert!(!result.matched);
    }
}
