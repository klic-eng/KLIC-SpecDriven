//! 공통 유틸리티 함수

use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

// ============================================================================
// Task Classification (Phase 2)
// ============================================================================

/// 작업 크기 분류
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskSize {
    /// <10 lines - 바로 진행
    QuickFix,
    /// <50 lines - 선택적 PDCA
    MinorChange,
    /// <200 lines - 설계 문서 권장
    Feature,
    /// 200+ lines - 설계 문서 필수
    MajorFeature,
}

impl TaskSize {
    pub fn name(&self) -> &'static str {
        match self {
            TaskSize::QuickFix => "quick_fix",
            TaskSize::MinorChange => "minor_change",
            TaskSize::Feature => "feature",
            TaskSize::MajorFeature => "major_feature",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            TaskSize::QuickFix => "빠른 수정 (<10줄)",
            TaskSize::MinorChange => "사소한 변경 (<50줄)",
            TaskSize::Feature => "기능 (<200줄)",
            TaskSize::MajorFeature => "주요 기능 (200+줄)",
        }
    }
}

/// PDCA 레벨
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdcaLevel {
    /// PDCA 불필요
    None,
    /// 선택적 PDCA
    Light,
    /// PDCA 권장
    Recommended,
    /// PDCA 필수
    Required,
}

impl PdcaLevel {
    pub fn name(&self) -> &'static str {
        match self {
            PdcaLevel::None => "none",
            PdcaLevel::Light => "light",
            PdcaLevel::Recommended => "recommended",
            PdcaLevel::Required => "required",
        }
    }

    pub fn guidance(&self, line_count: usize) -> String {
        match self {
            PdcaLevel::None => String::new(),
            PdcaLevel::Light => format!("사소한 변경 ({}줄). PDCA 선택적.", line_count),
            PdcaLevel::Recommended => format!("기능 ({}줄). 설계 문서 권장.", line_count),
            PdcaLevel::Required => format!("주요 기능 ({}줄). 설계 문서 필수 권장.", line_count),
        }
    }
}

/// 라인 수 기반 작업 크기 분류
pub fn classify_task_by_lines(content: &str) -> TaskSize {
    let line_count = content.lines().count();

    if line_count < 10 {
        TaskSize::QuickFix
    } else if line_count < 50 {
        TaskSize::MinorChange
    } else if line_count < 200 {
        TaskSize::Feature
    } else {
        TaskSize::MajorFeature
    }
}

/// 작업 크기에서 PDCA 레벨 가져오기
pub fn get_pdca_level(task_size: &TaskSize) -> PdcaLevel {
    match task_size {
        TaskSize::QuickFix => PdcaLevel::None,
        TaskSize::MinorChange => PdcaLevel::Light,
        TaskSize::Feature => PdcaLevel::Recommended,
        TaskSize::MajorFeature => PdcaLevel::Required,
    }
}

// ============================================================================
// 언어 티어 시스템 (3단계)
// ============================================================================

/// 언어 티어 분류 (AI 친화도 기준)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LanguageTier {
    /// py, ts, js - AI-Native Essential
    Tier1,
    /// go, rs, dart, svelte - Mainstream
    Tier2,
    /// java, swift, c/cpp - Domain Specific
    Tier3,
    /// php, rb, cs - Legacy/Niche
    Tier4,
    /// mojo, zig, v - Experimental
    Experimental,
    /// 알 수 없음
    Unknown,
}

