//! Mapping-Quality Integration Module
//!
//! Combines mapping data with quality scores to provide spec-to-code quality insights.

use crate::code_quality::{RuleChecker, RuleSeverity, Violation};
use crate::mapping::{
    normalize_mapping_file_path, resolve_mapping_file_path, MappingFile, MappingManager,
};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Result type for integration operations
pub type Result<T> = std::result::Result<T, String>;

/// Per-file quality summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileQualitySummary {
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

/// Spec-to-code quality summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecQualitySummary {
    pub spec_id: String,
    pub mapped_files: usize,
    pub total_files: usize,
    pub coverage: f64,
    pub quality_score: f64,
    pub grade: String,
    pub total_violations: usize,
    pub file_summaries: Vec<FileQualitySummary>,
}

/// Unmapped file with violations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnmappedFileWithIssues {
    pub path: String,
    pub quality_score: f64,
    pub violation_count: usize,
    pub violations: Vec<Violation>,
}

/// Complete mapping-quality report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MappingQualityReport {
    pub project_path: String,
    pub total_specs: usize,
    pub total_files: usize,
    pub mapped_files: usize,
    pub unmapped_files: usize,
    pub overall_quality_score: f64,
    pub overall_grade: String,
    pub spec_summaries: Vec<SpecQualitySummary>,
    pub unmapped_with_issues: Vec<UnmappedFileWithIssues>,
}

fn compare_quality_scores_nan_last(a: f64, b: f64) -> Ordering {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => a.total_cmp(&b),
    }
}

fn sort_spec_summaries_by_quality_score(summaries: &mut [SpecQualitySummary]) {
    summaries.sort_by(|a, b| compare_quality_scores_nan_last(a.quality_score, b.quality_score));
}

/// Integration report generator
pub struct MappingQualityIntegrator {
    project_root: PathBuf,
    rule_checker: RuleChecker,
}

impl MappingQualityIntegrator {
    /// Create a new integrator
    pub fn new<P: AsRef<Path>>(project_root: P) -> Self {
        Self {
            project_root: project_root.as_ref().to_path_buf(),
            rule_checker: RuleChecker::new(),
        }
    }

    /// Generate the complete mapping-quality report
    pub fn generate_report(&self) -> Result<MappingQualityReport> {
        // Load mappings
        let manager = MappingManager::new();
        let mapping_file = manager.load()?;

        // Collect all source files
        let all_source_files = self.collect_source_files()?;

        // Separate mapped and unmapped files
        let mapped_files_set = self.collect_mapped_files(&mapping_file);
        let mapped_files: Vec<String> = mapped_files_set.iter().cloned().collect();
        let unmapped_files: Vec<String> = all_source_files
            .iter()
            .filter(|f| !mapped_files_set.contains(*f))
            .cloned()
            .collect();

        // Analyze quality for mapped files by spec
        let spec_summaries = self.analyze_spec_quality(&mapping_file, &mapped_files_set)?;

        // Analyze quality for unmapped files
        let unmapped_with_issues = self.analyze_unmapped_files(&unmapped_files)?;

        // Calculate overall metrics
        let total_files = all_source_files.len();
        let mapped_count = mapped_files.len();
        let unmapped_count = unmapped_files.len();
        let overall_quality_score =
            self.calculate_overall_quality(&spec_summaries, &unmapped_with_issues);
        let overall_grade = self.score_to_grade(overall_quality_score);

        Ok(MappingQualityReport {
            project_path: self.project_root.display().to_string(),
            total_specs: mapping_file.mappings.len(),
            total_files,
            mapped_files: mapped_count,
            unmapped_files: unmapped_count,
            overall_quality_score,
            overall_grade,
            spec_summaries,
            unmapped_with_issues,
        })
    }

    /// Collect all source files in the project
    fn collect_source_files(&self) -> Result<Vec<String>> {
        let mut files = Vec::new();

        for entry in walkdir::WalkDir::new(&self.project_root)
            .follow_links(false)
            .max_depth(10)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }

            let path = entry.path();
            let path_str = path.to_string_lossy();

            // Skip common exclude directories
            if path_str.contains("/target/")
                || path_str.contains("/node_modules/")
                || path_str.contains("/.git/")
                || path_str.contains("/.gido/")
                || path_str.contains("/dist/")
                || path_str.contains("/build/")
            {
                continue;
            }

