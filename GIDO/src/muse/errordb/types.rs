//! Error KB Types
//!
//! Data structures for error knowledge base entries and solutions

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Error entry in the knowledge base
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorEntry {
    /// Unique identifier
    pub id: String,
    /// Tool that generated the error (Bash, Edit, etc.)
    pub tool_name: String,
    /// Type of error (compile, lint, test, etc.)
    pub error_type: String,
    /// Error message or pattern
    pub error_message: String,
    /// File path where error occurred (optional)
    pub file_path: Option<String>,
    /// Line number (optional)
    pub line_number: Option<u32>,
    /// Timestamp when error was tracked
    pub timestamp: DateTime<Utc>,
    /// Whether the error has been resolved
    pub resolved: bool,
    /// Resolution details (if resolved)
    pub resolution: Option<String>,
    /// Timestamp when resolved
    pub resolved_at: Option<DateTime<Utc>>,
}

impl ErrorEntry {
    /// Create a new error entry
    pub fn new(
        tool_name: String,
        error_type: String,
        error_message: String,
        file_path: Option<String>,
        line_number: Option<u32>,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            tool_name,
            error_type,
            error_message,
            file_path,
            line_number,
            timestamp: Utc::now(),
            resolved: false,
            resolution: None,
            resolved_at: None,
        }
    }

    /// Mark this error as resolved
    pub fn resolve(&mut self, resolution: String) {
        self.resolved = true;
        self.resolution = Some(resolution);
        self.resolved_at = Some(Utc::now());
    }
}

/// Solution for a known error pattern
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorSolution {
    /// Unique identifier
    pub id: String,
    /// Error pattern this solution applies to
    pub error_pattern: String,
    /// Solution description
    pub solution: String,
    /// Tags for categorization
    pub tags: Vec<String>,
    /// Number of times this solution has been applied (legacy alias for application_count)
    #[serde(default)]
    pub apply_count: usize,
    /// Number of successful applications (for confidence calculation)
    #[serde(default)]
    pub success_count: usize,
    /// Confidence/success rate (0.0 to 1.0)
    #[serde(default)]
    pub confidence: f64,
    /// Number of times this solution has been applied
    #[serde(default)]
    pub application_count: usize,
    /// Success rate (0.0 to 1.0)
    #[serde(default)]
    pub success_rate: f64,
    /// Timestamp when created
    pub created_at: DateTime<Utc>,
    /// Timestamp when last updated
    pub updated_at: DateTime<Utc>,
}

impl ErrorSolution {
    /// Create a new error solution
    pub fn new(error_pattern: String, solution: String, tags: Vec<String>) -> Self {
        let now = Utc::now();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            error_pattern,
            solution,
            tags,
            apply_count: 0,
            success_count: 0,
            confidence: 0.0,
            application_count: 0,
            success_rate: 0.0,
            created_at: now,
            updated_at: now,
        }
    }

    /// Record an application of this solution
    pub fn record_application(&mut self, success: bool) {
        self.apply_count += 1;
        self.application_count = self.apply_count;
        if success {
            self.success_count += 1;
        }
        // Calculate confidence as success_count / apply_count
        self.confidence = if self.apply_count > 0 {
            self.success_count as f64 / self.apply_count as f64
        } else {
            0.0
        };
        self.success_rate = self.confidence;
        self.updated_at = Utc::now();
    }

    /// Alias for record_application (for backward compatibility)
    pub fn record_apply(&mut self, success: bool) {
        self.record_application(success);
    }
}
