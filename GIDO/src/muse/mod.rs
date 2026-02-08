//! MUSE (Memory-Understanding-Skill-Evolution) Module
//!
//! 자기강화 학습 시스템의 핵심 모듈

pub mod types;
pub mod observer;
pub mod storage;
pub mod memory;
pub mod state;
pub mod rules;
pub mod errors;
pub mod sync;
pub mod markdown;
pub mod analyzers;
pub mod generators;
pub mod feedback;
pub mod confidence;
pub mod resilience;
pub mod instincts;
pub mod domains;
pub mod evolve;
pub mod export_import;
pub mod security;

// Re-export commonly used types
pub use types::{Observation, Pattern, InstinctDomain};
pub use analyzers::{Analyzer, AnalyzerResult, AnalysisEngine, JaccardAnalyzer, GspAnalyzer, ErrorAnalyzer};
pub use generators::{Generator, Suggestion, SuggestionType, SkillGenerator, RuleGenerator, HookGenerator, GeneratorEngine};
pub use feedback::{Feedback, FeedbackAction, FeedbackStore, FeedbackStats};
pub use confidence::ConfidenceCalculator;
pub use resilience::{ResilientResult, ResilienceStrategy};
pub use instincts::{Instinct, InstinctSource, InstinctStore};
pub use domains::{Domain, DomainClusterer};
pub use evolve::{EvolutionGenerator, EvolutionProposal};
pub use export_import::{InstinctExporter, InstinctImporter};
pub use security::{SecurityFilter, PII_PATTERN};