impl LanguageTier {
    pub fn name(&self) -> &'static str {
        match self {
            LanguageTier::Tier1 => "tier1",
            LanguageTier::Tier2 => "tier2",
            LanguageTier::Tier3 => "tier3",
            LanguageTier::Tier4 => "tier4",
            LanguageTier::Experimental => "experimental",
            LanguageTier::Unknown => "unknown",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            LanguageTier::Tier1 => "AI 네이티브 필수",
            LanguageTier::Tier2 => "주류 권장",
            LanguageTier::Tier3 => "도메인 특화",
            LanguageTier::Tier4 => "레거시/니치",
            LanguageTier::Experimental => "실험적",
            LanguageTier::Unknown => "알 수 없음",
        }
    }

    pub fn pdca_guidance(&self) -> &'static str {
        match self {
            LanguageTier::Tier1 => "티어 1 (AI 네이티브): 완전한 PDCA 지원. 바이브 코딩 최적화.",
            LanguageTier::Tier2 => "티어 2 (주류): 우수한 PDCA 지원. 대부분 기능 사용 가능.",
            LanguageTier::Tier3 => "티어 3 (도메인): 기본 PDCA 지원. 일부 제한 가능.",
            LanguageTier::Tier4 => "티어 4 (레거시): 제한된 PDCA 지원. 마이그레이션 고려.",
            LanguageTier::Experimental => "실험적: PDCA 지원 가변적. 주의해서 사용.",
            LanguageTier::Unknown => "",
        }
    }

    /// TDD 가이드라인 (Tier별 차등 적용)
    pub fn tdd_guideline(&self) -> TddGuideline {
        match self {
            LanguageTier::Tier1 => TddGuideline {
                level: TddLevel::Full,
                test_first: true,
                coverage_target: 80,
                recommended_frameworks: vec!["pytest", "vitest", "jest"],
                ai_assist_level: "최적화",
                notes: "AI 코드 생성 최적화. 테스트 우선 개발 권장.",
            },
            LanguageTier::Tier2 => TddGuideline {
                level: TddLevel::Full,
                test_first: true,
                coverage_target: 70,
                recommended_frameworks: vec!["go test", "cargo test", "flutter_test"],
                ai_assist_level: "우수",
                notes: "대부분의 TDD 기능 지원. 타입 시스템 활용 권장.",
            },
            LanguageTier::Tier3 => TddGuideline {
                level: TddLevel::Standard,
                test_first: false,
                coverage_target: 60,
                recommended_frameworks: vec!["JUnit", "XCTest", "Google Test"],
                ai_assist_level: "보통",
                notes: "표준 TDD 지원. 복잡한 셋업 필요할 수 있음.",
            },
            LanguageTier::Tier4 => TddGuideline {
                level: TddLevel::Basic,
                test_first: false,
                coverage_target: 50,
                recommended_frameworks: vec!["PHPUnit", "RSpec", "xUnit"],
                ai_assist_level: "제한적",
                notes: "기본 TDD 지원. 수동 검증 병행 권장.",
            },
            LanguageTier::Experimental => TddGuideline {
                level: TddLevel::Minimal,
                test_first: false,
                coverage_target: 40,
                recommended_frameworks: vec!["언어별 내장 테스트"],
                ai_assist_level: "실험적",
                notes: "TDD 지원 가변적. 문서화 중심 개발 권장.",
            },
            LanguageTier::Unknown => TddGuideline {
                level: TddLevel::Minimal,
                test_first: false,
                coverage_target: 0,
                recommended_frameworks: vec![],
                ai_assist_level: "미지원",
                notes: "알 수 없는 언어. 수동 테스트 권장.",
            },
        }
    }
}

// ============================================================================
// TDD 가이드라인 시스템 (3.3단계)
// ============================================================================

/// TDD 레벨
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TddLevel {
    /// 전체 TDD 지원 (테스트 우선, 높은 커버리지)
    Full,
    /// 표준 TDD 지원 (일반적인 테스트)
    Standard,
    /// 기본 TDD 지원 (필수 테스트만)
    Basic,
    /// 최소 TDD 지원 (선택적)
    Minimal,
}

impl TddLevel {
    pub fn name(&self) -> &'static str {
        match self {
            TddLevel::Full => "full",
            TddLevel::Standard => "standard",
            TddLevel::Basic => "basic",
            TddLevel::Minimal => "minimal",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            TddLevel::Full => "전체 TDD (테스트 우선, 80%+ 커버리지)",
            TddLevel::Standard => "표준 TDD (일반 테스트, 60-70% 커버리지)",
            TddLevel::Basic => "기본 TDD (필수 테스트, 50% 커버리지)",
            TddLevel::Minimal => "최소 TDD (선택적 테스트)",
        }
    }
}

/// TDD 가이드라인
#[derive(Debug, Clone)]
pub struct TddGuideline {
    /// TDD 레벨
    pub level: TddLevel,
    /// 테스트 우선 개발 여부
    pub test_first: bool,
    /// 권장 커버리지 목표 (%)
    pub coverage_target: u8,
    /// 권장 테스트 프레임워크
    pub recommended_frameworks: Vec<&'static str>,
    /// AI 지원 수준
    pub ai_assist_level: &'static str,
    /// 추가 참고사항
    pub notes: &'static str,
}

impl TddGuideline {
    /// 마크다운 형식 출력
    pub fn to_markdown(&self) -> String {
        let frameworks = self.recommended_frameworks.join(", ");
        format!(
            r#"### TDD 가이드라인

| 항목 | 값 |
|------|-----|
| TDD 레벨 | {} |
| 테스트 우선 | {} |
| 커버리지 목표 | {}% |
| 권장 프레임워크 | {} |
| AI 지원 수준 | {} |

> 💡 **참고**: {}
"#,
            self.level.description(),
            if self.test_first {
                "✅ 권장"
            } else {
                "선택적"
            },
            self.coverage_target,
            if frameworks.is_empty() {
                "N/A"
            } else {
                &frameworks
            },
            self.ai_assist_level,
            self.notes
        )
    }

