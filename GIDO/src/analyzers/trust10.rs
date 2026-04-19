//! TRUST 5 품질 분석기
//!
//! T - Tested: 테스트 커버리지
//! R - Readable: 가독성
//! U - Unified: 통일성
//! S - Secured: 보안
//! T - Trackable: 추적성

use regex::Regex;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

/// TRUST 5 분석 결과
#[derive(Debug, Clone, Default)]
pub struct Trust10Analysis {
    pub tested: f64,    // T - 테스트
    pub readable: f64,  // R - 가독성
    pub unified: f64,   // U - 통일성
    pub secured: f64,   // S - 보안
    pub trackable: f64, // T - 추적성
    pub details: Trust10Details,
}

/// TRUST 5 상세 정보
#[derive(Debug, Clone, Default)]
pub struct Trust10Details {
    // Tested
    pub test_files_count: usize,
    pub source_files_count: usize,
    pub has_test_dir: bool,
    pub has_coverage_config: bool,

    // Readable
    pub avg_file_lines: usize,
    pub has_readme: bool,
    pub comment_ratio: f64,

    // Unified
    pub has_lint_config: bool,
    pub has_formatter_config: bool,
    pub has_editorconfig: bool,

    // Secured
    pub security_issues: Vec<String>,
    pub has_env_example: bool,
    pub has_gitignore: bool,

    // Trackable
    pub has_git: bool,
    pub has_ci_config: bool,
    pub recent_commits: usize,
}

impl Trust10Analysis {
    /// 전체 점수 계산
    pub fn overall_score(&self) -> f64 {
        (self.tested + self.readable + self.unified + self.secured + self.trackable) / 5.0
    }
}

/// TRUST 5 분석기
pub struct Trust10Analyzer {
    base_path: std::path::PathBuf,
}

impl Trust10Analyzer {
    pub fn new<P: AsRef<Path>>(path: P) -> Self {
        Self {
            base_path: path.as_ref().to_path_buf(),
        }
    }

    /// 전체 TRUST 5 분석 수행
    pub fn analyze(&self) -> Trust10Analysis {
        let mut analysis = Trust10Analysis::default();

        // 1. Tested 분석
        self.analyze_tested(&mut analysis);

        // 2. Readable 분석
        self.analyze_readable(&mut analysis);

        // 3. Unified 분석
        self.analyze_unified(&mut analysis);

        // 4. Secured 분석
        self.analyze_secured(&mut analysis);

        // 5. Trackable 분석
        self.analyze_trackable(&mut analysis);

        analysis
    }

    /// T - Tested 분석
    fn analyze_tested(&self, analysis: &mut Trust10Analysis) {
        let mut test_files = 0;
        let mut source_files = 0;

        // 테스트 디렉토리 존재 확인
        let test_dirs = ["tests", "__tests__", "test", "spec", "specs"];
        for dir in &test_dirs {
            if self.base_path.join(dir).exists() {
                analysis.details.has_test_dir = true;
                break;
            }
        }

        // 파일 순회
        for entry in WalkDir::new(&self.base_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path = entry.path();
            let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

            // node_modules, target 등 제외
            if path.to_string_lossy().contains("node_modules")
                || path.to_string_lossy().contains("/target/")
                || path.to_string_lossy().contains("/.git/")
            {
                continue;
            }

            // 소스 파일 확장자
            let source_exts = ["rs", "ts", "tsx", "js", "jsx", "py", "go", "java"];
            if source_exts.contains(&ext) {
                source_files += 1;

                // 테스트 파일 패턴
                if filename.contains("_test.")
                    || filename.contains(".test.")
                    || filename.contains(".spec.")
                    || filename.contains("_spec.")
                    || filename.ends_with("_test.rs")
                    || filename.ends_with("_test.go")
                    || path.to_string_lossy().contains("/tests/")
                    || path.to_string_lossy().contains("/__tests__/")
                {
                    test_files += 1;
                }
            }
        }

        // 커버리지 설정 확인
        let coverage_files = [
            "jest.config.js",
            "jest.config.ts",
            "vitest.config.ts",
            "pytest.ini",
            "setup.cfg",
            "tarpaulin.toml",
            ".coveragerc",
            "codecov.yml",
            ".nycrc",
        ];
        for file in &coverage_files {
            if self.base_path.join(file).exists() {
                analysis.details.has_coverage_config = true;
                break;
            }
        }

        analysis.details.test_files_count = test_files;
        analysis.details.source_files_count = source_files;

        // Tested 점수 계산
        let mut score = 0.0;

        // 테스트 파일 비율 (0-40점)
        if source_files > 0 {
            let ratio = test_files as f64 / source_files as f64;
            score += (ratio * 100.0).min(40.0);
        }

        // 테스트 디렉토리 존재 (20점)
        if analysis.details.has_test_dir {
            score += 20.0;
        }

        // 커버리지 설정 존재 (20점)
        if analysis.details.has_coverage_config {
            score += 20.0;
        }

        // 최소 테스트 파일 (20점)
        if test_files >= 3 {
            score += 20.0;
        } else if test_files >= 1 {
            score += 10.0;
        }

        analysis.tested = score.min(100.0);
    }