            // Check for supported file extensions
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go") {
                    // Store relative path from project root
                    if let Ok(rel_path) = path.strip_prefix(&self.project_root) {
                        files.push(rel_path.display().to_string());
                    }
                }
            }
        }

        Ok(files)
    }

    /// Collect all mapped files into a set
    fn collect_mapped_files(&self, mapping_file: &MappingFile) -> HashSet<String> {
        let mut set = HashSet::new();
        for entry in mapping_file.mappings.values() {
            for file in &entry.files {
                if let Ok(file) = normalize_mapping_file_path(file) {
                    set.insert(file);
                }
            }
        }
        set
    }

    /// Analyze quality for each spec
    fn analyze_spec_quality(
        &self,
        mapping_file: &MappingFile,
        _mapped_files: &HashSet<String>,
    ) -> Result<Vec<SpecQualitySummary>> {
        let mut summaries = Vec::new();

        for (spec_id, entry) in &mapping_file.mappings {
            let mut file_summaries = Vec::new();
            let mut total_score = 0.0;
            let mut total_violations = 0;

            for file_path in &entry.files {
                if let Some(summary) = self.analyze_file_quality(file_path, true)? {
                    total_score += summary.quality_score;
                    total_violations += summary.violation_count;
                    file_summaries.push(summary);
                }
            }

            // Count total files in spec (mapped files that exist)
            let mapped_count = file_summaries.len();
            let coverage = if mapped_count > 0 {
                mapped_count as f64 / entry.files.len().max(1) as f64
            } else {
                0.0
            };

            let avg_score = if mapped_count > 0 {
                total_score / mapped_count as f64
            } else {
                1.0
            };

            summaries.push(SpecQualitySummary {
                spec_id: spec_id.clone(),
                mapped_files: mapped_count,
                total_files: entry.files.len(),
                coverage,
                quality_score: avg_score,
                grade: self.score_to_grade(avg_score),
                total_violations,
                file_summaries,
            });
        }

        // Sort by quality score (ascending - worst first)
        sort_spec_summaries_by_quality_score(&mut summaries);

        Ok(summaries)
    }

    /// Analyze quality for unmapped files
    fn analyze_unmapped_files(
        &self,
        unmapped_files: &[String],
    ) -> Result<Vec<UnmappedFileWithIssues>> {
        let mut issues = Vec::new();

        for file_path in unmapped_files {
            let Ok(full_path) = resolve_mapping_file_path(&self.project_root, file_path) else {
                continue;
            };
            if !full_path.exists() {
                continue;
            }

            if let Ok(code) = std::fs::read_to_string(&full_path) {
                let violations = self.rule_checker.check_all(&code, 10, 4, 150, 5);

                if !violations.is_empty() {
                    let score = self.calculate_file_score(&violations);
                    issues.push(UnmappedFileWithIssues {
                        path: file_path.clone(),
                        quality_score: score,
                        violation_count: violations.len(),
                        violations,
                    });
                }
            }
        }

        // Sort by violation count (descending)
        issues.sort_by_key(|issue| std::cmp::Reverse(issue.violation_count));

        Ok(issues)
    }

    /// Analyze quality for a single file
    fn analyze_file_quality(
        &self,
        file_path: &str,
        is_mapped: bool,
    ) -> Result<Option<FileQualitySummary>> {
        let full_path = match resolve_mapping_file_path(&self.project_root, file_path) {
            Ok(path) => path,
            Err(_) => return Ok(None),
        };
        if !full_path.exists() {
            return Ok(None);
        }

        let code = std::fs::read_to_string(&full_path)
            .map_err(|e| format!("파일 {} 읽기 실패: {}", file_path, e))?;

        let violations = self.rule_checker.check_all(&code, 10, 4, 150, 5);

        let mut critical_count = 0;
        let mut high_count = 0;
        let mut medium_count = 0;
        let mut low_count = 0;

        for v in &violations {
            match v.severity {
                RuleSeverity::Critical => critical_count += 1,
                RuleSeverity::High => high_count += 1,
                RuleSeverity::Medium => medium_count += 1,
                RuleSeverity::Low => low_count += 1,
            }
        }

        let score = self.calculate_file_score(&violations);
        let grade = self.score_to_grade(score);

        Ok(Some(FileQualitySummary {
            path: file_path.to_string(),
            quality_score: score,
            violation_count: violations.len(),
            critical_count,
            high_count,
            medium_count,
            low_count,
            grade,
            is_mapped,
        }))
    }

    /// Calculate quality score for a file based on violations
    fn calculate_file_score(&self, violations: &[Violation]) -> f64 {
        if violations.is_empty() {
            return 1.0;
        }

        // Weight violations by severity
        let mut penalty = 0.0;
        for v in violations {
            penalty += match v.severity {
                RuleSeverity::Critical => 0.3,
                RuleSeverity::High => 0.15,
                RuleSeverity::Medium => 0.05,
                RuleSeverity::Low => 0.01,
            };
        }

        // Cap at 1.0, minimum 0.0
        f64::max(1.0 - penalty, 0.0)
    }

    /// Calculate overall quality score
    fn calculate_overall_quality(
        &self,
        spec_summaries: &[SpecQualitySummary],
        unmapped_with_issues: &[UnmappedFileWithIssues],
    ) -> f64 {
        let mut total_score = 0.0;
        let mut total_weight = 0.0;

        // Weight mapped files by number of files
        for spec in spec_summaries {
            if spec.mapped_files > 0 {
                total_score += spec.quality_score * spec.mapped_files as f64;
                total_weight += spec.mapped_files as f64;
            }
        }

        // Weight unmapped files with issues (penalty)
        for unmapped in unmapped_with_issues {
            total_score += unmapped.quality_score * 0.5; // Lower weight for unmapped
            total_weight += 0.5;
        }

        if total_weight > 0.0 {
            total_score / total_weight
        } else {
            1.0
        }
    }

    /// Convert score to grade
    fn score_to_grade(&self, score: f64) -> String {
        match score {
            s if s >= 0.9 => "Excellent".to_string(),
            s if s >= 0.8 => "Good".to_string(),
            s if s >= 0.7 => "Fair".to_string(),
            s if s >= 0.6 => "Poor".to_string(),
            _ => "Critical".to_string(),
        }
    }

    /// Get quality summary for a specific spec
    pub fn get_spec_quality(&self, spec_id: &str) -> Result<Option<SpecQualitySummary>> {
        let manager = MappingManager::new();
        let mapping_file = manager.load()?;

        if let Some(entry) = mapping_file.mappings.get(spec_id) {
            let mut file_summaries = Vec::new();
            let mut total_score = 0.0;
            let mut total_violations = 0;

            for file_path in &entry.files {
                if let Some(summary) = self.analyze_file_quality(file_path, true)? {
                    total_score += summary.quality_score;
                    total_violations += summary.violation_count;
                    file_summaries.push(summary);
                }
            }

            let mapped_count = file_summaries.len();
            let coverage = if mapped_count > 0 {
                mapped_count as f64 / entry.files.len().max(1) as f64
            } else {
                0.0
            };

            let avg_score = if mapped_count > 0 {
                total_score / mapped_count as f64
            } else {
                1.0
            };

            Ok(Some(SpecQualitySummary {
                spec_id: spec_id.to_string(),
                mapped_files: mapped_count,
                total_files: entry.files.len(),
                coverage,
                quality_score: avg_score,
                grade: self.score_to_grade(avg_score),
                total_violations,
                file_summaries,
            }))
        } else {
            Ok(None)
        }
    }
}

