//! Self-Correction System (RESEEK-inspired)
//!
//! Proposal validation and corrective feedback generation

pub mod engine;
pub mod feedback;
pub mod rules;
pub mod templates;

pub use engine::SelfCorrectionEngine;
pub use feedback::{CorrectionStep, InstructiveFeedback};
pub use rules::{Severity, ValidationResult, ValidationRule};
pub use templates::FeedbackTemplates;
