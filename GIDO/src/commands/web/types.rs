//! 웹 대시보드 API 타입 정의

use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct DashboardResponse {
    pub project: ProjectInfo,
    pub compliance: ComplianceInfo,
    pub sync: SyncInfo,
    pub tiers: TierDistribution,
    pub categories: std::collections::HashMap<String, u32>,
    pub recent_specs: Vec<SpecSummary>,
}

#[derive(Serialize)]
pub struct ProjectInfo {
    pub name: String,
    pub specs_count: u32,
    pub requirements_count: u32,
}

#[derive(Serialize)]
pub struct ComplianceInfo {
    pub rate: f64,
    pub violations: u32,
    pub warnings: u32,
}

#[derive(Serialize)]
pub struct SyncInfo {
    pub rate: f64,
    pub implemented: u32,
    pub missing: u32,
}

#[derive(Serialize)]
pub struct TierDistribution {
    pub mvp: u32,
    pub core: u32,
    pub product: u32,
    pub rfp: u32,
}

#[derive(Serialize)]
pub struct SpecSummary {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_en: Option<String>,
    pub tier: String,
    pub status: String,
    pub priority: String,
    pub created_at: String,
    pub updated_at: String,
    pub tags: Vec<String>,
    pub requirements: RequirementCounts,
    // TRUST 5 품질 점수
    pub quality_score: f64,
}

#[derive(Serialize)]
pub struct RequirementCounts {
    pub total: u32,
    pub mvp: u32,
    pub core: u32,
    pub product: u32,
    pub rfp: u32,
}

#[derive(Serialize)]
pub struct SpecListResponse {
    pub specs: Vec<SpecSummary>,
    pub total: u32,
    pub filters: SpecFilters,
}

#[derive(Serialize)]
pub struct SpecFilters {
    pub tier: Option<String>,
    pub status: Option<String>,
    pub search: Option<String>,
}

#[derive(Serialize)]
pub struct SpecDetail {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_en: Option<String>,
    pub metadata: SpecMetadata,
    pub content: SpecContent,
    pub requirements: Vec<RequirementItem>,
    pub sync_status: SpecSyncStatus,
    // TRUST 5 품질 분석
    pub quality: SpecQuality,
}

#[derive(Serialize)]
pub struct SpecQuality {
    pub overall_score: f64,
    pub trust5: Trust5Scores,
}

#[derive(Serialize)]
pub struct SpecMetadata {
    pub version: String,
    pub tier: String,
    pub status: String,
    pub priority: String,
    pub tags: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize)]
pub struct SpecContent {
    pub requirements: String,
    pub design: Option<String>,
    pub tasks: Option<String>,
    pub acceptance: Option<String>,
}

#[derive(Serialize)]
pub struct RequirementItem {
    pub id: String,
    pub tier: String,
    pub keyword: String,
    pub description: String,
    pub implemented: bool,
}

#[derive(Serialize)]
pub struct SpecSyncStatus {
    pub implemented: u32,
    pub missing: u32,
    pub rate: f64,
}

#[derive(Serialize)]
pub struct ConstitutionResponse {
    pub status: ConstitutionStatus,
    pub rules: Vec<ConstitutionRule>,
    pub violations: Vec<Violation>,
}

#[derive(Serialize)]
pub struct ConstitutionStatus {
    pub rate: f64,
    pub total_rules: u32,
    pub compliant_rules: u32,
    pub violations: u32,
    pub warnings: u32,
}

#[derive(Serialize)]
pub struct ConstitutionRule {
    pub id: String,
    pub category: String,
    pub description: String,
    pub severity: String,
    pub compliant: bool,
}

#[derive(Serialize)]
pub struct Violation {
    pub rule_id: String,
    pub spec_id: String,
    pub message: String,
    pub severity: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

#[derive(Serialize)]
pub struct SyncResponse {
    pub status: SyncStatusDetail,
    pub implemented: Vec<SyncItem>,
    pub missing: Vec<SyncItem>,
    pub orphans: Vec<OrphanCode>,
}

#[derive(Serialize)]
pub struct SyncStatusDetail {
    pub rate: f64,
    pub implemented: u32,
    pub missing: u32,
    pub orphans: u32,
}

#[derive(Serialize)]
pub struct SyncItem {
    pub requirement_id: String,
    pub spec_id: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locations: Option<Vec<String>>,
}

#[derive(Serialize)]
pub struct OrphanCode {
    pub id: String,
    pub file: String,
    pub line: u32,
    pub content: String,
}

// ═══════════════════════════════════════════════════════════════════════════
// Validation API 타입
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Serialize)]
pub struct ValidationResponse {
    pub status: ValidationStatus,
    pub specs: Vec<SpecValidation>,
    pub rfc2119_stats: Rfc2119Stats,
}