    /// tasks.md용 체크리스트 생성
    pub fn to_checklist(&self) -> String {
        let mut checklist = String::new();

        match self.level {
            TddLevel::Full => {
                checklist.push_str("- [ ] 실패하는 테스트 먼저 작성 (Red)\n");
                checklist.push_str("- [ ] 최소 코드로 테스트 통과 (Green)\n");
                checklist.push_str("- [ ] 리팩토링 (Refactor)\n");
                checklist.push_str(&format!(
                    "- [ ] 커버리지 {}% 이상 달성\n",
                    self.coverage_target
                ));
                checklist.push_str("- [ ] 엣지 케이스 테스트 추가\n");
                checklist.push_str("- [ ] 통합 테스트 작성\n");
            }
            TddLevel::Standard => {
                checklist.push_str("- [ ] 단위 테스트 작성\n");
                checklist.push_str("- [ ] 주요 기능 테스트\n");
                checklist.push_str(&format!(
                    "- [ ] 커버리지 {}% 이상 달성\n",
                    self.coverage_target
                ));
                checklist.push_str("- [ ] 에러 케이스 테스트\n");
            }
            TddLevel::Basic => {
                checklist.push_str("- [ ] 핵심 기능 테스트 작성\n");
                checklist.push_str("- [ ] 정상 케이스 검증\n");
                checklist.push_str("- [ ] 주요 에러 처리 확인\n");
            }
            TddLevel::Minimal => {
                checklist.push_str("- [ ] 수동 테스트 시나리오 문서화\n");
                checklist.push_str("- [ ] 기본 동작 확인\n");
            }
        }

        checklist
    }
}

/// 프로젝트의 주요 언어 티어 감지
pub fn detect_project_tier(scan_path: &str) -> LanguageTier {
    use std::collections::HashMap;

    let path = std::path::Path::new(scan_path);
    if !path.exists() {
        return LanguageTier::Unknown;
    }

    let mut tier_counts: HashMap<LanguageTier, usize> = HashMap::new();
    count_tiers_recursive(path, &mut tier_counts);

    // 가장 많은 파일이 있는 티어 반환
    tier_counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(tier, _)| tier)
        .unwrap_or(LanguageTier::Unknown)
}

/// 디렉토리 재귀 탐색하며 티어별 파일 수 카운트
fn count_tiers_recursive(
    dir: &std::path::Path,
    counts: &mut std::collections::HashMap<LanguageTier, usize>,
) {
    let exclude_patterns = [
        "node_modules",
        ".git",
        "target",
        "dist",
        "build",
        "__pycache__",
    ];

    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        let path_str = path.to_string_lossy();

        if exclude_patterns.iter().any(|p| path_str.contains(p)) {
            continue;
        }

        if path.is_dir() {
            count_tiers_recursive(&path, counts);
        } else if path.is_file() {
            let tier = get_language_tier(path.to_str().unwrap_or(""));
            if tier != LanguageTier::Unknown {
                *counts.entry(tier).or_insert(0) += 1;
            }
        }
    }
}

/// Tier 1 확장자 (AI-Native Essential)
const TIER1_EXTENSIONS: &[&str] = &[
    "py", "pyx", "pyi", // Python
    "ts", "tsx", "mts", "cts", // TypeScript
    "js", "jsx", "mjs", "cjs", // JavaScript
];

/// Tier 2 확장자 (Mainstream)
const TIER2_EXTENSIONS: &[&str] = &[
    "go",   // Go
    "rs",   // Rust
    "dart", // Dart
    "astro", "vue", "svelte", // Modern Frontend
    "mdx",    // MDX
];

/// Tier 3 확장자 (Domain Specific)
const TIER3_EXTENSIONS: &[&str] = &[
    "java", "kt", "kts",   // JVM
    "swift", // Apple
    "c", "cpp", "cc", "h", "hpp", // C/C++
    "sh", "bash", "zsh", // Shell
];

/// Tier 4 확장자 (Legacy/Niche)
const TIER4_EXTENSIONS: &[&str] = &[
    "php", // PHP
    "rb", "erb",   // Ruby
    "cs",    // C#
    "scala", // Scala
    "ex", "exs", // Elixir
];

/// Experimental 확장자
const EXPERIMENTAL_EXTENSIONS: &[&str] = &[
    "mojo", // Mojo
    "zig",  // Zig
    "v",    // V
];

