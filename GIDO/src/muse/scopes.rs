//! Scope Registry — URI namespace constants for MUSE memvid
//!
//! Centralizes all scope strings to avoid hardcoding throughout the codebase.
//! All scopes use trailing slashes for `get_by_scope()` compatibility.

/// Scope Registry — URI namespace constants
pub struct ScopeRegistry;

impl ScopeRegistry {
    // === MUSE scopes (get_by_scope용 - trailing slash 포함) ===

    /// gido://muse/observation/
    pub const MUSE_OBSERVATION: &str = "gido://muse/observation/";

    /// gido://muse/pattern/
    pub const MUSE_PATTERN: &str = "gido://muse/pattern/";

    /// gido://muse/instinct/
    pub const MUSE_INSTINCT: &str = "gido://muse/instinct/";

    /// gido://muse/suggestion/
    pub const MUSE_SUGGESTION: &str = "gido://muse/suggestion/";

    /// gido://muse/correction/
    pub const MUSE_CORRECTION: &str = "gido://muse/correction/";

    /// gido://muse/context/
    pub const MUSE_CONTEXT: &str = "gido://muse/context/";

    /// gido://muse/feedback/
    pub const MUSE_FEEDBACK: &str = "gido://muse/feedback/";

    /// gido://muse/error/
    pub const MUSE_ERROR: &str = "gido://muse/error/";

    /// gido://muse/proposal/
    pub const MUSE_PROPOSAL: &str = "gido://muse/proposal/";

    /// gido://muse/session/
    pub const MUSE_SESSION: &str = "gido://muse/session/";

    /// gido://muse/error_solution/
    pub const MUSE_ERROR_SOLUTION: &str = "gido://muse/error_solution/";

    // === Sponte scopes ===

    /// gido://sponte/
    pub const SPONTE_SCOPE: &str = "gido://sponte/";

    // === Knowledge Graph scopes ===

    /// gido://kg/
    pub const KG: &str = "gido://kg/";

    // === Copula scopes ===

    /// gido://copula/ — Copula knowledge graph nodes and edges
    pub const COPOULA: &str = "gido://copula/";

    // === Helpers ===

    /// import_jsonl용 (trailing slash 없음) — 이중 슬래시 방지
    ///
    /// # Example
    /// ```
    /// use gido::muse::scopes::ScopeRegistry;
    /// let scope = ScopeRegistry::MUSE_OBSERVATION; // "gido://muse/observation/"
    /// let base = ScopeRegistry::base(scope);       // "gido://muse/observation"
    /// ```
    pub const fn base(scope: &str) -> &str {
        // All MUSE scope constants end with '/'. We know the exact length,
        // so use split_at which is const-stable.
        let len = scope.len();
        if len > 0 {
            let (head, _) = scope.split_at(len - 1);
            head
        } else {
            scope
        }
    }

    /// MUSE 도메인 전체 scope 목록 (trailing slash)
    pub fn all_muse() -> Vec<&'static str> {
        vec![
            Self::MUSE_OBSERVATION,
            Self::MUSE_PATTERN,
            Self::MUSE_INSTINCT,
            Self::MUSE_SUGGESTION,
            Self::MUSE_CORRECTION,
            Self::MUSE_CONTEXT,
            Self::MUSE_FEEDBACK,
            Self::MUSE_ERROR,
            Self::MUSE_PROPOSAL,
            Self::MUSE_SESSION,
            Self::MUSE_ERROR_SOLUTION,
        ]
    }

    /// 전체 scope 목록 (MUSE + Sponte + KG + Copula)
    pub fn all_scopes() -> Vec<&'static str> {
        let mut scopes = Self::all_muse();
        scopes.push(Self::SPONTE_SCOPE);
        scopes.push(Self::KG);
        scopes.push(Self::COPOULA);
        scopes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base_removes_trailing_slash() {
        assert_eq!(
            ScopeRegistry::base("gido://muse/observation/"),
            "gido://muse/observation"
        );
        assert_eq!(ScopeRegistry::base("gido://kg/"), "gido://kg");
        // Verify all registry constants work
        assert_eq!(
            ScopeRegistry::base(ScopeRegistry::MUSE_OBSERVATION),
            "gido://muse/observation"
        );
        assert_eq!(
            ScopeRegistry::base(ScopeRegistry::MUSE_SESSION),
            "gido://muse/session"
        );
    }

    #[test]
    fn test_all_muse_includes_all_scopes() {
        let scopes = ScopeRegistry::all_muse();
        assert!(scopes.contains(&ScopeRegistry::MUSE_OBSERVATION));
        assert!(scopes.contains(&ScopeRegistry::MUSE_PATTERN));
        assert!(scopes.contains(&ScopeRegistry::MUSE_INSTINCT));
        assert!(scopes.contains(&ScopeRegistry::MUSE_SUGGESTION));
        assert!(scopes.contains(&ScopeRegistry::MUSE_CORRECTION));
        assert!(scopes.contains(&ScopeRegistry::MUSE_CONTEXT));
        assert!(scopes.contains(&ScopeRegistry::MUSE_FEEDBACK));
        assert!(scopes.contains(&ScopeRegistry::MUSE_ERROR));
        assert!(scopes.contains(&ScopeRegistry::MUSE_PROPOSAL));
        assert!(scopes.contains(&ScopeRegistry::MUSE_SESSION));
        assert!(scopes.contains(&ScopeRegistry::MUSE_ERROR_SOLUTION));
        assert_eq!(scopes.len(), 11);
    }

    #[test]
    fn test_all_scopes_includes_sponte_and_kg() {
        let scopes = ScopeRegistry::all_scopes();
        assert!(scopes.contains(&ScopeRegistry::SPONTE_SCOPE));
        assert_eq!(ScopeRegistry::SPONTE_SCOPE, "gido://sponte/");
        assert!(scopes.contains(&ScopeRegistry::KG));
    }

    #[test]
    fn test_scopes_have_trailing_slash() {
        for scope in ScopeRegistry::all_scopes() {
            assert!(
                scope.ends_with('/'),
                "Scope {} should have trailing slash",
                scope
            );
        }
    }
}