    /// R - Readable 분석
    fn analyze_readable(&self, analysis: &mut Trust10Analysis) {
        let mut total_lines = 0;
        let mut comment_lines = 0;
        let mut file_count = 0;

        // README 존재 확인
        analysis.details.has_readme =
            self.base_path.join("README.md").exists() || self.base_path.join("readme.md").exists();

        // 소스 파일 분석
        for entry in WalkDir::new(&self.base_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path = entry.path();
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

            // 제외 경로
            if path.to_string_lossy().contains("node_modules")
                || path.to_string_lossy().contains("/target/")
                || path.to_string_lossy().contains("/.git/")
            {
                continue;
            }

            let source_exts = ["rs", "ts", "tsx", "js", "jsx", "py", "go", "java"];
            if !source_exts.contains(&ext) {
                continue;
            }

            if let Ok(content) = fs::read_to_string(path) {
                let lines: Vec<&str> = content.lines().collect();
                total_lines += lines.len();
                file_count += 1;

                // 주석 라인 카운트
                for line in &lines {
                    let trimmed = line.trim();
                    if trimmed.starts_with("//")
                        || trimmed.starts_with("#")
                        || trimmed.starts_with("/*")
                        || trimmed.starts_with("*")
                        || trimmed.starts_with("\"\"\"")
                        || trimmed.starts_with("'''")
                    {
                        comment_lines += 1;
                    }
                }
            }
        }

        // 평균 파일 라인 수
        analysis.details.avg_file_lines = if file_count > 0 {
            total_lines / file_count
        } else {
            0
        };

        // 주석 비율
        analysis.details.comment_ratio = if total_lines > 0 {
            comment_lines as f64 / total_lines as f64 * 100.0
        } else {
            0.0
        };

        // Readable 점수 계산
        let mut score: f64 = 0.0;

        // README 존재 (30점)
        if analysis.details.has_readme {
            score += 30.0;
        }

        // 평균 파일 크기 (30점) - 300줄 이하가 이상적
        if analysis.details.avg_file_lines > 0 {
            if analysis.details.avg_file_lines <= 200 {
                score += 30.0;
            } else if analysis.details.avg_file_lines <= 300 {
                score += 20.0;
            } else if analysis.details.avg_file_lines <= 500 {
                score += 10.0;
            }
        }

        // 주석 비율 (40점) - 5~15%가 이상적
        if analysis.details.comment_ratio >= 5.0 && analysis.details.comment_ratio <= 20.0 {
            score += 40.0;
        } else if analysis.details.comment_ratio >= 3.0 && analysis.details.comment_ratio <= 25.0 {
            score += 25.0;
        } else if analysis.details.comment_ratio > 0.0 {
            score += 10.0;
        }

        analysis.readable = score.min(100.0);
    }