/// 파일 경로에서 언어 티어 가져오기
pub fn get_language_tier(file_path: &str) -> LanguageTier {
    let path = Path::new(file_path);
    let ext = match path.extension().and_then(|e| e.to_str()) {
        Some(e) => e.to_lowercase(),
        None => return LanguageTier::Unknown,
    };

    let ext_str = ext.as_str();

    if TIER1_EXTENSIONS.contains(&ext_str) {
        LanguageTier::Tier1
    } else if TIER2_EXTENSIONS.contains(&ext_str) {
        LanguageTier::Tier2
    } else if TIER3_EXTENSIONS.contains(&ext_str) {
        LanguageTier::Tier3
    } else if TIER4_EXTENSIONS.contains(&ext_str) {
        LanguageTier::Tier4
    } else if EXPERIMENTAL_EXTENSIONS.contains(&ext_str) {
        LanguageTier::Experimental
    } else {
        LanguageTier::Unknown
    }
}

/// 코드 파일인지 확인
pub fn is_code_file(file_path: &str) -> bool {
    !matches!(get_language_tier(file_path), LanguageTier::Unknown)
}
use std::process::Command;

/// everything-claude-code 저장소 URL
const ECC_REPO_URL: &str = "https://github.com/anthropics/claude-code-sdk-python";
const ECC_COMMUNITY_REPO_URL: &str = "https://github.com/affaan-m/everything-claude-code";

/// GIDO 소스 디렉토리 찾기 (자동 탐색 + 설치)
pub fn find_gido_source() -> Result<PathBuf, Box<dyn std::error::Error>> {
    // 1. 환경 변수 확인
    if let Ok(path) = env::var("GIDO_HOME") {
        let p = PathBuf::from(path);
        if has_ecc_structure(&p) {
            return Ok(p);
        }
    }

    // 2. 실행 파일 위치 기준
    if let Ok(exe_path) = env::current_exe() {
        if let Some(parent) = exe_path.parent() {
            // 개발 환경: target/debug -> 프로젝트/.gido
            if let Some(project_root) = parent.parent().and_then(|p| p.parent()) {
                let dev_path = project_root.join(".gido");
                if has_ecc_structure(&dev_path) {
                    return Ok(dev_path);
                }
                let gido_path = project_root.join(".gido");
                if has_ecc_structure(&gido_path) {
                    return Ok(gido_path);
                }
            }
        }
    }

    // 3. 글로벌 설치 (~/.gido)
    let home_gido = dirs_home().join(".gido");
    if has_ecc_structure(&home_gido) {
        return Ok(home_gido);
    }

    // 4. 현재 디렉토리 상위에서 찾기
    let mut current = env::current_dir()?;
    for _ in 0..5 {
        // .gido (개발 환경)
        let dev_path = current.join(".gido");
        if has_ecc_structure(&dev_path) {
            return Ok(dev_path);
        }
        // .gido (사용자 프로젝트)
        let gido_path = current.join(".gido");
        if has_ecc_structure(&gido_path) {
            return Ok(gido_path);
        }
        if !current.pop() {
            break;
        }
    }

    // 5. 기존 everything-claude-code 설치 탐색
    if let Some(ecc_path) = find_existing_ecc() {
        return Ok(ecc_path);
    }

    // 6. 자동 설치 시도
    install_ecc_to_global()
}

/// everything-claude-code 구조가 있는지 확인
fn has_ecc_structure(path: &Path) -> bool {
    // sub-modules/workflow/everything-claude-code 구조
    if path
        .join("sub-modules")
        .join("workflow")
        .join("everything-claude-code")
        .exists()
    {
        return true;
    }
    // 직접 everything-claude-code 디렉토리
    if path.join("everything-claude-code").exists() {
        return true;
    }
    // agents와 commands가 있는 ECC 구조
    if path.join("agents").exists() && path.join("commands").exists() {
        return true;
    }
    false
}

fn required_parent<'a>(
    path: &'a Path,
    label: &str,
) -> Result<&'a Path, Box<dyn std::error::Error>> {
    match path.parent() {
        Some(parent) => Ok(parent),
        None => Err(format!("{} has no parent: {}", label, path.display()).into()),
    }
}

