//! Error Type Classifier
//!
//! Auto-detects error types and extracts tags from error messages.
//! Supports Rust, TypeScript, Python, npm errors with categorization.

use regex::Regex;

const ERROR_CODE_PATTERN: &str = r"\b(E\d{4}|TS\d{4,5}|C\d{4}|CS\d{4})\b";

fn compile_classifier_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

/// Result of error classification
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassifyResult {
    /// Error type: compile, runtime, test, lint, dependency, unknown
    pub error_type: String,
    /// Extracted tags (ecosystem, error codes, etc.)
    pub tags: Vec<String>,
}

/// Error classifier for auto-detection
pub struct ErrorClassifier;

impl ErrorClassifier {
    /// Classify an error message into type and extract tags
    pub fn classify(message: &str) -> ClassifyResult {
        let error_type = Self::detect_type(message);
        let mut tags = Self::extract_error_codes(message);
        tags.extend(Self::detect_ecosystem(message));
        tags.sort();
        tags.dedup();
        ClassifyResult { error_type, tags }
    }

    /// Detect the error type from message content
    fn detect_type(message: &str) -> String {
        let m = message.to_lowercase();

        // Compile errors: type errors, syntax errors, compiler errors
        if m.contains("error[e")
            || (m.contains("ts2") && m.contains("type"))
            || m.contains("syntaxerror")
            || m.contains("compileerror")
            || (m.contains("error:") && (m.contains("expected") || m.contains("cannot find")))
        {
            return "compile".to_string();
        }

        // Runtime errors: panics, segfaults, exceptions
        if m.contains("panicked at")
            || m.contains("runtime error")
            || m.contains("segfault")
            || m.contains("traceback")
            || m.contains("unhandled exception")
        {
            return "runtime".to_string();
        }

        // Test failures
        if m.contains("test result: failed")
            || m.contains("tests failed")
            || m.contains("assertion failed")
            || m.contains("expect(")
            || m.contains("assert_eq!")
            || m.contains("assert_ne!")
        {
            return "test".to_string();
        }

        // Lint warnings (only if no errors)
        if (m.contains("warning:") && !m.contains("error"))
            || m.contains("clippy::")
            || m.contains("eslint")
        {
            return "lint".to_string();
        }

        // Dependency issues
        if m.contains("npm err!")
            || m.contains("cargo fetch")
            || m.contains("eresolve")
            || m.contains("version solving failed")
        {
            return "dependency".to_string();
        }

        "unknown".to_string()
    }

    /// Extract error codes from message (E0308, TS2322, etc.)
    pub fn extract_error_codes(message: &str) -> Vec<String> {
        compile_classifier_regex(ERROR_CODE_PATTERN)
            .map(|re| {
                re.find_iter(message)
                    .map(|m| m.as_str().to_string())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Detect ecosystem tags (rust, typescript, npm, python)
    fn detect_ecosystem(message: &str) -> Vec<String> {
        let m = message.to_lowercase();
        let mut tags = Vec::new();

        // Rust ecosystem
        if m.contains("error[e")
            || m.contains("cargo")
            || m.contains("rustc")
            || m.contains("clippy")
        {
            tags.push("rust".to_string());
        }

        // Rust panic specific
        if m.contains("panicked at") || m.contains("thread '") {
            if !tags.contains(&"rust".to_string()) {
                tags.push("rust".to_string());
            }
            tags.push("panic".to_string());
        }

        // TypeScript ecosystem
        if m.contains("ts2") || m.contains("typescript") || m.contains(".ts:") {
            tags.push("typescript".to_string());
        }

        // npm/Node ecosystem
        if m.contains("npm err!") || m.contains("node_modules") {
            tags.push("npm".to_string());
        }

        // Python ecosystem
        if m.contains("python") || m.contains("traceback") || m.contains(".py:") {
            tags.push("python".to_string());
        }

        tags
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_rust_compile_error() {
        let result = ErrorClassifier::classify("error[E0308]: mismatched types");
        assert_eq!(result.error_type, "compile");
        assert!(result.tags.contains(&"rust".to_string()));
        assert!(result.tags.contains(&"E0308".to_string()));
    }

    #[test]
    fn test_classify_rust_panic() {
        let result = ErrorClassifier::classify("thread 'main' panicked at 'index out of bounds'");
        assert_eq!(result.error_type, "runtime");
        assert!(result.tags.contains(&"rust".to_string()));
        assert!(result.tags.contains(&"panic".to_string()));
    }

    #[test]
    fn test_classify_test_failure() {
        let result = ErrorClassifier::classify("test result: FAILED. 1 passed; 2 failed;");
        assert_eq!(result.error_type, "test");
    }

    #[test]
    fn test_classify_npm_error() {
        let result = ErrorClassifier::classify("npm ERR! code ERESOLVE");
        assert_eq!(result.error_type, "dependency");
        assert!(result.tags.contains(&"npm".to_string()));
    }

    #[test]
    fn test_classify_typescript_error() {
        let result =
            ErrorClassifier::classify("TS2322: Type 'string' is not assignable to type 'number'");
        assert_eq!(result.error_type, "compile");
        assert!(result.tags.contains(&"typescript".to_string()));
        assert!(result.tags.contains(&"TS2322".to_string()));
    }

    #[test]
    fn test_classify_lint_warning() {
        let result = ErrorClassifier::classify("warning: unused variable: `x`");
        assert_eq!(result.error_type, "lint");
    }

    #[test]
    fn test_classify_unknown() {
        let result = ErrorClassifier::classify("some random message");
        assert_eq!(result.error_type, "unknown");
    }

    #[test]
    fn test_extract_error_codes() {
        let tags = ErrorClassifier::extract_error_codes(
            "error[E0308]: mismatched types\nerror[E0277]: trait bound",
        );
        assert!(tags.contains(&"E0308".to_string()));
        assert!(tags.contains(&"E0277".to_string()));
    }

    #[test]
    fn classifier_regex_patterns_compile() {
        assert!(compile_classifier_regex(ERROR_CODE_PATTERN).is_ok());
    }

    #[test]
    fn compile_classifier_regex_reports_invalid_patterns() {
        let err = compile_classifier_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }
}
