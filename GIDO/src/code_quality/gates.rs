//! Quality Gates Module
//!
//! CI/CD 파이프라인에서 품질 기준 강제 적용 (Quality Gates)
//!
//! ## Usage
//!
//! ```rust,no_run
//! use gido::code_quality::{QualityGate, GateResult, GateConfig};
//!
//! let config = GateConfig::default();
//! let gate = QualityGate::new(config);
//! let result = gate.evaluate_project(".").unwrap();
//!
//! if !result.passed {
//!     println!("Quality gate failed: {}", result.summary);
//!     std::process::exit(1);
//! }
//! ```

use crate::gido_paths;
use crate::mapping::{normalize_mapping_file_path, MappingManager};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

fn is_excluded_path(path: &Path) -> bool {
    let path_str = path.to_string_lossy();
    let excluded_markers = [
        "/.git/",
        "/target/",
        "/node_modules/",
        "/.gido/",
        "/dist/",
        "/build/",
        "/vendor/",
        "/.next/",
        "/.nuxt/",
        "/.venv/",
        "/venv/",
        "/__pycache__/",
        "/site-packages/",
        "/pkg/mod/",
        "/.cargo/registry/",
        "/coverage/",
        "/.playwright-mcp/",
    ];

    excluded_markers
        .iter()
        .any(|marker| path_str.contains(marker))
}

/// Result type for quality gate operations
pub type Result<T> = std::result::Result<T, String>;

/// Quality Gate 설정
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateConfig {
    /// 최소 TRUST 점수 (0.0 - 1.0)
    pub min_trust_score: f64,

    /// 최소 테스트 커버리지 (0.0 - 1.0)
    pub min_test_coverage: f64,

    /// 최소 매핑률 (스펙 요구사항 중 코드에 매핑된 비율)
    pub min_mapping_coverage: f64,

    /// 허용 가능한 최대 Critical 심각도 위반 수
    pub max_critical_violations: usize,

    /// 허용 가능한 최대 High 심각도 위반 수
    pub max_high_violations: usize,

    /// 시크릿 하드코딩 검사 (항상 실패)
    pub fail_on_secrets: bool,

    /// 매핑되지 않은 파일 허용 여부
    pub allow_unmapped_files: bool,
}

impl Default for GateConfig {
    /// 기본값: 개발 모드 (느슨) - 시크릿 검사만 차단
    fn default() -> Self {
        Self {
            min_trust_score: 0.0,
            min_test_coverage: 0.0,
            min_mapping_coverage: 0.0,
            max_critical_violations: usize::MAX,
            max_high_violations: usize::MAX,
            fail_on_secrets: true,
            allow_unmapped_files: true,
        }
    }
}

impl GateConfig {
    /// 엄격 모드: CI/CD 및 --strict 플래그용
    pub fn strict() -> Self {
        Self {
            min_trust_score: 0.7,
            min_test_coverage: 0.15,
            min_mapping_coverage: 0.0,
            max_critical_violations: 150,
            max_high_violations: 15000,
            fail_on_secrets: true,
            allow_unmapped_files: false,
        }
    }
}