/// 기존 everything-claude-code 설치 탐색
fn find_existing_ecc() -> Option<PathBuf> {
    // 탐색할 위치들
    let search_paths = vec![
        // 글로벌 설치 위치들
        dirs_home().join(".claude").join("everything-claude-code"),
        dirs_home()
            .join(".config")
            .join("claude-code")
            .join("everything-claude-code"),
        dirs_home().join("everything-claude-code"),
        // 개발 도구 위치
        dirs_home().join("dev").join("everything-claude-code"),
        dirs_home().join("projects").join("everything-claude-code"),
        dirs_home().join("src").join("everything-claude-code"),
        // XDG 위치
        env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| dirs_home().join(".local").join("share"))
            .join("claude-code")
            .join("everything-claude-code"),
    ];

    for path in search_paths {
        if path.exists() && (path.join("agents").exists() || path.join("commands").exists()) {
            // 발견하면 wrapper 디렉토리 생성
            let wrapper = dirs_home().join(".gido");
            let ecc_dest = wrapper
                .join("sub-modules")
                .join("workflow")
                .join("everything-claude-code");

            if !ecc_dest.exists() {
                let Ok(ecc_parent) = required_parent(&ecc_dest, "ECC path") else {
                    continue;
                };
                if fs::create_dir_all(ecc_parent).is_err() {
                    continue;
                }
                // 심볼릭 링크 생성
                #[cfg(unix)]
                {
                    if std::os::unix::fs::symlink(&path, &ecc_dest).is_ok() {
                        eprintln!("  ✓ 기존 ECC 발견: {}", path.display());
                        eprintln!("  ✓ 링크 생성: {}", ecc_dest.display());
                        return Some(wrapper);
                    }
                }
                #[cfg(windows)]
                {
                    // Windows에서는 junction 사용
                    if std::os::windows::fs::symlink_dir(&path, &ecc_dest).is_ok() {
                        eprintln!("  ✓ 기존 ECC 발견: {}", path.display());
                        eprintln!("  ✓ 링크 생성: {}", ecc_dest.display());
                        return Some(wrapper);
                    }
                }
            }
            return Some(wrapper);
        }
    }
    None
}

/// 글로벌 위치에 everything-claude-code 설치
fn install_ecc_to_global() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let home_gido = dirs_home().join(".gido");
    let ecc_path = home_gido
        .join("sub-modules")
        .join("workflow")
        .join("everything-claude-code");

    eprintln!("\n  ⚠ GIDO 소스를 찾을 수 없습니다.");
    eprintln!("  ↓ everything-claude-code 자동 설치 중...\n");

    // 디렉토리 생성
    fs::create_dir_all(required_parent(&ecc_path, "ECC path")?)?;

    // Git clone 시도 (커뮤니티 저장소 먼저)
    let clone_result = Command::new("git")
        .args([
            "clone",
            "--depth",
            "1",
            ECC_COMMUNITY_REPO_URL,
            &ecc_path.to_string_lossy(),
        ])
        .output();

    match clone_result {
        Ok(output) if output.status.success() => {
            eprintln!("  ✓ everything-claude-code 설치 완료");
            eprintln!("  → {}\n", ecc_path.display());

            // GIDO_HOME 환경변수 설정 안내
            print_gido_home_setup(&home_gido);

            Ok(home_gido)
        }
        _ => {
            // 실패 시 정리
            let _ = fs::remove_dir_all(&ecc_path);
            Err(format!(
                "everything-claude-code 설치 실패.\n\
                 수동 설치:\n\
                   git clone {} ~/.gido/sub-modules/workflow/everything-claude-code\n\
                 또는 GIDO_HOME 환경변수를 설정해주세요.",
                ECC_COMMUNITY_REPO_URL
            )
            .into())
        }
    }
}

/// GIDO_HOME 환경변수 설정 안내 출력
fn print_gido_home_setup(gido_home: &Path) {
    let shell = env::var("SHELL").unwrap_or_default();
    let rc_file = if shell.contains("zsh") {
        "~/.zshrc"
    } else {
        "~/.bashrc"
    };

    eprintln!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    eprintln!("💡 GIDO_HOME 환경변수를 설정하면 더 빠르게 실행됩니다:\n");
    eprintln!(
        "  echo 'export GIDO_HOME=\"{}\"' >> {}",
        gido_home.display(),
        rc_file
    );
    eprintln!("  source {}", rc_file);
    eprintln!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
}

/// GIDO 내장 코어 모듈 소스 디렉토리 찾기
/// 우선순위: 실행파일 옆 > GIDO 프로젝트 내 marketplace > ~/.gido
pub fn find_gido_core_source() -> Result<PathBuf, Box<dyn std::error::Error>> {
    // 1. 실행 파일 위치 기준
    if let Ok(exe_path) = env::current_exe() {
        if let Some(parent) = exe_path.parent() {
            // 배포 환경: 실행파일 옆 plugins/gido
            let gido_path = parent.join("plugins").join("gido");
            if gido_path.join("commands").exists() {
                return Ok(gido_path);
            }

            // 개발 환경: GIDO/target/release -> GIDO/marketplace/plugins/gido
            if let Some(gido_project) = parent.parent().and_then(|p| p.parent()) {
                // 개발 소스: marketplace/plugins/gido (빌드 시 임베드되는 원본)
                let dev_source = gido_project
                    .join("marketplace")
                    .join("plugins")
                    .join("gido");
                if dev_source.join("commands").exists() {
                    return Ok(dev_source);
                }
            }
        }
    }

    // 2. ~/.gido/plugins/gido (글로벌 설치)
    let home_gido = dirs_home().join(".gido").join("plugins").join("gido");
    if home_gido.join("commands").exists() {
        return Ok(home_gido);
    }

    // 3. 현재 디렉토리에서 찾기
    let mut current = env::current_dir()?;
    for _ in 0..5 {
        // 개발 소스: marketplace/plugins/gido
        let dev_source = current.join("marketplace").join("plugins").join("gido");
        if dev_source.join("commands").exists() {
            return Ok(dev_source);
        }

        if !current.pop() {
            break;
        }
    }

    Err(
        "GIDO 플러그인을 찾을 수 없습니다. (marketplace/plugins/gido 또는 ~/.gido/plugins/gido)"
            .into(),
    )
}