#[derive(Serialize)]
pub struct ValidationStatus {
    pub total_specs: u32,
    pub valid_specs: u32,
    pub invalid_specs: u32,
    pub errors: u32,
    pub warnings: u32,
}

#[derive(Serialize)]
pub struct SpecValidation {
    pub id: String,
    pub title: String,
    pub valid: bool,
    pub errors: Vec<ValidationError>,
    pub warnings: Vec<ValidationWarning>,
}

#[derive(Serialize)]
pub struct ValidationError {
    pub line: u32,
    pub message: String,
    pub suggestion: Option<String>,
}

#[derive(Serialize)]
pub struct ValidationWarning {
    pub line: u32,
    pub message: String,
}

#[derive(Serialize)]
pub struct Rfc2119Stats {
    pub must: u32,
    pub shall: u32,
    pub should: u32,
    pub may: u32,
    pub must_not: u32,
    pub shall_not: u32,
    pub should_not: u32,
}

// ═══════════════════════════════════════════════════════════════════════════
// Gap Analysis API 타입
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Serialize)]
pub struct GapAnalysisResponse {
    pub overall_rate: f64,
    pub status: GapStatus,
    pub specs: Vec<SpecGap>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub diotima: Option<DiotimaSummary>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub cycle: Option<ErosCycleSummaryDto>,

    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub suggestions: Vec<DeficiencySuggestionDto>,
}

#[derive(Serialize)]
pub struct GapStatus {
    pub complete: u32,   // >= 90%
    pub partial: u32,    // 70-89%
    pub needs_work: u32, // < 70%
}

#[derive(Serialize)]
pub struct SpecGap {
    pub id: String,
    pub title: String,
    pub match_rate: f64,
    pub implemented: u32,
    pub total: u32,
    pub missing_requirements: Vec<String>,
}

/// Diotima layer summary for web API (simplified from internal DiotimaAnalysis)
#[derive(Serialize)]
pub struct DiotimaLayerSummary {
    pub layer: u8,
    pub label: String,
    pub match_rate: f64,
    pub unlocked: bool,
    pub is_empty: bool,
    pub requirement_count: usize,
    pub missing_count: usize,
}

/// Diotima analysis summary for web API
#[derive(Serialize)]
pub struct DiotimaSummary {
    pub current_layer: u8,
    pub layers: Vec<DiotimaLayerSummary>,
    pub deficiency_count: usize,
}

/// Eros cycle summary DTO for web API
#[derive(Serialize)]
pub struct ErosCycleSummaryDto {
    pub cycle_number: u32,
    pub current_layer: u8,
    pub resolved_count: usize,
    pub escalated_count: usize,
    pub total_deficiencies: usize,
}

/// Deficiency suggestion DTO for web API
#[derive(Serialize)]
pub struct DeficiencySuggestionDto {
    pub suggestion_type: String,
    pub layer: u8,
    pub category: String,
    pub description: String,
    pub priority: u8,
}

// ═══════════════════════════════════════════════════════════════════════════
// Quality API 타입
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Serialize)]
pub struct QualityResponse {
    pub overall_score: f64,
    pub trust5: Trust5Scores,
    pub security: SecurityStatus,
}

#[derive(Serialize)]
pub struct Trust5Scores {
    // NIA-TRUST+ (10개 요소)
    pub traceability: f64, // T - Traceability: 추적성
    pub tested: f64,       // T - Tested: 검증 완료
    pub rapid: f64,        // R - Rapid: 신속성
    pub readable: f64,     // R - Readable: 가독성
    pub user_centric: f64, // U - User-centric: 사용자 중심
    pub unified: f64,      // U - Unified: 통일성
    pub standard: f64,     // S - Standard: 표준 준수
    pub secured: f64,      // S - Secured: 보안성
    pub test_driven: f64,  // T - Test-driven: 테스트 주도
    pub trackable: f64,    // T - Trackable: 추적 가능성
    // 상세 정보
    pub details: Trust5ScoreDetails,
}

