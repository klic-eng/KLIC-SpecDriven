//! MUSE (Memory-Understanding-Skill-Evolution) Module
//!
//! 자기강화 학습 시스템의 핵심 모듈

pub mod analyzers;
pub mod claude;
pub mod confidence;
pub mod context;
pub mod copula;
pub mod domains;
pub mod errordb;
pub mod errors;
pub mod evolve;
pub mod export_import;
pub mod feedback;
pub mod generators;
pub mod instincts;
pub mod kg;
pub mod markdown;
pub mod mcp;
pub mod memory_domain;
pub mod memvid_store;
pub mod migrate;
pub mod nudge;
pub mod observer;
pub mod pipeline;
pub mod provider;
pub mod resilience;
pub mod rules;
pub mod scope_index;
pub mod scopes;
pub mod search;
pub mod security;
pub mod self_correction;
pub mod session_indexer;
pub mod session_store;
pub mod shared_store;
pub mod skill_registry;
pub mod state;
pub mod storage;
pub mod sync;
pub mod types;

// Re-export commonly used types
pub use analyzers::{
    AnalysisEngine, Analyzer, AnalyzerResult, ErrorAnalyzer, GspAnalyzer, JaccardAnalyzer,
};
pub use claude::hooks::{on_query, on_session_end, on_session_start, SessionSummary};
pub use claude::{ClaudeSuggestionType, EvolutionSuggestion, MuseSkill, MuseStatus};
pub use confidence::ConfidenceCalculator;
pub use context::{
    ContextItem, ContextLayer, ContextMetadata, ContextQuery, ContextResult, ContextSearch,
    ContextStore,
};
pub use copula::{
    validate_edge, validate_node, AnalysisReport, Community, CommunityDetector, CommunityTree,
    Confidence as CopulaConfidence, ContextInjector, CopulaAnalyzer, CopulaEdge, CopulaEvent,
    CopulaExporter, CopulaIndexer, CopulaNode, CopulaPipeline, CopulaSearch, CopulaStore,
    CopulaUriBuilder, EdgeType, ExclusionRules, ExportFormat, Fingerprint as CopulaFingerprint,
    GapDetector, GapSeverity, GapType, GlobalConfig, GlobalIndexResult, GlobalIndexer, GodNode,
    GodNodeDetector, GraphDiff, GraphExport, GraphSnapshot, IndexResult, IndexingConfig,
    InjectionResult, KnowledgeGap, KnowledgeSource, LintIssue, LintSeverity,
    Manifest as CopulaManifest, MatchedNode, NodeDiff, NodeFilter, NodeType, ProjectDiscovery,
    ProjectEntry, ProjectScope, ProjectType, SearchResult as CopulaSearchResult, SnapshotManager,
    SurprisingConnection, SurprisingDetector, TokenBudget, TreeNode, ValidationError,
    VerificationResult,
};
#[allow(deprecated)]
pub use domains::{Domain, DomainClusterer};
pub use domains::{InstinctCategory, InstinctClusterer};
pub use evolve::{EvolutionGenerator, EvolutionProposal};
pub use export_import::{InstinctExporter, InstinctImporter};
pub use feedback::{Feedback, FeedbackAction, FeedbackStats, FeedbackStore};
pub use generators::{
    Generator, GeneratorEngine, HookGenerator, RuleGenerator, SkillGenerator, Suggestion,
    SuggestionType,
};
pub use instincts::{Instinct, InstinctSource, InstinctStore};
pub use kg::{KgStore, KgTriple, KgUriBuilder};
pub use mcp::{
    McpConfig, McpRequest, McpResponse, McpTool, MuseMcpServer, ToolOutput, ToolRegistry,
};
pub use memory_domain::MemoryDomainManager;
pub use memvid_store::{MemvidEntry, MuseStore};
pub use provider::{
    CompositeProvider, MemoryProvider, MemorySnapshot, MuseMemoryProvider, SponteMemoryProvider,
    TurnContext,
};
pub use resilience::{ResilienceStrategy, ResilientResult};
pub use search::{HybridSearch, QmdClient, QmdConfig, QmdSearchResult, SearchResult, SearchSource};
pub use security::{PiiPattern, SecurityFilter};
pub use self_correction::{CorrectionStep, InstructiveFeedback, SelfCorrectionEngine};
pub use session_store::SessionStore;
#[allow(deprecated)]
pub use types::InstinctDomain;
pub use types::{
    DomainConfigFile, DomainInfo, MemoryDomain, Observation, Pattern, PromotionConfig, Thresholds,
};

// ErrorDB re-exports
pub use errordb::{
    ErrorClassifier, ErrorDbSearch, ErrorDbStore, ErrorEntry, ErrorResolver, ErrorSolution,
};