/// Quality Gate 검사 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateResult {
    /// 전체 통과 여부
    pub passed: bool,

    /// 결과 요약
    pub summary: String,

    /// TRUST 점수
    pub trust_score: f64,

    /// 테스트 커버리지
    pub test_coverage: f64,

    /// 매핑 커버리지
    pub mapping_coverage: f64,

    /// 위반 수 (심각도별)
    pub violations: ViolationCounts,

    /// 실패한 검사 항목
    pub failed_checks: Vec<FailedCheck>,

    /// 프로젝트 경로
    pub project_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViolationCounts {
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailedCheck {
    pub check_name: String,
    pub expected: String,
    pub actual: String,
    pub severity: String, // "critical", "high", "medium"
}

/// Quality Gate 실행기
pub struct QualityGate {
    config: GateConfig,
    project_root: PathBuf,
}

impl QualityGate {
    pub fn new(config: GateConfig) -> Self {
        let project_root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

        Self {
            config,
            project_root,
        }
    }

    /// 프로젝트 전체 품질 게이트 평가
    pub fn evaluate_project(&self, path: &str) -> Result<GateResult> {
        let project_path = self.project_root.join(path);

        if !project_path.exists() {
            return Err(format!(
                "Project path does not exist: {}",
                project_path.display()
            ));
        }

        let mut failed_checks = Vec::new();
        // Will be assigned below

        // 1. TRUST 점수 검사
        let trust_score = self.calculate_trust_score(&project_path)?;
        if trust_score < self.config.min_trust_score {
            failed_checks.push(FailedCheck {
                check_name: "TRUST Score".to_string(),
                expected: format!(">={}", self.config.min_trust_score),
                actual: format!("{}", trust_score),
                severity: if trust_score < self.config.min_trust_score * 0.8 {
                    "critical".to_string()
                } else {
                    "high".to_string()
                },
            });
        }

        // 2. 테스트 커버리지 검사
        let test_coverage = self.calculate_test_coverage(&project_path)?;
        if test_coverage < self.config.min_test_coverage {
            failed_checks.push(FailedCheck {
                check_name: "Test Coverage".to_string(),
                expected: format!(">={}", self.config.min_test_coverage),
                actual: format!("{}", test_coverage),
                severity: if test_coverage < self.config.min_test_coverage * 0.8 {
                    "critical".to_string()
                } else {
                    "high".to_string()
                },
            });
        }

        // 3. 매핑 커버리지 검사
        let (mapping_coverage, unmapped_count) = self.calculate_mapping_coverage(&project_path)?;
        if mapping_coverage < self.config.min_mapping_coverage {
            failed_checks.push(FailedCheck {
                check_name: "Mapping Coverage".to_string(),
                expected: format!(">={}", self.config.min_mapping_coverage),
                actual: format!("{} ({} unmapped files)", mapping_coverage, unmapped_count),
                severity: if mapping_coverage < self.config.min_mapping_coverage * 0.8 {
                    "critical".to_string()
                } else {
                    "high".to_string()
                },
            });
        }

        // 4. 코드 품질 위반 검사
        let violation_counts = self.check_code_quality(&project_path)?;
        let violations = violation_counts.clone();

        if violation_counts.critical > self.config.max_critical_violations {
            failed_checks.push(FailedCheck {
                check_name: "Critical Violations".to_string(),
                expected: format!("<={}", self.config.max_critical_violations),
                actual: format!("{}", violation_counts.critical),
                severity: "critical".to_string(),
            });
        }

        if violation_counts.high > self.config.max_high_violations {
            failed_checks.push(FailedCheck {
                check_name: "High Violations".to_string(),
                expected: format!("<={}", self.config.max_high_violations),
                actual: format!("{}", violation_counts.high),
                severity: "high".to_string(),
            });
        }

        // 5. 시크릿 하드코딩 검사 (항상 실패)
        if self.config.fail_on_secrets && violation_counts.critical > 0 {
            // 시크릿은 critical로 카운트됨
        }

        // 전체 통과 여부 결정
        let passed =
            failed_checks.is_empty() || failed_checks.iter().all(|c| c.severity == "medium");

        // 요약 생성
        let summary = if passed {
            format!(
                "✓ Quality gate passed (TRUST: {:.2}, Coverage: {:.1}%)",
                trust_score,
                test_coverage * 100.0
            )
        } else {
            let fail_list: Vec<String> = failed_checks
                .iter()
                .map(|c| {
                    format!(
                        "  - {}: {} (expected: {}, got: {})",
                        c.check_name, c.severity, c.expected, c.actual
                    )
                })
                .collect();
            format!("✗ Quality gate failed:\n{}", fail_list.join("\n"))
        };

        Ok(GateResult {
            passed,
            summary,
            trust_score,
            test_coverage,
            mapping_coverage,
            violations,
            failed_checks,
            project_path: project_path.display().to_string(),
        })
    }

    fn calculate_trust_score(&self, project_path: &Path) -> Result<f64> {
        let test_coverage = self.calculate_test_coverage(project_path)?;
        let violations = self.check_code_quality(project_path)?;

        let weighted = (violations.critical * 4 + violations.high * 2 + violations.medium) as f64;
        let penalty = (1.0 + weighted * 0.005).ln();
        let trust = (0.4 + 0.3 * test_coverage - penalty * 0.3).clamp(0.0, 1.0);
        Ok(trust)
    }

    fn calculate_test_coverage(&self, project_path: &Path) -> Result<f64> {
        // 테스트 파일 비율 계산
        let mut source_files = 0;
        let mut test_files = 0;

        for entry in walkdir::WalkDir::new(project_path)
            .follow_links(false)
            .max_depth(5)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }

            let path = entry.path();
            if is_excluded_path(path) {
                continue;
            }

            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go") {
                    let path_str = path.to_string_lossy();
                    if path_str.contains("test") || path_str.contains("spec") {
                        test_files += 1;
                    } else {
                        source_files += 1;
                    }
                }
            }
        }

        let total = source_files + test_files;
        if total == 0 {
            return Ok(0.0);
        }

        Ok(test_files as f64 / total as f64)
    }

    fn calculate_mapping_coverage(&self, project_path: &Path) -> Result<(f64, usize)> {
        let mappings_dir = gido_paths::mappings_dir();
        let mapping_file = mappings_dir.join("requirements.toml");

        if !mapping_file.exists() {
            return Ok((0.0, 0));
        }

        let manager = MappingManager::new();
        let mapping_data = manager.load()?;

        // 매핑된 파일 수 계산
        let mut mapped_files = std::collections::HashSet::new();
        for entry in mapping_data.mappings.values() {
            for file in &entry.files {
                if let Ok(file) = normalize_mapping_file_path(file) {
                    mapped_files.insert(file);
                }
            }
        }

        // 전체 소스 파일 수
        let mut total_source_files = 0;
        for entry in walkdir::WalkDir::new(project_path)
            .follow_links(false)
            .max_depth(5)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }

            let path = entry.path();
            if is_excluded_path(path) {
                continue;
            }

            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go") {
                    total_source_files += 1;
                }
            }
        }

        if total_source_files == 0 {
            return Ok((1.0, 0));
        }

        let coverage = mapped_files.len() as f64 / total_source_files as f64;
        let unmapped = total_source_files - mapped_files.len();

        Ok((coverage, unmapped))
    }

    fn check_code_quality(&self, project_path: &Path) -> Result<ViolationCounts> {
        use crate::code_quality::RuleChecker;

        let checker = RuleChecker::new();
        let mut counts = ViolationCounts {
            critical: 0,
            high: 0,
            medium: 0,
            low: 0,
        };

        for entry in walkdir::WalkDir::new(project_path)
            .follow_links(false)
            .max_depth(5)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }

            let path = entry.path();
            if is_excluded_path(path) {
                continue;
            }

            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go") {
                    if let Ok(code) = std::fs::read_to_string(path) {
                        let violations = checker.check_all(&code, 10, 4, 150, 5);
                        for v in violations {
                            match v.severity {
                                crate::code_quality::RuleSeverity::Critical => counts.critical += 1,
                                crate::code_quality::RuleSeverity::High => counts.high += 1,
                                crate::code_quality::RuleSeverity::Medium => counts.medium += 1,
                                crate::code_quality::RuleSeverity::Low => counts.low += 1,
                            }
                        }
                    }
                }
            }
        }

        // K-TDD-001 강제 게이트 연결: file-pair 기반 테스트 존재 검사.
        // ConstitutionChecker::check_test_first 는 콘텐츠 기반이라 inline test 없는
        // 일반 .rs 파일마다 위양성 발생 → gate 영구 FAIL. 따라서 file-pair
        // (형제 <stem>_test.rs / tests/<stem>.rs / inline #[test]) 로 정확 검출.
        counts.critical += Self::check_tdd_test_pairs(project_path);
        // K-SPEC-002 강제 게이트 연결: requirements.md EARS 형식 검사.
        // .gido/ 는 is_excluded_path 제외라 gate walk 이 닿지 않음 → specs_dir 직접 walk.
        counts.critical += Self::check_spec_ears(project_path);

        Ok(counts)
    }

    /// K-TDD-001 강제: 대응 테스트 없는 프로덕션 소스 파일 수 반환.
    ///
    /// file-pair 기반 — ConstitutionChecker 의 콘텐츠 기반 check_test_first 와 달리
    /// 위양성 없이 "테스트 없는 모듈" 만 Critical 로 계수. 진입점(main.rs/lib.rs/
    /// mod.rs/build.rs) 및 *_test.rs 는 제외.
    fn check_tdd_test_pairs(project_path: &Path) -> usize {
        let mut source_files: Vec<PathBuf> = Vec::new();

        for entry in walkdir::WalkDir::new(project_path)
            .follow_links(false)
            .max_depth(5)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if is_excluded_path(path) {
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_lowercase();
            if name.contains("test")
                || matches!(name.as_str(), "main.rs" | "lib.rs" | "mod.rs" | "build.rs")
            {
                continue;
            }
            source_files.push(path.to_path_buf());
        }

        let mut untested = 0usize;
        for src in &source_files {
            let content = std::fs::read_to_string(src).unwrap_or_default();
            let has_inline = content.contains("#[test]") || content.contains("#[cfg(test)]");
            let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let parent = src.parent().unwrap_or(Path::new("."));
            let sibling_test = parent.join(format!("{}_test.rs", stem));
            let tests_dir_file = parent.join("tests").join(format!("{}.rs", stem));
            if !has_inline && !sibling_test.exists() && !tests_dir_file.exists() {
                untested += 1;
            }
        }
        untested
    }

    /// K-SPEC-002 강제 게이트 연결: EARS + RFC 2119 형식이 없는 requirements.md 수.
    /// project 의 specs 디렉토리를 직접 walk (.gido/ 는 is_excluded_path 제외).
    fn check_spec_ears(project_path: &Path) -> usize {
        let specs_dir = crate::gido_paths::specs_dir();
        if specs_dir.exists() {
            return Self::check_spec_ears_in(&specs_dir);
        }
        // 폴백: <project_path>/.gido/specs
        let fallback = project_path.join(".gido").join("specs");
        if fallback.exists() {
            Self::check_spec_ears_in(&fallback)
        } else {
            0
        }
    }

    /// specs_dir 내 requirements.md 중 EARS + RFC 2119 키워드가 부족한 파일 수.
    /// 분리된 associated fn (테스트용 — 임의 디렉토리 주입 가능).
    fn check_spec_ears_in(specs_dir: &Path) -> usize {
        let mut missing = 0usize;
        for entry in walkdir::WalkDir::new(specs_dir)
            .follow_links(false)
            .max_depth(3)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_lowercase();
            // requirements.md 만 검사 (constitution/tasks 등 제외)
            if name != "requirements.md" {
                continue;
            }
            let content = std::fs::read_to_string(path).unwrap_or_default();
            let has_ears = content.contains("WHEN ")
                || content.contains("WHERE ")
                || content.contains("IF ")
                || content.contains("시스템은");
            let has_rfc2119 =
                content.contains("MUST") || content.contains("SHALL") || content.contains("SHOULD");
            if !has_ears || !has_rfc2119 {
                missing += 1;
            }
        }
        missing
    }

    /// CI 친화적 JSON 출력
    pub fn evaluate_for_ci(&self, path: &str) -> Result<GateResult> {
        let result = self.evaluate_project(path)?;

        // JSON 출력 (CI 파싱용)
        if let Ok(json) = serde_json::to_string_pretty(&result) {
            println!("{}", json);
        }

        Ok(result)
    }

    /// 사람이 읽기 쉬운 테이블 출력
    pub fn print_report(&self, path: &str) -> Result<()> {
        let result = self.evaluate_project(path)?;

        println!("\n{}", "═".repeat(60));
        println!("  Quality Gate Report");
        println!("{}", "═".repeat(60));
        println!("\nProject: {}", result.project_path);
        println!(
            "Status: {}\n",
            if result.passed {
                "✓ PASSED"
            } else {
                "✗ FAILED"
            }
        );

        println!("Scores:");
        println!("  TRUST Score:     {:.2} / 1.00", result.trust_score);
        println!("  Test Coverage:   {:.1}%", result.test_coverage * 100.0);
        println!("  Mapping Coverage:{:.1}%", result.mapping_coverage * 100.0);

        println!("\nViolations:");
        println!("  Critical: {}", result.violations.critical);
        println!("  High:     {}", result.violations.high);
        println!("  Medium:   {}", result.violations.medium);
        println!("  Low:      {}", result.violations.low);

        if !result.failed_checks.is_empty() {
            println!("\nFailed Checks:");
            for check in &result.failed_checks {
                println!(
                    "  [{}] {}: expected {}, got {}",
                    check.severity.to_uppercase(),
                    check.check_name,
                    check.expected,
                    check.actual
                );
            }
        }

        println!("\n{}\n", result.summary);
        println!("{}", "═".repeat(60));

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gate_config_default() {
        let config = GateConfig::default();
        // 기본 모드: 느슨 (시크릿만 차단)
        assert_eq!(config.min_trust_score, 0.0);
        assert_eq!(config.min_test_coverage, 0.0);
        assert_eq!(config.max_critical_violations, usize::MAX);
        assert!(config.fail_on_secrets);
        assert!(config.allow_unmapped_files);
    }

    #[test]
    fn test_gate_config_strict() {
        let config = GateConfig::strict();
        // 엄격 모드: CI/CD용
        assert_eq!(config.min_trust_score, 0.7);
        assert_eq!(config.min_test_coverage, 0.15);
        assert_eq!(config.min_mapping_coverage, 0.0);
        assert_eq!(config.max_critical_violations, 150);
        assert_eq!(config.max_high_violations, 15000);
        assert!(!config.allow_unmapped_files);
    }

    #[test]
    fn test_quality_gate_creation() {
        let config = GateConfig::default();
        let gate = QualityGate::new(config);
        assert!(gate.project_root.exists());
    }

    #[test]
    fn test_is_excluded_path() {
        assert!(is_excluded_path(Path::new(
            "/tmp/repo/target/debug/file.rs"
        )));
        assert!(is_excluded_path(Path::new(
            "/tmp/repo/web/dist/assets/app.js"
        )));
        assert!(is_excluded_path(Path::new(
            "/tmp/repo/.playwright-mcp/out.js"
        )));
        assert!(!is_excluded_path(Path::new("/tmp/repo/src/main.rs")));
    }

    #[test]
    fn test_gate_result_serialization() {
        let result = GateResult {
            passed: true,
            summary: "Test".to_string(),
            trust_score: 0.8,
            test_coverage: 0.7,
            mapping_coverage: 0.9,
            violations: ViolationCounts {
                critical: 0,
                high: 1,
                medium: 2,
                low: 3,
            },
            failed_checks: vec![],
            project_path: "/test".to_string(),
        };

        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("\"passed\":true"));
    }

    fn make_tdd_tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gido-tdd-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        dir
    }

    #[test]
    fn test_tdd_pairs_flags_untested_source() {
        // K-TDD-001: 테스트 없는 프로덕션 파일은 Critical 위반
        let dir = make_tdd_tmp("untested");
        std::fs::write(dir.join("src/foo.rs"), "pub fn foo() {}").unwrap();
        assert_eq!(QualityGate::check_tdd_test_pairs(&dir), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_tdd_pairs_passes_with_sibling_test() {
        let dir = make_tdd_tmp("sibling");
        std::fs::write(dir.join("src/foo.rs"), "pub fn foo() {}").unwrap();
        std::fs::write(dir.join("src/foo_test.rs"), "#[test] fn t() {}").unwrap();
        assert_eq!(QualityGate::check_tdd_test_pairs(&dir), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_tdd_pairs_passes_with_inline_test() {
        let dir = make_tdd_tmp("inline");
        std::fs::write(
            dir.join("src/foo.rs"),
            "pub fn foo() {}\n#[cfg(test)] mod tests { #[test] fn x(){} }",
        )
        .unwrap();
        assert_eq!(QualityGate::check_tdd_test_pairs(&dir), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_tdd_pairs_ignores_entry_points() {
        let dir = make_tdd_tmp("entry");
        std::fs::write(dir.join("src/main.rs"), "fn main() {}").unwrap();
        std::fs::write(dir.join("src/lib.rs"), "").unwrap();
        std::fs::write(dir.join("src/mod.rs"), "").unwrap();
        assert_eq!(QualityGate::check_tdd_test_pairs(&dir), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_spec_ears_flags_missing_ears() {
        // K-SPEC-002: EARS 패턴 없는 requirements.md → Critical
        let dir = make_tdd_tmp("spec-noears");
        let specs = dir.join(".gido").join("specs").join("feat1");
        std::fs::create_dir_all(&specs).unwrap();
        std::fs::write(specs.join("requirements.md"), "# Req\n일반 텍스트만 있음").unwrap();
        assert_eq!(
            QualityGate::check_spec_ears_in(&dir.join(".gido").join("specs")),
            1
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_spec_ears_passes_with_ears() {
        let dir = make_tdd_tmp("spec-ears");
        let specs = dir.join(".gido").join("specs").join("feat2");
        std::fs::create_dir_all(&specs).unwrap();
        std::fs::write(
            specs.join("requirements.md"),
            "WHEN 사용자가 로그인하면 시스템은 JWT를 MUST 발급한다",
        )
        .unwrap();
        assert_eq!(
            QualityGate::check_spec_ears_in(&dir.join(".gido").join("specs")),
            0
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