/// 홈 디렉토리 가져오기
pub fn dirs_home() -> PathBuf {
    env::var("HOME")
        .or_else(|_| env::var("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

/// 디렉토리 병합 복사 (새 파일만 추가, 기존 파일 유지)
/// 템플릿 업데이트 시 사용자 수정 파일 보존
pub fn merge_dir_recursive(src: &Path, dst: &Path) -> Result<usize, Box<dyn std::error::Error>> {
    if !dst.exists() {
        fs::create_dir_all(dst)?;
    }

    let mut count = 0;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        // .git 디렉토리 건너뛰기
        if src_path.file_name().map(|n| n == ".git").unwrap_or(false) {
            continue;
        }

        if src_path.is_dir() {
            count += merge_dir_recursive(&src_path, &dst_path)?;
        } else if !dst_path.exists() {
            // 새 파일만 복사 (기존 파일은 유지)
            fs::copy(&src_path, &dst_path)?;
            count += 1;
        }
    }

    Ok(count)
}

/// 디렉토리 재귀 복사
pub fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if !dst.exists() {
        fs::create_dir_all(dst)?;
    }

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        // .git 디렉토리 건너뛰기
        if src_path.file_name().map(|n| n == ".git").unwrap_or(false) {
            continue;
        }

        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }

    Ok(())
}

// ============================================================================
// PATH 환경변수 설정
// ============================================================================

/// 셸 타입
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShellType {
    Bash,
    Zsh,
    Fish,
    PowerShell,
    Cmd,
    Unknown,
}

impl ShellType {
    pub fn name(&self) -> &'static str {
        match self {
            ShellType::Bash => "bash",
            ShellType::Zsh => "zsh",
            ShellType::Fish => "fish",
            ShellType::PowerShell => "PowerShell",
            ShellType::Cmd => "cmd",
            ShellType::Unknown => "unknown",
        }
    }
}

/// 현재 셸 감지
pub fn detect_shell() -> ShellType {
    // Windows
    #[cfg(windows)]
    {
        // PowerShell 우선 확인
        if env::var("PSModulePath").is_ok() {
            return ShellType::PowerShell;
        }
        // cmd.exe
        if env::var("COMSPEC").is_ok() {
            return ShellType::Cmd;
        }
        return ShellType::PowerShell; // 기본값
    }

    // Unix (Linux, macOS)
    #[cfg(unix)]
    {
        // $SHELL 환경변수 확인
        if let Ok(shell) = env::var("SHELL") {
            if shell.contains("zsh") {
                return ShellType::Zsh;
            }
            if shell.contains("bash") {
                return ShellType::Bash;
            }
            if shell.contains("fish") {
                return ShellType::Fish;
            }
        }

        // macOS는 zsh가 기본
        #[cfg(target_os = "macos")]
        return ShellType::Zsh;

        // Linux는 bash가 기본
        #[cfg(not(target_os = "macos"))]
        return ShellType::Bash;
    }
}

/// 셸 설정 파일 경로 반환
pub fn get_shell_config_path(shell: ShellType) -> Option<PathBuf> {
    let home = dirs_home();

    match shell {
        ShellType::Bash => {
            // macOS는 .bash_profile, Linux는 .bashrc
            #[cfg(target_os = "macos")]
            {
                let bash_profile = home.join(".bash_profile");
                if bash_profile.exists() {
                    return Some(bash_profile);
                }
            }
            Some(home.join(".bashrc"))
        }
        ShellType::Zsh => Some(home.join(".zshrc")),
        ShellType::Fish => Some(home.join(".config").join("fish").join("config.fish")),
        ShellType::PowerShell => {
            // PowerShell 프로필 경로
            #[cfg(windows)]
            {
                if let Ok(docs) = env::var("USERPROFILE") {
                    let ps_dir = PathBuf::from(&docs)
                        .join("Documents")
                        .join("WindowsPowerShell");
                    return Some(ps_dir.join("Microsoft.PowerShell_profile.ps1"));
                }
            }
            None
        }
        ShellType::Cmd => None, // cmd는 파일 기반 설정 없음
        ShellType::Unknown => None,
    }
}

