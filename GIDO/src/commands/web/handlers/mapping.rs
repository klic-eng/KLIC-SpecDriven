//! Mapping API 핸들러
//!
//! 스펙-코드 매핑 관리를 위한 REST API 핸들러

use axum::{extract::Path, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};

use gido::code_quality::{FileQualitySummary, MappingQualityReport, SpecQualitySummary};
use gido::mapping::{
    normalize_mapping_file_path, resolve_mapping_file_path, FunctionScanner, MappingEntry,
    MappingManager,
};

#[derive(Serialize)]
pub struct MappingListResponse {
    pub mappings: Vec<MappingSummary>,
}

#[derive(Serialize)]
pub struct MappingSummary {
    pub spec_id: String,
    pub file_count: usize,
    pub function_count: usize,
    pub rule_count: usize,
}

#[derive(Serialize)]
pub struct MappingDetailResponse {
    pub spec_id: String,
    pub files: Vec<String>,
    pub functions: Vec<String>,
    pub tests: Vec<String>,
    pub quality_rules: Vec<String>,
}

#[derive(Deserialize)]
pub struct AddMappingRequest {
    pub spec_id: String,
    pub file: String,
    pub rules: Option<Vec<String>>,
}

#[derive(Deserialize)]
pub struct RemoveMappingRequest {
    pub spec_id: String,
    pub file: String,
}

#[derive(Serialize)]
pub struct ScanResult {
    pub file: String,
    pub functions: Vec<String>,
}

pub async fn list_mappings() -> Result<Json<MappingListResponse>, StatusCode> {
    let _project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let manager = MappingManager::new();
    let mapping_file = manager
        .load()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mappings = mapping_file
        .mappings
        .iter()
        .map(|(spec_id, entry)| MappingSummary {
            spec_id: spec_id.clone(),
            file_count: entry.files.len(),
            function_count: entry.functions.len(),
            rule_count: entry.quality_rules.len(),
        })
        .collect();

    Ok(Json(MappingListResponse { mappings }))
}

pub async fn get_mapping(
    Path(spec_id): Path<String>,
) -> Result<Json<MappingDetailResponse>, StatusCode> {
    let _project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let manager = MappingManager::new();
    let mapping_file = manager
        .load()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if let Some(entry) = mapping_file.mappings.get(&spec_id) {
        Ok(Json(MappingDetailResponse {
            spec_id: spec_id.clone(),
            files: entry.files.clone(),
            functions: entry.functions.clone(),
            tests: entry.tests.clone(),
            quality_rules: entry.quality_rules.clone(),
        }))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

pub async fn add_mapping(Json(payload): Json<AddMappingRequest>) -> Result<StatusCode, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let manager = MappingManager::new();
    let mut mapping_file = manager
        .load()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let file = normalize_mapping_file_path(&payload.file).map_err(|_| StatusCode::BAD_REQUEST)?;
    let file_path =
        resolve_mapping_file_path(&project_root, &file).map_err(|_| StatusCode::BAD_REQUEST)?;
    let scanner = FunctionScanner::new();
    let functions = if file_path.exists() {
        scanner.scan_file(&file_path).unwrap_or_default()
    } else {
        vec![]
    };

    let entry = mapping_file
        .mappings
        .entry(payload.spec_id)
        .or_insert_with(|| MappingEntry {
            files: vec![],
            functions: vec![],
            tests: vec![],
            quality_rules: vec![],
        });

    if !entry.files.contains(&file) {
        entry.files.push(file);
    }

    for func in functions {
        if !entry.functions.contains(&func) {
            entry.functions.push(func);
        }
    }

    if let Some(rules) = payload.rules {
        for rule in rules {
            if !entry.quality_rules.contains(&rule) {
                entry.quality_rules.push(rule);
            }
        }
    }

    manager
        .save(&mapping_file)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}

pub async fn remove_mapping(
    Json(payload): Json<RemoveMappingRequest>,
) -> Result<StatusCode, StatusCode> {
    let _project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let manager = MappingManager::new();
    let mut mapping_file = manager
        .load()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let file = normalize_mapping_file_path(&payload.file).map_err(|_| StatusCode::BAD_REQUEST)?;

    if let Some(entry) = mapping_file.mappings.get_mut(&payload.spec_id) {
        entry.files.retain(|f| f != &file);

        if entry.files.is_empty() {
            mapping_file.mappings.remove(&payload.spec_id);
        }

        manager
            .save(&mapping_file)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }

    Ok(StatusCode::OK)
}

pub async fn sync_mappings() -> Result<Json<Vec<String>>, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let manager = MappingManager::new();
    let mapping_file = manager
        .load()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut missing_files: Vec<String> = Vec::new();

    for (spec_id, entry) in &mapping_file.mappings {
        for file in &entry.files {
            let Ok(file_path) = resolve_mapping_file_path(&project_root, file) else {
                missing_files.push(format!("{} -> {} (invalid path)", spec_id, file));
                continue;
            };
            if !file_path.exists() {
                missing_files.push(format!("{} -> {}", spec_id, file));
            }
        }
    }

    Ok(Json(missing_files))
}