#[derive(Serialize)]
pub struct Trust5ScoreDetails {
    // Traceability - 추적성
    pub has_rtm: bool,
    pub rtm_entries: usize,
    pub requirement_to_design_link: bool,
    pub requirement_to_task_link: bool,
    // Tested - 검증 완료
    pub has_acceptance: bool,
    pub acceptance_criteria_count: usize,
    pub has_test_checklist: bool,
    pub test_checklist_count: usize,
    // Rapid - 신속성
    pub has_sprint_plan: bool,
    pub sprint_count: usize,
    pub has_risk_management: bool,
    // Readable - 가독성
    pub ears_format_count: usize,
    pub total_requirements: usize,
    pub ears_compliance_rate: f64,
    pub has_proper_sections: bool,
    pub has_glossary: bool,
    // User-centric - 사용자 중심
    pub has_user_stories: bool,
    pub user_story_count: usize,
    pub has_feedback_section: bool,
    // Unified - 통일성
    pub has_frontmatter: bool,
    pub has_requirements_md: bool,
    pub has_design_md: bool,
    pub has_tasks_md: bool,
    pub template_compliance_rate: f64,
    // Standard - 표준 준수
    pub has_egovframe: bool,
    pub follows_nia_standards: bool,
    pub has_compliance_checklist: bool,
    // Secured - 보안성
    pub security_requirements_count: usize,
    pub has_security_section: bool,
    // Test-driven - 테스트 주도
    pub has_tdd_section: bool,
    pub tdd_mention_count: usize,
    // Trackable - 추적 가능성
    pub requirement_ids_count: usize,
    pub has_status_tracking: bool,
    pub tasks_with_status: usize,
    pub total_tasks: usize,
}

#[derive(Serialize)]
pub struct SecurityStatus {
    pub passed: bool,
    pub issues: Vec<SecurityIssue>,
}

#[derive(Serialize)]
pub struct SecurityIssue {
    pub severity: String,
    pub category: String,
    pub message: String,
    pub file: Option<String>,
    pub line: Option<u32>,
}

// ═══════════════════════════════════════════════════════════════════════════
// Phase Progress API 타입
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Serialize)]
pub struct PhaseProgressResponse {
    pub current_phase: u32,
    pub phases: Vec<PhaseInfo>,
}

#[derive(Serialize)]
pub struct PhaseInfo {
    pub number: u32,
    pub name: String,
    pub name_ko: String,
    pub progress: f64,
    pub status: String, // "completed", "in_progress", "pending"
    pub tasks_completed: u32,
    pub tasks_total: u32,
}

// ═══════════════════════════════════════════════════════════════════════════
// Search API 타입
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Serialize)]
pub struct SearchResponse {
    pub query: String,
    pub total: u32,
    pub results: Vec<SearchResult>,
}

#[derive(Serialize)]
pub struct SearchResult {
    pub spec_id: String,
    pub spec_title: String,
    pub requirement_id: Option<String>,
    pub content: String,
    pub line: u32,
    pub highlight: String,
}

// ═══════════════════════════════════════════════════════════════════════════
// Diff API 타입
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Serialize)]
pub struct DiffResponse {
    pub spec_id: String,
    pub commits: Vec<CommitInfo>,
}

#[derive(Serialize)]
pub struct CommitInfo {
    pub hash: String,
    pub message: String,
    pub author: String,
    pub date: String,
    pub additions: u32,
    pub deletions: u32,
}

#[derive(Deserialize)]
pub struct ExportQuery {
    pub format: Option<String>, // html, json, csv, markdown
}

#[derive(Serialize)]
pub struct ExportResponse {
    pub spec_id: String,
    pub format: String,
    pub content: String,
    pub filename: String,
}

// ═══════════════════════════════════════════════════════════════════════════
// Spec CRUD 타입
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Deserialize)]
pub struct CreateSpecRequest {
    pub id: String,
    pub title: String,
    pub tier: String,
    pub priority: String,
    pub tags: Vec<String>,
    pub requirements_content: String,
}

#[derive(Deserialize)]
pub struct UpdateSpecRequest {
    pub title: Option<String>,
    pub tier: Option<String>,
    pub priority: Option<String>,
    pub status: Option<String>,
    pub tags: Option<Vec<String>>,
    pub requirements_content: Option<String>,
    pub design_content: Option<String>,
    pub tasks_content: Option<String>,
}

#[derive(Serialize)]
pub struct SpecMutationResponse {
    pub success: bool,
    pub spec_id: String,
    pub message: String,
}