/// PATH 설정 라인 생성
pub fn get_path_line(shell: ShellType, bin_path: &str) -> String {
    match shell {
        ShellType::Bash | ShellType::Zsh => {
            format!("export PATH=\"{}:$PATH\"", bin_path)
        }
        ShellType::Fish => {
            format!("set -gx PATH {} $PATH", bin_path)
        }
        ShellType::PowerShell => {
            format!("$env:PATH = \"{};$env:PATH\"", bin_path.replace('/', "\\"))
        }
        _ => String::new(),
    }
}

/// GIDO marker 주석
fn get_gido_marker(shell: ShellType) -> &'static str {
    match shell {
        ShellType::Fish => "# Added by GIDO",
        _ => "# Added by GIDO",
    }
}

/// PATH가 이미 설정되어 있는지 확인
pub fn is_path_configured(config_path: &Path, bin_path: &str) -> bool {
    if let Ok(content) = fs::read_to_string(config_path) {
        // bin_path가 포함되어 있거나 GIDO 마커가 있는지 확인
        content.contains(bin_path) || content.contains("Added by GIDO")
    } else {
        false
    }
}

/// PATH 설정 결과
#[derive(Debug)]
pub struct PathSetupResult {
    pub success: bool,
    pub shell: ShellType,
    pub config_path: Option<PathBuf>,
    pub message: String,
    pub needs_reload: bool,
}

/// PATH 자동 설정
pub fn setup_path_auto() -> PathSetupResult {
    let shell = detect_shell();
    let home = dirs_home();
    let bin_path = home.join(".gido").join("bin");
    let bin_path_str = bin_path.to_string_lossy().to_string();

    // bin 디렉토리 생성
    if !bin_path.exists() {
        if let Err(e) = fs::create_dir_all(&bin_path) {
            return PathSetupResult {
                success: false,
                shell,
                config_path: None,
                message: format!("bin 디렉토리 생성 실패: {}", e),
                needs_reload: false,
            };
        }
    }

    // Windows cmd는 수동 설정 안내
    if shell == ShellType::Cmd {
        return PathSetupResult {
            success: false,
            shell,
            config_path: None,
            message: "Windows cmd.exe는 수동 설정이 필요합니다.\n\
                     시스템 환경변수에서 PATH에 다음을 추가하세요:\n\
                     %USERPROFILE%\\.gido\\bin"
                .to_string(),
            needs_reload: false,
        };
    }

    let config_path = match get_shell_config_path(shell) {
        Some(p) => p,
        None => {
            return PathSetupResult {
                success: false,
                shell,
                config_path: None,
                message: format!("{} 셸의 설정 파일을 찾을 수 없습니다.", shell.name()),
                needs_reload: false,
            };
        }
    };

    // 이미 설정되어 있는지 확인
    if is_path_configured(&config_path, &bin_path_str) {
        return PathSetupResult {
            success: true,
            shell,
            config_path: Some(config_path),
            message: "PATH가 이미 설정되어 있습니다.".to_string(),
            needs_reload: false,
        };
    }

    // 설정 파일 디렉토리 생성 (fish의 경우)
    if let Some(parent) = config_path.parent() {
        if !parent.exists() {
            if let Err(e) = fs::create_dir_all(parent) {
                return PathSetupResult {
                    success: false,
                    shell,
                    config_path: Some(config_path),
                    message: format!("설정 디렉토리 생성 실패: {}", e),
                    needs_reload: false,
                };
            }
        }
    }

    // PATH 라인 생성
    let path_line = get_path_line(shell, &bin_path_str);
    let marker = get_gido_marker(shell);

    // 설정 파일에 추가
    let entry = format!("\n{}\n{}\n", marker, path_line);

    let result = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&config_path)
        .and_then(|mut file| file.write_all(entry.as_bytes()));

    match result {
        Ok(_) => PathSetupResult {
            success: true,
            shell,
            config_path: Some(config_path.clone()),
            message: format!("PATH 설정이 {} 에 추가되었습니다.", config_path.display()),
            needs_reload: true,
        },
        Err(e) => PathSetupResult {
            success: false,
            shell,
            config_path: Some(config_path),
            message: format!("설정 파일 쓰기 실패: {}", e),
            needs_reload: false,
        },
    }
}

