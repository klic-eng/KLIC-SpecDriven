use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// The six layers of the Diotima ladder, ordered from base to apex.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum DiotimaLayer {
    Functional,
    Data,
    NonFunctional,
    Security,
    Verification,
    Compliance,
}

impl DiotimaLayer {
    /// Returns the numeric order of this layer (0 = base, 5 = apex).
    pub fn order(&self) -> u8 {
        match self {
            DiotimaLayer::Functional => 0,
            DiotimaLayer::Data => 1,
            DiotimaLayer::NonFunctional => 2,
            DiotimaLayer::Security => 3,
            DiotimaLayer::Verification => 4,
            DiotimaLayer::Compliance => 5,
        }
    }

    /// Returns all layers ordered from base to apex.
    pub fn all_ordered() -> Vec<Self> {
        vec![
            DiotimaLayer::Functional,
            DiotimaLayer::Data,
            DiotimaLayer::NonFunctional,
            DiotimaLayer::Security,
            DiotimaLayer::Verification,
            DiotimaLayer::Compliance,
        ]
    }

    /// Returns the Korean label for this layer.
    pub fn label_kr(&self) -> &'static str {
        match self {
            DiotimaLayer::Functional => "기능 요구사항",
            DiotimaLayer::Data => "데이터 요구사항",
            DiotimaLayer::NonFunctional => "비기능 요구사항",
            DiotimaLayer::Security => "보안 요구사항",
            DiotimaLayer::Verification => "검증 요구사항",
            DiotimaLayer::Compliance => "준수 요구사항",
        }
    }
}

/// Ordered prefix map: longer prefixes MUST appear before shorter ones
/// to ensure correct classification (e.g., G-COR-CONST before G-COR).
///
/// `None` means the prefix is explicitly excluded from classification.
static PREFIX_MAP: &[(&str, Option<DiotimaLayer>)] = &[
    // 3-segment prefixes (must come before 2-segment)
    ("G-COR-CONST", Some(DiotimaLayer::Compliance)),
    ("G-BIR-API", Some(DiotimaLayer::Data)),
    ("G-SNR-PERF", Some(DiotimaLayer::NonFunctional)),
    ("G-SNR-REL", Some(DiotimaLayer::NonFunctional)),
    ("G-SNR-SEC", Some(DiotimaLayer::Security)),
    // 2-segment prefixes
    ("G-SFR", Some(DiotimaLayer::Functional)),
    ("G-DAR", Some(DiotimaLayer::Data)),
    ("G-SIR", Some(DiotimaLayer::Data)),
    ("G-UIR", Some(DiotimaLayer::Data)),
    ("G-PER", Some(DiotimaLayer::NonFunctional)),
    ("G-QUR", Some(DiotimaLayer::NonFunctional)),
    ("G-SER", Some(DiotimaLayer::Security)),
    ("G-COR", Some(DiotimaLayer::Security)),
    ("G-ECR", Some(DiotimaLayer::Security)),
    ("G-TER", Some(DiotimaLayer::Verification)),
    ("G-STR", Some(DiotimaLayer::Compliance)),
    // Excluded prefixes
    ("G-PMR", None),
    ("G-PSR", None),
];

/// Classifies a requirement ID by its prefix.
///
/// Returns `None` if the prefix is excluded or unrecognised.
pub fn classify_requirement(req_id: &str) -> Option<DiotimaLayer> {
    for (prefix, layer) in PREFIX_MAP {
        if let Some(rest) = req_id.strip_prefix(prefix) {
            // Ensure it is a proper prefix boundary: either the id ends at
            // the prefix or the next char is '-' or a digit.
            if rest.is_empty()
                || rest.starts_with('-')
                || rest.chars().next().is_some_and(|c| c.is_ascii_digit())
            {
                return *layer;
            }
        }
    }
    None
}

/// Severity of a deficiency.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DeficiencySeverity {
    Must,
    Should,
    May,
}

/// Lifecycle status of a deficiency.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DeficiencyStatus {
    Open,
    Resolved,
    NewlyDiscovered,
    Backlogged,
}

/// A single gap between a spec requirement and its implementation.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Deficiency {
    pub id: String,
    pub layer: DiotimaLayer,
    pub category: String,
    pub description: String,
    pub severity: DeficiencySeverity,
    pub status: DeficiencyStatus,
    pub discovered_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

/// The analysis result for a single Diotima layer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LayerResult {
    pub layer: DiotimaLayer,
    pub match_rate: f64,
    pub unlocked: bool,
    pub requirement_ids: Vec<String>,
    pub missing_count: usize,
    pub matched_count: usize,
    pub is_empty: bool,
}

/// The full Diotima analysis for a spec.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DiotimaAnalysis {
    pub spec_name: String,
    pub current_layer: Option<DiotimaLayer>,
    pub layers: Vec<LayerResult>,
    pub deficiencies: Vec<Deficiency>,
    pub timestamp: DateTime<Utc>,
    pub excluded_requirements: Vec<String>,
}

/// Events that can occur on a deficiency.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DeficiencyEventType {
    Discovered,
    Resolved,
    Escalated,
}

/// A timestamped event on a deficiency.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeficiencyEvent {
    pub deficiency_id: String,
    pub event_type: DeficiencyEventType,
    pub occurred_at: DateTime<Utc>,
    pub notes: Option<String>,
}

/// Operating mode of an Eros cycle.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum CycleMode {
    Active,
    Sufficient,
    Backlogged,
    Maintenance,
}