impl Default for MappingQualityIntegrator {
    fn default() -> Self {
        Self::new(".")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_integrator() -> MappingQualityIntegrator {
        MappingQualityIntegrator::new(".")
    }

    fn spec_summary(spec_id: &str, quality_score: f64) -> SpecQualitySummary {
        SpecQualitySummary {
            spec_id: spec_id.to_string(),
            mapped_files: 1,
            total_files: 1,
            coverage: 1.0,
            quality_score,
            grade: "Test".to_string(),
            total_violations: 0,
            file_summaries: vec![],
        }
    }

    #[test]
    fn sort_spec_summaries_by_quality_score_handles_nan() {
        let mut summaries = vec![
            spec_summary("nan-score", f64::NAN),
            spec_summary("low-score", 0.1),
            spec_summary("high-score", 0.9),
        ];

        sort_spec_summaries_by_quality_score(&mut summaries);

        assert_eq!(summaries[0].spec_id, "low-score");
        assert_eq!(summaries[1].spec_id, "high-score");
        assert_eq!(summaries[2].spec_id, "nan-score");
    }

    #[cfg(unix)]
    #[test]
    fn collect_source_files_does_not_follow_symlinked_directories() {
        let dir = tempfile::tempdir().expect("temp dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::fs::write(dir.path().join("local.rs"), "fn local() {}").expect("local file");
        std::fs::write(outside.path().join("outside.rs"), "fn outside() {}").expect("outside file");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("linked")).expect("symlink dir");

        let integrator = MappingQualityIntegrator::new(dir.path());
        let files = integrator.collect_source_files().expect("source files");

        assert_eq!(files, vec!["local.rs".to_string()]);
    }

    #[test]
    fn test_calculate_file_score_no_violations() {
        let integrator = create_test_integrator();
        let score = integrator.calculate_file_score(&[]);
        assert_eq!(score, 1.0);
    }

    #[test]
    fn test_calculate_file_score_with_critical_violation() {
        let integrator = create_test_integrator();
        let violations = vec![Violation {
            rule_id: "test".to_string(),
            line: 1,
            message: "test".to_string(),
            severity: RuleSeverity::Critical,
        }];
        let score = integrator.calculate_file_score(&violations);
        assert_eq!(score, 0.7); // 1.0 - 0.3
    }

    #[test]
    fn test_calculate_file_score_with_multiple_violations() {
        let integrator = create_test_integrator();
        let violations = vec![
            Violation {
                rule_id: "test1".to_string(),
                line: 1,
                message: "test1".to_string(),
                severity: RuleSeverity::Critical,
            },
            Violation {
                rule_id: "test2".to_string(),
                line: 2,
                message: "test2".to_string(),
                severity: RuleSeverity::High,
            },
        ];
        let score = integrator.calculate_file_score(&violations);
        assert_eq!(score, 0.55); // 1.0 - 0.3 - 0.15
    }

    #[test]
    fn test_score_to_grade() {
        let integrator = create_test_integrator();
        assert_eq!(integrator.score_to_grade(0.95), "Excellent");
        assert_eq!(integrator.score_to_grade(0.85), "Good");
        assert_eq!(integrator.score_to_grade(0.75), "Fair");
        assert_eq!(integrator.score_to_grade(0.65), "Poor");
        assert_eq!(integrator.score_to_grade(0.5), "Critical");
    }

    #[test]
    fn test_file_quality_summary_serialization() {
        let summary = FileQualitySummary {
            path: "src/test.rs".to_string(),
            quality_score: 0.85,
            violation_count: 2,
            critical_count: 0,
            high_count: 1,
            medium_count: 1,
            low_count: 0,
            grade: "Good".to_string(),
            is_mapped: true,
        };

        let json = serde_json::to_string(&summary).unwrap();
        assert!(json.contains("\"quality_score\":0.85"));
        assert!(json.contains("\"grade\":\"Good\""));
    }

    #[test]
    fn test_spec_quality_summary_serialization() {
        let summary = SpecQualitySummary {
            spec_id: "G-SFR-AUTH-001".to_string(),
            mapped_files: 5,
            total_files: 5,
            coverage: 1.0,
            quality_score: 0.82,
            grade: "Good".to_string(),
            total_violations: 3,
            file_summaries: vec![],
        };

        let json = serde_json::to_string(&summary).unwrap();
        assert!(json.contains("\"spec_id\":\"G-SFR-AUTH-001\""));
        assert!(json.contains("\"coverage\":1"));
    }

    #[test]
    fn test_mapping_quality_report_serialization() {
        let report = MappingQualityReport {
            project_path: "/test".to_string(),
            total_specs: 1,
            total_files: 10,
            mapped_files: 8,
            unmapped_files: 2,
            overall_quality_score: 0.8,
            overall_grade: "Good".to_string(),
            spec_summaries: vec![],
            unmapped_with_issues: vec![],
        };

        let json = serde_json::to_string(&report).unwrap();
        assert!(json.contains("\"overall_quality_score\":0.8"));
        assert!(json.contains("\"mapped_files\":8"));
    }
}