/// 셸 재시작 명령어 안내
pub fn get_reload_instruction(shell: ShellType, config_path: &Path) -> String {
    match shell {
        ShellType::Bash => format!("source {} 또는 터미널 재시작", config_path.display()),
        ShellType::Zsh => format!("source {} 또는 터미널 재시작", config_path.display()),
        ShellType::Fish => format!("source {} 또는 터미널 재시작", config_path.display()),
        ShellType::PowerShell => format!(". {} 또는 터미널 재시작", config_path.display()),
        _ => "터미널을 재시작하세요".to_string(),
    }
}

/// PATH 수동 설정 안내 출력
pub fn print_manual_path_instructions() {
    let home = dirs_home();
    let bin_path = home.join(".gido").join("bin");

    println!("\n📌 PATH 수동 설정 방법:\n");

    println!("  {} (bash):", "Linux".cyan());
    println!(
        "    echo 'export PATH=\"{}:$PATH\"' >> ~/.bashrc",
        bin_path.display()
    );
    println!("    source ~/.bashrc\n");

    println!("  {} (zsh):", "macOS".cyan());
    println!(
        "    echo 'export PATH=\"{}:$PATH\"' >> ~/.zshrc",
        bin_path.display()
    );
    println!("    source ~/.zshrc\n");

    println!("  {} (fish):", "Fish".cyan());
    println!(
        "    echo 'set -gx PATH {} $PATH' >> ~/.config/fish/config.fish",
        bin_path.display()
    );
    println!("    source ~/.config/fish/config.fish\n");

    println!("  {} (PowerShell):", "Windows".cyan());
    println!(
        "    Add-Content $PROFILE '$env:PATH = \"{}\\bin;$env:PATH\"'",
        home.display().to_string().replace('/', "\\")
    );
    println!("    . $PROFILE\n");

    println!("  {} (cmd.exe):", "Windows".cyan());
    println!("    시스템 환경변수 PATH에 추가: %USERPROFILE%\\.gido\\bin\n");
}

/// gido 실행 파일을 bin 디렉토리에 복사/링크
pub fn install_gido_binary() -> Result<(), Box<dyn std::error::Error>> {
    let home = dirs_home();
    let bin_dir = home.join(".gido").join("bin");

    // bin 디렉토리 생성
    fs::create_dir_all(&bin_dir)?;

    // 현재 실행 파일 경로
    let current_exe = env::current_exe()?;

    // 대상 경로
    #[cfg(windows)]
    let target_path = bin_dir.join("gido.exe");
    #[cfg(not(windows))]
    let target_path = bin_dir.join("gido");

    // 이미 같은 파일이면 스킵
    if target_path.exists() {
        if let (Ok(src_meta), Ok(dst_meta)) =
            (fs::metadata(&current_exe), fs::metadata(&target_path))
        {
            if src_meta.len() == dst_meta.len() {
                return Ok(()); // 이미 설치됨
            }
        }
    }

    // 복사
    fs::copy(&current_exe, &target_path)?;

    // Unix: 실행 권한 부여
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&target_path)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&target_path, perms)?;
    }

    Ok(())
}

// colored 트레잇 (utils에서 사용)
trait ColoredStr {
    fn cyan(&self) -> String;
}

impl ColoredStr for &str {
    fn cyan(&self) -> String {
        format!("\x1b[36m{}\x1b[0m", self)
    }
}

// ============================================================================
// 폐지 경고 (2.3단계)
// ============================================================================

/// 레거시 명령어에 대한 폐지 경고 출력
pub fn warn_deprecated(legacy_cmd: &str, new_cmd: &str) {
    use colored::Colorize;
    eprintln!(
        "\n{} '{}' 명령어는 곧 삭제될 예정입니다.",
        "⚠".yellow(),
        legacy_cmd.bold()
    );
    eprintln!(
        "  {} 새로운 명령어를 사용해주세요: {}",
        "ℹ".blue(),
        new_cmd.bold().green()
    );
    eprintln!();
}

/// 폐지 경고 표시 여부 확인 (help/version 제외)
pub fn should_show_deprecation() -> bool {
    // help/version 서브커맨드는 폐지 경고 건너뜀
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        let cmd = &args[1];
        !matches!(
            cmd.as_str(),
            "help" | "--help" | "-h" | "version" | "--version" | "-V"
        )
    } else {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_parent_returns_parent_component() {
        let path = Path::new("/tmp/.gido/sub-modules/workflow/everything-claude-code");

        let parent = required_parent(path, "ECC path").expect("path should have parent");

        assert_eq!(parent, Path::new("/tmp/.gido/sub-modules/workflow"));
    }

    #[test]
    fn required_parent_errors_when_path_has_no_parent() {
        let err = required_parent(Path::new("/"), "ECC path")
            .expect_err("root path should not have parent");

        assert!(err.to_string().contains("ECC path has no parent"));
    }
}
