//! Validation API handler
//!
//! EARS + RFC 2119 spec validation

use crate::commands::web::helpers::*;
use crate::commands::web::types::*;
use axum::extract::Path;
use axum::response::Json;

/// Spec validation handler - validates EARS format and RFC 2119 keywords
pub async fn validation_handler() -> Json<ValidationResponse> {
    let specs = load_specs();
    let mut spec_validations = Vec::new();
    let mut total_errors = 0u32;
    let mut total_warnings = 0u32;
    let mut rfc_stats = Rfc2119Stats {
        must: 0,
        shall: 0,
        should: 0,
        may: 0,
        must_not: 0,
        shall_not: 0,
        should_not: 0,
    };

    let specs_dir = find_specs_dir();

    for spec in &specs {
        let errors = Vec::new();
        let mut warnings = Vec::new();

        // Validate actual file content
        if let Some(ref dir) = specs_dir {
            let req_path = dir.join(&spec.id).join("requirements.md");
            if let Ok(content) = std::fs::read_to_string(&req_path) {
                // RFC 2119 keyword counts
                rfc_stats.must += content.matches("MUST").count() as u32;
                rfc_stats.shall += content.matches("SHALL").count() as u32;
                rfc_stats.should += content.matches("SHOULD").count() as u32;
                rfc_stats.may += content.matches(" MAY ").count() as u32;
                rfc_stats.must_not += content.matches("MUST NOT").count() as u32;
                rfc_stats.shall_not += content.matches("SHALL NOT").count() as u32;
                rfc_stats.should_not += content.matches("SHOULD NOT").count() as u32;

                // EARS format validation (simple pattern check)
                for (line_num, line) in content.lines().enumerate() {
                    if line.contains("**[G-")
                        && !line.contains("WHEN")
                        && !line.contains("시스템은")
                        && !line.contains("MUST")
                        && !line.contains("SHALL")
                        && !line.contains("SHOULD")
                        && !line.contains("MAY")
                    {
                        warnings.push(ValidationWarning {
                            line: (line_num + 1) as u32,
                            message: "RFC 2119 키워드(MUST/SHOULD/MAY)가 없습니다".to_string(),
                        });
                    }
                }
            }
        }

        total_errors += errors.len() as u32;
        total_warnings += warnings.len() as u32;

        spec_validations.push(SpecValidation {
            id: spec.id.clone(),
            title: spec.title.clone(),
            valid: errors.is_empty(),
            errors,
            warnings,
        });
    }

    let valid_count = spec_validations.iter().filter(|s| s.valid).count() as u32;

    Json(ValidationResponse {
        status: ValidationStatus {
            total_specs: specs.len() as u32,
            valid_specs: valid_count,
            invalid_specs: specs.len() as u32 - valid_count,
            errors: total_errors,
            warnings: total_warnings,
        },
        specs: spec_validations,
        rfc2119_stats: rfc_stats,
    })
}

/// Spec-scoped validation alias for documented `/api/specs/{id}/validate`.
pub async fn spec_validation_handler(Path(id): Path<String>) -> Json<ValidationResponse> {
    let Json(mut response) = validation_handler().await;
    response.specs.retain(|spec| spec.id == id);

    let total_specs = response.specs.len() as u32;
    let valid_specs = response.specs.iter().filter(|spec| spec.valid).count() as u32;
    let invalid_specs = total_specs - valid_specs;
    let errors = response
        .specs
        .iter()
        .map(|spec| spec.errors.len() as u32)
        .sum();
    let warnings = response
        .specs
        .iter()
        .map(|spec| spec.warnings.len() as u32)
        .sum();

    response.status = ValidationStatus {
        total_specs,
        valid_specs,
        invalid_specs,
        errors,
        warnings,
    };

    Json(response)
}