    /// U - Unified 분석
    fn analyze_unified(&self, analysis: &mut Trust10Analysis) {
        // 린트 설정 파일
        let lint_files = [
            ".eslintrc",
            ".eslintrc.js",
            ".eslintrc.json",
            ".eslintrc.yaml",
            ".eslintrc.yml",
            "eslint.config.js",
            "eslint.config.mjs",
            "ruff.toml",
            "pyproject.toml",
            ".ruff.toml",
            ".golangci.yml",
            ".golangci.yaml",
            "clippy.toml",
            ".clippy.toml",
            "checkstyle.xml",
            ".checkstyle",
            "biome.json",
            "biome.jsonc",
        ];

        for file in &lint_files {
            if self.base_path.join(file).exists() {
                analysis.details.has_lint_config = true;
                break;
            }
        }

        // Cargo.toml의 [lints] 섹션 확인
        if !analysis.details.has_lint_config {
            if let Ok(content) = fs::read_to_string(self.base_path.join("Cargo.toml")) {
                if content.contains("[lints]") || content.contains("[workspace.lints]") {
                    analysis.details.has_lint_config = true;
                }
            }
        }

        // 포매터 설정 파일
        let formatter_files = [
            ".prettierrc",
            ".prettierrc.js",
            ".prettierrc.json",
            ".prettierrc.yaml",
            "prettier.config.js",
            "prettier.config.mjs",
            "rustfmt.toml",
            ".rustfmt.toml",
            "black.toml",
            ".black",
            "pyproject.toml",
            "gofmt",
            ".gofmt",
        ];

        for file in &formatter_files {
            if self.base_path.join(file).exists() {
                analysis.details.has_formatter_config = true;
                break;
            }
        }

        // EditorConfig
        analysis.details.has_editorconfig = self.base_path.join(".editorconfig").exists();

        // Unified 점수 계산
        let mut score: f64 = 0.0;

        // 린트 설정 (40점)
        if analysis.details.has_lint_config {
            score += 40.0;
        }

        // 포매터 설정 (40점)
        if analysis.details.has_formatter_config {
            score += 40.0;
        }

        // EditorConfig (20점)
        if analysis.details.has_editorconfig {
            score += 20.0;
        }

        analysis.unified = score.min(100.0);
    }

    /// S - Secured 분석
    fn analyze_secured(&self, analysis: &mut Trust10Analysis) {
        // .gitignore 존재
        analysis.details.has_gitignore = self.base_path.join(".gitignore").exists();

        // .env.example 존재 (.env 대신 예시 파일)
        analysis.details.has_env_example = self.base_path.join(".env.example").exists()
            || self.base_path.join(".env.sample").exists()
            || self.base_path.join(".env.template").exists();

        // 보안 취약점 패턴 검색
        let secret_patterns = vec![
            (
                r#"(?i)(api[_-]?key|apikey)\s*[=:]\s*["']?[a-zA-Z0-9]{20,}["']?"#,
                "하드코딩된 API 키",
            ),
            (
                r#"(?i)(secret|password|passwd|pwd)\s*[=:]\s*["'][^"']{8,}["']"#,
                "하드코딩된 시크릿/패스워드",
            ),
            (
                r#"(?i)bearer\s+[a-zA-Z0-9\-_]{20,}"#,
                "하드코딩된 Bearer 토큰",
            ),
            (
                r#"-----BEGIN (RSA |EC )?PRIVATE KEY-----"#,
                "프라이빗 키 포함",
            ),
        ];

        let mut security_issues = Vec::new();

        for entry in WalkDir::new(&self.base_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path = entry.path();
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

            // 제외 경로
            if path.to_string_lossy().contains("node_modules")
                || path.to_string_lossy().contains("/target/")
                || path.to_string_lossy().contains("/.git/")
                || path.to_string_lossy().contains("/dist/")
                || path.to_string_lossy().contains("/build/")
            {
                continue;
            }

            // 바이너리 파일 제외
            let text_exts = [
                "rs", "ts", "tsx", "js", "jsx", "py", "go", "java", "json", "yaml", "yml", "toml",
                "env", "sh", "md",
            ];
            if !text_exts.contains(&ext)
                && !path
                    .file_name()
                    .map(|n| n.to_string_lossy().starts_with(".env"))
                    .unwrap_or(false)
            {
                continue;
            }

            if let Ok(content) = fs::read_to_string(path) {
                for (pattern, desc) in &secret_patterns {
                    if let Ok(re) = Regex::new(pattern) {
                        if re.is_match(&content) {
                            let issue = format!(
                                "{}: {}",
                                path.strip_prefix(&self.base_path).unwrap_or(path).display(),
                                desc
                            );
                            if !security_issues.contains(&issue) {
                                security_issues.push(issue);
                            }
                        }
                    }
                }
            }
        }

        // .env 파일에 실제 값이 있는지 확인 (예시가 아닌 실제 값)
        if self.base_path.join(".env").exists() {
            if let Ok(content) = fs::read_to_string(self.base_path.join(".env")) {
                // .env 파일이 있고 실제 값이 있으면 경고
                if content.lines().any(|line| {
                    let trimmed = line.trim();
                    !trimmed.is_empty()
                        && !trimmed.starts_with('#')
                        && trimmed.contains('=')
                        && !trimmed.ends_with("=")
                        && !trimmed.contains("your_")
                        && !trimmed.contains("YOUR_")
                        && !trimmed.contains("<")
                }) {
                    security_issues
                        .push(".env 파일에 실제 값이 포함됨 (.gitignore 확인 필요)".to_string());
                }
            }
        }

        analysis.details.security_issues = security_issues;

        // Secured 점수 계산
        let mut score = 100.0;

        // 보안 이슈 감점 (-20점씩)
        score -= (analysis.details.security_issues.len() as f64 * 20.0).min(60.0);

        // .gitignore 존재 (20점)
        if !analysis.details.has_gitignore {
            score -= 20.0;
        }

        // .env.example 존재 (20점) - .env가 있을 때만
        if self.base_path.join(".env").exists() && !analysis.details.has_env_example {
            score -= 10.0;
        }

        analysis.secured = score.max(0.0);
    }