pub async fn scan_directory() -> Result<Json<Vec<ScanResult>>, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let scanner = FunctionScanner::new();
    let results = scanner
        .scan_directory(&project_root)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let scan_results = results
        .into_iter()
        .map(|(file, functions)| ScanResult { file, functions })
        .collect();

    Ok(Json(scan_results))
}

/// GET /api/mapping/quality - Full mapping-quality report
pub async fn mapping_quality() -> Result<Json<MappingQualityReport>, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let integrator = gido::code_quality::MappingQualityIntegrator::new(&project_root);

    let report = integrator
        .generate_report()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(report))
}

/// GET /api/mapping/quality/:spec_id - Per-spec quality summary
pub async fn spec_mapping_quality(
    Path(spec_id): Path<String>,
) -> Result<Json<SpecQualitySummaryData>, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let integrator = gido::code_quality::MappingQualityIntegrator::new(&project_root);

    let summary = integrator
        .get_spec_quality(&spec_id)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(SpecQualitySummaryData::from(summary)))
}

/// Spec quality summary for API response (matches frontend expectation)
#[derive(Serialize)]
pub struct SpecQualitySummaryData {
    pub spec_id: String,
    pub mapped_files: usize,
    pub total_files: usize,
    pub coverage: f64,
    pub quality_score: f64,
    pub grade: String,
    pub total_violations: usize,
    pub file_summaries: Vec<FileQualitySummaryData>,
}

#[derive(Serialize)]
pub struct FileQualitySummaryData {
    pub path: String,
    pub quality_score: f64,
    pub violation_count: usize,
    pub critical_count: usize,
    pub high_count: usize,
    pub medium_count: usize,
    pub low_count: usize,
    pub grade: String,
    pub is_mapped: bool,
}

impl From<SpecQualitySummary> for SpecQualitySummaryData {
    fn from(summary: SpecQualitySummary) -> Self {
        Self {
            spec_id: summary.spec_id,
            mapped_files: summary.mapped_files,
            total_files: summary.total_files,
            coverage: summary.coverage,
            quality_score: summary.quality_score,
            grade: summary.grade,
            total_violations: summary.total_violations,
            file_summaries: summary
                .file_summaries
                .into_iter()
                .map(FileQualitySummaryData::from)
                .collect(),
        }
    }
}

impl From<FileQualitySummary> for FileQualitySummaryData {
    fn from(summary: FileQualitySummary) -> Self {
        Self {
            path: summary.path,
            quality_score: summary.quality_score,
            violation_count: summary.violation_count,
            critical_count: summary.critical_count,
            high_count: summary.high_count,
            medium_count: summary.medium_count,
            low_count: summary.low_count,
            grade: summary.grade,
            is_mapped: summary.is_mapped,
        }
    }
}
