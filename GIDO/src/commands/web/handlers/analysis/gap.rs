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
        diotima: None, // Will be populated when per-spec diotima analysis is available
    })
}