    /// T - Trackable 분석
    fn analyze_trackable(&self, analysis: &mut Trust10Analysis) {
        // Git 저장소 존재
        analysis.details.has_git = self.base_path.join(".git").exists();

        // CI 설정 파일
        let ci_files = [
            ".github/workflows",
            ".gitlab-ci.yml",
            ".circleci/config.yml",
            "Jenkinsfile",
            ".travis.yml",
            "azure-pipelines.yml",
            "bitbucket-pipelines.yml",
        ];

        for file in &ci_files {
            if self.base_path.join(file).exists() {
                analysis.details.has_ci_config = true;
                break;
            }
        }

        // 최근 커밋 수 확인 (git log)
        if analysis.details.has_git {
            if let Ok(output) = std::process::Command::new("git")
                .args(["log", "--oneline", "-n", "50"])
                .current_dir(&self.base_path)
                .output()
            {
                if output.status.success() {
                    let log = String::from_utf8_lossy(&output.stdout);
                    analysis.details.recent_commits = log.lines().count();
                }
            }
        }

        // Trackable 점수 계산
        let mut score: f64 = 0.0;

        // Git 저장소 (40점)
        if analysis.details.has_git {
            score += 40.0;
        }

        // CI 설정 (30점)
        if analysis.details.has_ci_config {
            score += 30.0;
        }

        // 커밋 히스토리 (30점)
        if analysis.details.recent_commits >= 10 {
            score += 30.0;
        } else if analysis.details.recent_commits >= 5 {
            score += 20.0;
        } else if analysis.details.recent_commits >= 1 {
            score += 10.0;
        }

        analysis.trackable = score.min(100.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_trust10_analyzer_empty_dir() {
        let dir = tempdir().unwrap();
        let analyzer = Trust10Analyzer::new(dir.path());
        let result = analyzer.analyze();

        // 빈 디렉토리는 낮은 점수
        assert!(result.overall_score() < 50.0);
    }

    #[test]
    fn test_trust10_analyzer_with_readme() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("README.md"), "# Test Project").unwrap();

        let analyzer = Trust10Analyzer::new(dir.path());
        let result = analyzer.analyze();

        assert!(result.details.has_readme);
        assert!(result.readable >= 30.0);
    }

    #[test]
    fn test_trust10_analyzer_with_git() {
        let dir = tempdir().unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();

        let analyzer = Trust10Analyzer::new(dir.path());
        let result = analyzer.analyze();

        assert!(result.details.has_git);
        assert!(result.trackable >= 40.0);
    }

    #[test]
    fn test_trust10_analyzer_with_lint_config() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join(".eslintrc.json"), "{}").unwrap();

        let analyzer = Trust10Analyzer::new(dir.path());
        let result = analyzer.analyze();

        assert!(result.details.has_lint_config);
        assert!(result.unified >= 40.0);
    }
}
