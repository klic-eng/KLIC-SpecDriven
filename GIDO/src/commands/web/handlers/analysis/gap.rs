//! Gap Analysis API handler
//!
//! Analyzes spec-to-code implementation gaps

use crate::commands::web::helpers::*;
use crate::commands::web::types::*;
use axum::response::Json;

/// Gap analysis handler - compares specs to implementation
pub async fn gap_handler() -> Json<GapAnalysisResponse> {
    let specs = load_specs();
    let mut spec_gaps = Vec::new();
    let mut complete = 0u32;
    let mut partial = 0u32;
    let mut needs_work = 0u32;
    let mut total_implemented = 0u32;
    let mut total_requirements = 0u32;

    // Collect diotima data from the first spec that has it
    let mut diotima_summary: Option<DiotimaSummary> = None;
    let mut cycle_dto: Option<ErosCycleSummaryDto> = None;
    let mut suggestion_dtos: Vec<DeficiencySuggestionDto> = Vec::new();

    for spec in &specs {
        let total = spec.requirements.total;
        let implemented = spec.requirements.mvp; // MVP assumed implemented
        let match_rate = if total > 0 {
            (implemented as f64 / total as f64) * 100.0
        } else {
            100.0
        };

        total_implemented += implemented;
        total_requirements += total;

        if match_rate >= 90.0 {
            complete += 1;
        } else if match_rate >= 70.0 {
            partial += 1;
        } else {
            needs_work += 1;
        }

        // Generate missing requirement IDs
        let mut missing = Vec::new();
        for i in implemented..total {
            missing.push(format!("G-SFR-{}-{:03}", spec.id.to_uppercase(), i + 1));
        }

        // Try to run diotima analysis for this spec
        if diotima_summary.is_none() {
            let spec_dir = gido::gido_paths::specs_dir().join(&spec.id);
            if spec_dir.exists() {
                if let Ok(gap_result) = crate::commands::gap::analyze_spec(&spec_dir) {
                    if let Some(ref diotima) = gap_result.diotima {
                        // Convert DiotimaAnalysis → DiotimaSummary
                        let current_layer = diotima.current_layer.map(|l| l.order()).unwrap_or(0);

                        let layers: Vec<DiotimaLayerSummary> = diotima
                            .layers
                            .iter()
                            .map(|lr| DiotimaLayerSummary {
                                layer: lr.layer.order(),
                                label: lr.layer.label_kr().to_string(),
                                match_rate: lr.match_rate,
                                unlocked: lr.unlocked,
                                is_empty: lr.is_empty,
                                requirement_count: lr.requirement_ids.len(),
                                missing_count: lr.missing_count,
                            })
                            .collect();

                        diotima_summary = Some(DiotimaSummary {
                            current_layer,
                            layers,
                            deficiency_count: diotima.deficiencies.len(),
                        });

                        // Generate suggestions from diotima analysis
                        let suggestions = gido::diotima::suggestions::generate_suggestions(diotima);
                        suggestion_dtos = suggestions
                            .into_iter()
                            .map(|s| DeficiencySuggestionDto {
                                suggestion_type: format!("{:?}", s.suggestion_type),
                                layer: s.layer.order(),
                                category: s.category,
                                description: s.description,
                                priority: s.priority,
                            })
                            .collect();

                        // Try to get Eros cycle from store
                        let store = gido::diotima::store::DeficiencyStore::from_project();
                        if let Ok(cycle) = store.get_current_cycle(&spec.id) {
                            cycle_dto = Some(ErosCycleSummaryDto {
                                cycle_number: cycle.cycle_number,
                                current_layer: cycle.current_layer.order(),
                                resolved_count: cycle.resolved_count,
                                escalated_count: cycle.escalated_count,
                                total_deficiencies: cycle.total_deficiencies,
                            });
                        }
                    }
                }
            }
        }

        spec_gaps.push(SpecGap {
            id: spec.id.clone(),
            title: spec.title.clone(),
            match_rate,
            implemented,
            total,
            missing_requirements: missing,
        });
    }

    let overall_rate = if total_requirements > 0 {
        (total_implemented as f64 / total_requirements as f64) * 100.0
    } else {
        0.0
    };

    Json(GapAnalysisResponse {
        overall_rate,
        status: GapStatus {
            complete,
            partial,
            needs_work,
        },
        specs: spec_gaps,
        diotima: diotima_summary,
        cycle: cycle_dto,
        suggestions: suggestion_dtos,
    })
}