/// Threshold configuration for a cycle.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CycleThreshold {
    pub minimum_match_rate: f64,
    pub layers_required: Vec<DiotimaLayer>,
}

impl CycleThreshold {
    /// Returns the threshold configuration for a given project tier.
    pub fn from_tier(tier: &str) -> Self {
        match tier.to_lowercase().as_str() {
            "mvp" => CycleThreshold {
                minimum_match_rate: 1.0,
                layers_required: vec![
                    DiotimaLayer::Functional,
                    DiotimaLayer::Security,
                    DiotimaLayer::Verification,
                    DiotimaLayer::Compliance,
                ],
            },
            "core" => CycleThreshold {
                minimum_match_rate: 0.8,
                layers_required: vec![
                    DiotimaLayer::Functional,
                    DiotimaLayer::Data,
                    DiotimaLayer::Security,
                    DiotimaLayer::Verification,
                    DiotimaLayer::Compliance,
                ],
            },
            "product" => CycleThreshold {
                minimum_match_rate: 0.7,
                layers_required: vec![
                    DiotimaLayer::Functional,
                    DiotimaLayer::Data,
                    DiotimaLayer::NonFunctional,
                    DiotimaLayer::Security,
                    DiotimaLayer::Verification,
                ],
            },
            // rfp and fallback
            _ => CycleThreshold {
                minimum_match_rate: 0.5,
                layers_required: vec![DiotimaLayer::Functional],
            },
        }
    }
}

/// A completion contract with an optional deadline.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompletionContract {
    pub spec_name: String,
    pub target_layer: DiotimaLayer,
    pub deadline: Option<NaiveDate>,
    pub notes: Option<String>,
}

/// Policy governing an Eros cycle.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ErosCyclePolicy {
    pub threshold: CycleThreshold,
    pub mode: CycleMode,
    pub contract: Option<CompletionContract>,
}

/// A single Eros improvement cycle.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ErosCycle {
    pub id: String,
    pub spec_name: String,
    pub analysis: DiotimaAnalysis,
    pub policy: ErosCyclePolicy,
    pub events: Vec<DeficiencyEvent>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

// ─── Store-specific types for event sourcing ───────────────────────────────

/// A rich event for event-sourced deficiency tracking (stored in history.jsonl).
///
/// Unlike `DeficiencyEvent` (which is a lightweight in-cycle event),
/// `StoredDeficiencyEvent` embeds the full `Deficiency` snapshot so that
/// the current state can be rebuilt from the append-only log alone.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredDeficiencyEvent {
    pub event_id: String,
    pub spec_name: String,
    pub event_type: DeficiencyEventType,
    pub deficiency: Deficiency,
    pub layer: DiotimaLayer,
    pub timestamp: DateTime<Utc>,
    pub cycle: u32,
}

/// A lightweight summary of an Eros cycle, derived from stored events.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ErosCycleSummary {
    pub spec_name: String,
    pub cycle_number: u32,
    pub started_at: DateTime<Utc>,
    pub current_layer: DiotimaLayer,
    pub resolved_count: usize,
    pub escalated_count: usize,
    pub total_deficiencies: usize,
}

// ─── DeficiencySuggestion types ─────────────────────────────────────────────

/// The type of suggestion generated from a deficiency analysis.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DeficiencySuggestionType {
    /// Add a missing requirement to the spec.
    AddRequirement,
    /// Fix a locked layer by resolving lower-layer deficiencies first.
    FixLayer,
    /// Defer a low-priority deficiency to the backlog.
    BacklogDefer,
}

/// A suggestion generated from deficiency analysis.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeficiencySuggestion {
    pub suggestion_type: DeficiencySuggestionType,
    pub layer: DiotimaLayer,
    pub category: String,
    pub description: String,
    pub priority: u8,
    pub related_deficiency_ids: Vec<String>,
}

// ─── SkillMaturity types ────────────────────────────────────────────────────

/// The four skill maturity layers (Phase 1 scope: 0-3).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum SkillLayer {
    /// Layer 0: Trigger matching accuracy.
    Trigger,
    /// Layer 1: User acceptance rate.
    Accuracy,
    /// Layer 2: Edge-case coverage.
    Coverage,
    /// Layer 3: Execution performance.
    Efficiency,
}

impl SkillLayer {
    pub fn order(&self) -> u8 {
        match self {
            SkillLayer::Trigger => 0,
            SkillLayer::Accuracy => 1,
            SkillLayer::Coverage => 2,
            SkillLayer::Efficiency => 3,
        }
    }

    pub fn all_ordered() -> Vec<Self> {
        vec![
            SkillLayer::Trigger,
            SkillLayer::Accuracy,
            SkillLayer::Coverage,
            SkillLayer::Efficiency,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            SkillLayer::Trigger => "Trigger",
            SkillLayer::Accuracy => "Accuracy",
            SkillLayer::Coverage => "Coverage",
            SkillLayer::Efficiency => "Efficiency",
        }
    }
}

/// Analysis result for a single skill layer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillLayerResult {
    pub layer: SkillLayer,
    pub score: f64,
    pub details: String,
}

/// A deficiency detected in skill maturity.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillDeficiency {
    pub layer: SkillLayer,
    pub description: String,
    pub severity: DeficiencySeverity,
}

/// Overall skill maturity assessment.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillMaturity {
    pub skill_name: String,
    pub overall_score: f64,
    pub layers: Vec<SkillLayerResult>,
    pub deficiencies: Vec<SkillDeficiency>,
}
