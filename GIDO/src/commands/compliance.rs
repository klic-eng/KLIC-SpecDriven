//! 한국 AI 기본법 준수 검사 명령어
//!
//! 2026-01-22 시행 한국 AI 기본법 준수 여부를 검사합니다.

use clap::Subcommand;
use colored::Colorize;
use dialoguer::{Input, Select, MultiSelect, theme::ColorfulTheme};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::fs;
use std::collections::HashSet;
use chrono::Local;

use crate::compliance::{
    pii_filter, beginner, deepfake,
    pii_filter::{check_pii, PiiSeverity},
    deepfake::beginner_deepfake_check,
    beginner::{quick_beginner_check, BeginnerQuestions, office_worker_checklist, creator_checklist},
};

#[derive(Subcommand, Clone)]
pub enum ComplianceAction {
    /// 전체 준법성 검사
    Check {
        /// 검사할 파일 경로
        #[arg(default_value = "-")]
        file: String,
    },
    /// 개인정보(PII) 포함 여부 검사
    Pii {
        /// 검사할 파일 경로
        #[arg(default_value = "-")]
        file: String,
    },
    /// 딥페이크 위험도 평가
    Deepfake,
    /// 초보자용 대화형 안전 체크 (5가지 질문)
    Beginner,
    /// 직장인 체크리스트 출력
    Office,
    /// 크리에이터 체크리스트 출력
    Creator,
    /// 디렉토리 재귀 스캔 (.gitignore 존중)
    Scan {
        /// 스캔할 경로 (기본: 현재 디렉토리)
        #[arg(default_value = ".")]
        path: String,
        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 프로젝트 전체 스캔 (.gido 설정 기반)
    Project {
        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// AI 위험평가 보고서 생성 (고영향 AI용)
    Report {
        /// 프로젝트/시스템 이름
        #[arg(short, long)]
        name: Option<String>,
        /// 출력 디렉토리 (기본: compliance-reports/{name}/)
        #[arg(short, long)]
        output: Option<String>,
    },
}

pub fn handle_compliance(action: ComplianceAction) -> Result<(), String> {
    match action {
        ComplianceAction::Check { file } => handle_check(&file),
        ComplianceAction::Pii { file } => handle_pii_check(&file),
        ComplianceAction::Deepfake => handle_deepfake_check(),
        ComplianceAction::Beginner => handle_beginner_check(),
        ComplianceAction::Office => handle_office_checklist(),
        ComplianceAction::Creator => handle_creator_checklist(),
        ComplianceAction::Scan { path, verbose } => handle_scan(&path, verbose),
        ComplianceAction::Project { verbose } => handle_project(verbose),
        ComplianceAction::Report { name, output } => handle_report(name, output),
    }
}

fn read_input(file: &str) -> Result<String, String> {
    if file == "-" {
        println!("{}", "검사할 텍스트를 입력하세요 (Ctrl+D로 종료):".cyan());
        let mut content = String::new();
        io::stdin().read_line(&mut content)
            .map_err(|e| format!("입력 읽기 실패: {}", e))?;
        Ok(content)
    } else {
        std::fs::read_to_string(file)
            .map_err(|e| format!("파일 읽기 실패: {}", e))
    }
}

fn handle_check(file: &str) -> Result<(), String> {
    let content = read_input(file)?;

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       AI 기본법 준수 검사 결과".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    // PII 검사
    let pii_result = check_pii(&content);
    println!("\n{}", "[ 개인정보(PII) 검사 ]".yellow().bold());
    if pii_result.has_pii {
        println!("  {} 개인정보가 감지되었습니다!", "".red());
        for item in &pii_result.detected_items {
            println!("    - {}: {}",
                item.pii_type.beginner_explanation(),
                item.masked_preview);
        }
    } else {
        println!("  {} 개인정보가 감지되지 않았습니다.", "".green());
    }

    // 최종 결과
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    if pii_result.has_pii {
        println!("{}", " 주의: AI에 입력하기 전에 개인정보를 제거하세요!".red().bold());
    } else {
        println!("{}", " 안전: AI에 입력해도 됩니다.".green().bold());
    }
    println!("{}", "═══════════════════════════════════════════════".cyan());

    Ok(())
}

fn handle_pii_check(file: &str) -> Result<(), String> {
    let content = read_input(file)?;
    let result = check_pii(&content);

    pii_filter::print_pii_check_result(&result);
    Ok(())
}

fn handle_deepfake_check() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       딥페이크 위험도 평가".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    // 대화형 질문
    println!("\n다음 질문에 답해주세요 (y/n):\n");

    let is_other_person = ask_yes_no("다른 사람의 얼굴/목소리를 사용하나요?")?;
    let has_consent = if is_other_person {
        ask_yes_no("그 사람의 동의를 받았나요?")?
    } else {
        true
    };
    let will_disclose = ask_yes_no("AI로 만들었다고 표시할 건가요?")?;

    // 간편 체크
    let (is_safe, message): (bool, String) = beginner_deepfake_check(
        is_other_person,
        has_consent,
        will_disclose,
    );

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "결과:".bold());
    if is_safe {
        println!("  {} {}", "✓".green(), message.as_str().green());
    } else {
        println!("  {} {}", "✗".red(), message.as_str().red());
    }
    println!("{}", "═══════════════════════════════════════════════".cyan());

    Ok(())
}

fn handle_beginner_check() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       초보자용 AI 사용 안전 체크".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n다음 질문에 답해주세요 (y/n):\n");

    let questions = BeginnerQuestions {
        has_personal_info: ask_yes_no("1. 주민번호, 계좌번호, 비밀번호가 포함되어 있나요?")?,
        uses_others_face_voice: ask_yes_no("2. 다른 사람의 얼굴/목소리를 사용하나요?")?,
        has_consent: ask_yes_no("3. (2번이 예라면) 그 사람의 동의를 받았나요?")?,
        will_disclose: ask_yes_no("4. AI로 만들었다고 표시할 건가요?")?,
        is_for_work: ask_yes_no("5. 회사 업무용인가요?")?,
    };

    let result = quick_beginner_check(&questions);
    beginner::print_beginner_result(&result);

    Ok(())
}

fn handle_office_checklist() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       직장인 AI 사용 체크리스트".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    for (i, (question, hint)) in office_worker_checklist().iter().enumerate() {
        println!("\n  {} {}", format!("{}.", i + 1).yellow(), question);
        println!("     {} {}", "".cyan(), hint);
    }

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", " 모든 항목을 확인한 후 AI를 사용하세요!".green());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    Ok(())
}

fn handle_creator_checklist() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       크리에이터 AI 사용 체크리스트".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    for (i, (question, hint)) in creator_checklist().iter().enumerate() {
        println!("\n  {} {}", format!("{}.", i + 1).yellow(), question);
        println!("     {} {}", "".cyan(), hint);
    }

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", " 모든 항목을 확인한 후 콘텐츠를 공개하세요!".green());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    Ok(())
}

fn ask_yes_no(question: &str) -> Result<bool, String> {
    print!("  {} (y/n): ", question);
    io::stdout().flush().map_err(|e| e.to_string())?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)
        .map_err(|e| format!("입력 읽기 실패: {}", e))?;

    let answer = input.trim().to_lowercase();
    Ok(answer == "y" || answer == "yes" || answer == "예" || answer == "네")
}

// ============================================================================
// 프로젝트 스캔 기능
// ============================================================================

/// 스캔 결과 집계
#[derive(Default)]
struct ScanResult {
    total_files: usize,
    scanned_files: usize,
    files_with_issues: usize,
    absolute_violations: usize,  // 절대 금지 (주민번호, 카드번호 등)
    critical_violations: usize,  // 매우 위험 (회사 기밀)
    high_violations: usize,      // 위험 (개인정보)
    issues: Vec<FileIssue>,
}

struct FileIssue {
    path: PathBuf,
    severity: PiiSeverity,
    pii_types: Vec<String>,
}

/// 코드 파일 확장자
const CODE_EXTENSIONS: &[&str] = &[
    "rs", "py", "js", "ts", "tsx", "jsx", "java", "go", "rb", "php",
    "c", "cpp", "h", "hpp", "cs", "swift", "kt", "scala", "sh", "bash",
    "sql", "json", "yaml", "yml", "toml", "xml", "html", "css", "scss",
    "md", "txt", "env", "config", "conf", "ini",
];

/// .gitignore 패턴 파싱 (간단한 구현)
fn parse_gitignore(path: &Path) -> HashSet<String> {
    let mut patterns = HashSet::new();

    // 기본 무시 패턴
    patterns.insert(".git".to_string());
    patterns.insert("node_modules".to_string());
    patterns.insert("target".to_string());
    patterns.insert("__pycache__".to_string());
    patterns.insert(".venv".to_string());
    patterns.insert("venv".to_string());
    patterns.insert("dist".to_string());
    patterns.insert("build".to_string());
    patterns.insert(".next".to_string());
    patterns.insert(".nuxt".to_string());

    let gitignore_path = path.join(".gitignore");
    if let Ok(content) = fs::read_to_string(&gitignore_path) {
        for line in content.lines() {
            let line = line.trim();
            if !line.is_empty() && !line.starts_with('#') {
                // 디렉토리 패턴 처리 (끝에 / 제거)
                let pattern = line.trim_end_matches('/').to_string();
                patterns.insert(pattern);
            }
        }
    }

    patterns
}

/// 파일이 무시 대상인지 확인
fn should_ignore(path: &Path, ignore_patterns: &HashSet<String>) -> bool {
    for component in path.components() {
        if let std::path::Component::Normal(name) = component {
            let name_str = name.to_string_lossy();
            if ignore_patterns.contains(name_str.as_ref()) {
                return true;
            }
            // 숨김 파일 무시 (. 시작)
            if name_str.starts_with('.') && name_str != ".env" {
                return true;
            }
        }
    }
    false
}

/// 코드 파일인지 확인
fn is_code_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| CODE_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

/// 디렉토리 재귀 스캔
fn scan_directory(
    dir: &Path,
    ignore_patterns: &HashSet<String>,
    result: &mut ScanResult,
    verbose: bool,
) -> Result<(), String> {
    let entries = fs::read_dir(dir)
        .map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("항목 읽기 실패: {}", e))?;
        let path = entry.path();

        // 무시 패턴 확인
        if should_ignore(&path, ignore_patterns) {
            continue;
        }

        if path.is_dir() {
            scan_directory(&path, ignore_patterns, result, verbose)?;
        } else if path.is_file() && is_code_file(&path) {
            result.total_files += 1;

            // 파일 내용 읽기
            if let Ok(content) = fs::read_to_string(&path) {
                result.scanned_files += 1;

                // PII 검사
                let pii_result = check_pii(&content);

                if pii_result.has_pii {
                    result.files_with_issues += 1;

                    let mut pii_types = Vec::new();
                    let mut max_severity = PiiSeverity::Medium;

                    for item in &pii_result.detected_items {
                        pii_types.push(item.pii_type.as_str().to_string());

                        // 가장 높은 심각도 추적
                        match item.severity {
                            PiiSeverity::Absolute => {
                                result.absolute_violations += 1;
                                max_severity = PiiSeverity::Absolute;
                            }
                            PiiSeverity::Critical => {
                                result.critical_violations += 1;
                                if !matches!(max_severity, PiiSeverity::Absolute) {
                                    max_severity = PiiSeverity::Critical;
                                }
                            }
                            PiiSeverity::High => {
                                result.high_violations += 1;
                                if matches!(max_severity, PiiSeverity::Medium) {
                                    max_severity = PiiSeverity::High;
                                }
                            }
                            _ => {}
                        }
                    }

                    pii_types.sort();
                    pii_types.dedup();

                    if verbose {
                        let severity_str = match max_severity {
                            PiiSeverity::Absolute => "절대금지".red(),
                            PiiSeverity::Critical => "매우위험".yellow(),
                            PiiSeverity::High => "위험".yellow(),
                            PiiSeverity::Medium => "주의".cyan(),
                        };
                        println!("  {} [{}] {}", "".red(), severity_str, path.display());
                        for pii_type in &pii_types {
                            println!("      • {}", pii_type);
                        }
                    }

                    result.issues.push(FileIssue {
                        path: path.clone(),
                        severity: max_severity,
                        pii_types,
                    });
                } else if verbose {
                    println!("  {} {}", "✓".green(), path.display());
                }
            }
        }
    }

    Ok(())
}

/// handle_scan: 디렉토리 스캔 실행
fn handle_scan(path: &str, verbose: bool) -> Result<(), String> {
    let scan_path = PathBuf::from(path);

    if !scan_path.exists() {
        return Err(format!("경로가 존재하지 않습니다: {}", path));
    }

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       AI 기본법 준수 스캔".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());
    println!("  스캔 경로: {}", scan_path.canonicalize().unwrap_or(scan_path.clone()).display());

    let ignore_patterns = parse_gitignore(&scan_path);
    let mut result = ScanResult::default();

    println!("\n{}", "스캔 중...".yellow());

    if scan_path.is_dir() {
        scan_directory(&scan_path, &ignore_patterns, &mut result, verbose)?;
    } else if scan_path.is_file() {
        result.total_files = 1;
        if let Ok(content) = fs::read_to_string(&scan_path) {
            result.scanned_files = 1;
            let pii_result = check_pii(&content);
            if pii_result.has_pii {
                result.files_with_issues = 1;
                for item in &pii_result.detected_items {
                    match item.severity {
                        PiiSeverity::Absolute => result.absolute_violations += 1,
                        PiiSeverity::Critical => result.critical_violations += 1,
                        PiiSeverity::High => result.high_violations += 1,
                        _ => {}
                    }
                }
            }
        }
    }

    // 결과 출력
    print_scan_result(&result);

    Ok(())
}

/// handle_project: .gido 설정 기반 프로젝트 스캔
fn handle_project(verbose: bool) -> Result<(), String> {
    let current_dir = std::env::current_dir()
        .map_err(|e| format!("현재 디렉토리 확인 실패: {}", e))?;

    // .gido 또는 .gido-dev 디렉토리 확인
    let gido_dir = current_dir.join(".gido-dev");
    let gido_alt = current_dir.join(".gido");

    if !gido_dir.exists() && !gido_alt.exists() {
        return Err("GIDO 프로젝트가 아닙니다. 먼저 'gido init'을 실행하세요.".to_string());
    }

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       GIDO 프로젝트 준수 스캔".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());
    println!("  프로젝트: {}", current_dir.display());

    let ignore_patterns = parse_gitignore(&current_dir);
    let mut result = ScanResult::default();

    println!("\n{}", "스캔 중...".yellow());

    scan_directory(&current_dir, &ignore_patterns, &mut result, verbose)?;

    // 결과 출력
    print_scan_result(&result);

    // .specs 디렉토리 스캔 (별도 경고)
    let specs_dir = current_dir.join(".specs");
    if specs_dir.exists() {
        println!("\n{}", "[ .specs 디렉토리 검사 ]".yellow().bold());
        let mut specs_result = ScanResult::default();
        scan_directory(&specs_dir, &HashSet::new(), &mut specs_result, verbose)?;

        if specs_result.files_with_issues > 0 {
            println!("  {} SPEC 파일에서 {} 건의 문제 발견",
                "".red(), specs_result.files_with_issues);
        } else {
            println!("  {} SPEC 파일 검사 통과", "✓".green());
        }
    }

    Ok(())
}

/// 스캔 결과 출력
fn print_scan_result(result: &ScanResult) {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       스캔 결과".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n  {} 전체 파일: {}", "".cyan(), result.total_files);
    println!("  {} 스캔된 파일: {}", "".cyan(), result.scanned_files);

    if result.files_with_issues == 0 {
        println!("\n  {} 문제 없음! AI 기본법 준수 상태입니다.", "✓".green().bold());
    } else {
        println!("\n  {} 문제 발견: {} 파일", "".red().bold(), result.files_with_issues);

        if result.absolute_violations > 0 {
            println!("    {} 절대 금지 항목: {} 건", "🔴".red(), result.absolute_violations);
        }
        if result.critical_violations > 0 {
            println!("    {} 매우 위험 항목: {} 건", "🟠".yellow(), result.critical_violations);
        }
        if result.high_violations > 0 {
            println!("    {} 위험 항목: {} 건", "🟡".yellow(), result.high_violations);
        }

        // 상위 5개 문제 파일 표시
        println!("\n  {} 문제 파일 목록:", "".yellow());
        for (i, issue) in result.issues.iter().take(5).enumerate() {
            let severity_str = match issue.severity {
                PiiSeverity::Absolute => "절대금지".red(),
                PiiSeverity::Critical => "매우위험".yellow(),
                PiiSeverity::High => "위험".yellow(),
                PiiSeverity::Medium => "주의".cyan(),
            };
            println!("    {}. [{}] {}", i + 1, severity_str, issue.path.display());
            println!("       감지: {}", issue.pii_types.join(", "));
        }

        if result.issues.len() > 5 {
            println!("    ... 외 {} 파일", result.issues.len() - 5);
        }
    }

    println!("\n{}", "═══════════════════════════════════════════════".cyan());

    // 최종 판정
    if result.absolute_violations > 0 {
        println!("{}", " AI에 입력 불가! 절대 금지 항목을 먼저 제거하세요.".red().bold());
    } else if result.critical_violations > 0 {
        println!("{}", " 주의 필요! 회사 기밀 정보를 확인하세요.".yellow().bold());
    } else if result.high_violations > 0 {
        println!("{}", " 개인정보 확인 필요. 익명화 후 사용하세요.".yellow());
    } else {
        println!("{}", " 안전! AI에 입력해도 됩니다.".green().bold());
    }

    println!("{}", "═══════════════════════════════════════════════".cyan());
}

// ============================================================================
// AI 위험평가 보고서 생성
// ============================================================================

/// 고영향 AI 10대 영역 (AI 기본법 2026)
const HIGH_IMPACT_DOMAINS: &[(&str, &str)] = &[
    ("recruitment", "고용 및 인사관리 (채용, 승진, 해고)"),
    ("education", "교육 (입학, 학업평가, 학습지원)"),
    ("finance", "금융 (신용평가, 대출심사, 보험)"),
    ("healthcare", "의료 (진단, 치료권고, 건강관리)"),
    ("justice", "사법 (재범예측, 양형, 보석심사)"),
    ("welfare", "복지 (수급자격, 급여산정)"),
    ("immigration", "출입국 (비자심사, 입국심사)"),
    ("infrastructure", "기반시설 (교통, 에너지, 통신)"),
    ("law_enforcement", "법집행 (수사, 감시, 예측치안)"),
    ("biometric", "생체인식 (얼굴인식, 음성인식, 감정분석)"),
];

/// 위험 수준
#[derive(Clone, Copy, PartialEq)]
enum RiskLevel {
    Critical,  // 심각
    High,      // 높음
    Medium,    // 중간
    Low,       // 낮음
}

impl RiskLevel {
    fn as_str(&self) -> &'static str {
        match self {
            RiskLevel::Critical => "심각 (Critical)",
            RiskLevel::High => "높음 (High)",
            RiskLevel::Medium => "중간 (Medium)",
            RiskLevel::Low => "낮음 (Low)",
        }
    }

    fn emoji(&self) -> &'static str {
        match self {
            RiskLevel::Critical => "🔴",
            RiskLevel::High => "🟠",
            RiskLevel::Medium => "🟡",
            RiskLevel::Low => "🟢",
        }
    }
}

/// 위험평가 보고서 데이터
struct RiskReport {
    // 1. 시스템 식별
    system_name: String,
    system_description: String,
    main_functions: Vec<String>,

    // 2. 고영향 AI 판단
    is_high_impact: bool,
    high_impact_domain: Option<String>,
    high_impact_reason: String,

    // 3. 위험 요소
    risks: Vec<RiskItem>,

    // 4. 데이터 처리
    data_types: Vec<String>,
    data_sources: Vec<String>,
    data_retention: String,

    // 5. 완화 조치
    mitigations: Vec<String>,

    // 6. 메타데이터
    assessor: String,
    assessment_date: String,
    version: String,
}

struct RiskItem {
    category: String,
    description: String,
    level: RiskLevel,
    likelihood: String,
    impact: String,
    mitigation: String,
}

/// handle_report: 위험평가 보고서 생성
fn handle_report(name: Option<String>, output: Option<String>) -> Result<(), String> {
    use std::io::IsTerminal;

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "    AI 위험평가 보고서 생성 (KLAW 2026)".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    // 비대화형 터미널 체크
    if !std::io::stdin().is_terminal() {
        return Err("대화형 터미널에서 실행해주세요.".to_string());
    }

    // 1. 시스템 정보 수집
    println!("\n{}", "📋 Step 1: 시스템 식별 정보".yellow().bold());

    let system_name: String = if let Some(n) = name {
        println!("  시스템명: {}", n.cyan());
        n
    } else {
        Input::with_theme(&ColorfulTheme::default())
            .with_prompt("  시스템/프로젝트 이름")
            .interact_text()
            .map_err(|e| e.to_string())?
    };

    let system_description: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  시스템 설명 (한 줄)")
        .interact_text()
        .map_err(|e| e.to_string())?;

    // 주요 기능 입력 (최대 5개)
    println!("\n  {} (빈 줄 입력 시 종료, 최대 5개)", "주요 기능 입력:".cyan());
    let mut main_functions = Vec::new();
    for i in 1..=5 {
        let func: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("    기능 {}", i))
            .allow_empty(true)
            .interact_text()
            .map_err(|e| e.to_string())?;
        if func.is_empty() {
            break;
        }
        main_functions.push(func);
    }

    // 2. 고영향 AI 판단
    println!("\n{}", "📋 Step 2: 고영향 AI 판단".yellow().bold());

    let domain_names: Vec<&str> = HIGH_IMPACT_DOMAINS.iter()
        .map(|(_, desc)| *desc)
        .chain(std::iter::once("해당 없음 (일반 AI)"))
        .collect();

    let domain_idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("  적용 영역 선택")
        .items(&domain_names)
        .default(domain_names.len() - 1)
        .interact()
        .map_err(|e| e.to_string())?;

    let is_high_impact = domain_idx < HIGH_IMPACT_DOMAINS.len();
    let high_impact_domain = if is_high_impact {
        Some(HIGH_IMPACT_DOMAINS[domain_idx].0.to_string())
    } else {
        None
    };

    let high_impact_reason: String = if is_high_impact {
        Input::with_theme(&ColorfulTheme::default())
            .with_prompt("  고영향 AI 판단 근거")
            .with_initial_text("인간의 경제적 기회와 생계에 직결되는 영역")
            .interact_text()
            .map_err(|e| e.to_string())?
    } else {
        "해당 없음".to_string()
    };

    // 3. 위험 요소 평가
    println!("\n{}", "📋 Step 3: 위험 요소 평가".yellow().bold());

    let risk_categories = vec![
        "편향성/차별 위험",
        "개인정보 침해 위험",
        "투명성/설명가능성 부족",
        "보안 취약점",
        "오용/악용 가능성",
        "정확성/신뢰성 문제",
    ];

    let selected_risks = MultiSelect::with_theme(&ColorfulTheme::default())
        .with_prompt("  해당되는 위험 요소 선택 (Space로 선택)")
        .items(&risk_categories)
        .interact()
        .map_err(|e| e.to_string())?;

    let risk_levels = vec!["심각 (Critical)", "높음 (High)", "중간 (Medium)", "낮음 (Low)"];
    let mut risks = Vec::new();

    for idx in selected_risks {
        println!("\n  [{}] 상세 평가:", risk_categories[idx].cyan());

        let level_idx = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("    위험 수준")
            .items(&risk_levels)
            .default(2)
            .interact()
            .map_err(|e| e.to_string())?;

        let level = match level_idx {
            0 => RiskLevel::Critical,
            1 => RiskLevel::High,
            2 => RiskLevel::Medium,
            _ => RiskLevel::Low,
        };

        let description: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("    위험 설명")
            .interact_text()
            .map_err(|e| e.to_string())?;

        let mitigation: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("    완화 조치")
            .interact_text()
            .map_err(|e| e.to_string())?;

        risks.push(RiskItem {
            category: risk_categories[idx].to_string(),
            description,
            level,
            likelihood: "중간".to_string(),
            impact: level.as_str().to_string(),
            mitigation,
        });
    }

    // 4. 데이터 처리 정보
    println!("\n{}", "📋 Step 4: 데이터 처리 정보".yellow().bold());

    let data_type_options = vec![
        "개인식별정보 (이름, 연락처)",
        "민감정보 (건강, 금융)",
        "행동데이터 (로그, 클릭)",
        "생체정보 (얼굴, 음성)",
        "위치정보",
        "공개 데이터만",
    ];

    let selected_data = MultiSelect::with_theme(&ColorfulTheme::default())
        .with_prompt("  처리하는 데이터 유형")
        .items(&data_type_options)
        .interact()
        .map_err(|e| e.to_string())?;

    let data_types: Vec<String> = selected_data.iter()
        .map(|&i| data_type_options[i].to_string())
        .collect();

    let data_retention: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  데이터 보관 기간")
        .with_initial_text("서비스 이용 기간 + 1년")
        .interact_text()
        .map_err(|e| e.to_string())?;

    // 5. 평가자 정보
    println!("\n{}", "📋 Step 5: 평가자 정보".yellow().bold());

    let assessor: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  평가자 (이름/부서)")
        .interact_text()
        .map_err(|e| e.to_string())?;

    // 보고서 생성
    let report = RiskReport {
        system_name: system_name.clone(),
        system_description,
        main_functions,
        is_high_impact,
        high_impact_domain,
        high_impact_reason,
        risks,
        data_types,
        data_sources: vec!["사용자 입력".to_string()],
        data_retention,
        mitigations: vec![],
        assessor,
        assessment_date: Local::now().format("%Y-%m-%d").to_string(),
        version: "1.0".to_string(),
    };

    // 출력 디렉토리 결정 (compliance-reports/{시스템명}/)
    let output_dir = if let Some(out) = output {
        PathBuf::from(out)
    } else {
        PathBuf::from("compliance-reports").join(&system_name)
    };

    // 디렉토리 생성
    fs::create_dir_all(&output_dir)
        .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    // Markdown 보고서 생성
    let md_path = output_dir.join("compliance-report.md");
    let md_content = generate_markdown_report(&report);
    fs::write(&md_path, md_content)
        .map_err(|e| format!("MD 파일 쓰기 실패: {}", e))?;

    // TOML 보고서 생성
    let toml_path = output_dir.join("compliance-report.toml");
    let toml_content = generate_toml_report(&report);
    fs::write(&toml_path, toml_content)
        .map_err(|e| format!("TOML 파일 쓰기 실패: {}", e))?;

    // HTML 보고서 생성 (PDF 변환용)
    let html_path = output_dir.join("compliance-report.html");
    let html_content = generate_html_report(&report);
    fs::write(&html_path, &html_content)
        .map_err(|e| format!("HTML 파일 쓰기 실패: {}", e))?;

    // PDF 생성 시도
    let pdf_path = output_dir.join("compliance-report.pdf");
    let pdf_result = generate_pdf(&html_path, &pdf_path);

    // 완료 메시지
    println!("\n{}", "═══════════════════════════════════════════════".green());
    println!("{}", "    ✅ 위험평가 보고서 생성 완료".green().bold());
    println!("{}", "═══════════════════════════════════════════════".green());
    println!("\n  생성된 파일:");
    println!("    {} {}", "📄".cyan(), md_path.display());
    println!("    {} {}", "📊".cyan(), toml_path.display());
    println!("    {} {}", "🌐".cyan(), html_path.display());

    match pdf_result {
        Ok(_) => {
            println!("    {} {} {}", "📑".cyan(), pdf_path.display(), "(PDF)".green());
        }
        Err(e) => {
            println!("\n  {} PDF 생성 실패: {}", "⚠".yellow(), e);
            println!("    PDF 수동 생성 방법:");
            println!("      • 브라우저에서 HTML 열기 → 인쇄 → PDF로 저장");
            println!("      • 또는: {} {}", "wkhtmltopdf".cyan(), html_path.display());
        }
    }

    if report.is_high_impact {
        println!("\n  {} 고영향 AI로 분류되었습니다.", "⚠".yellow());
        println!("    - AI 기본법에 따른 추가 의무사항을 확인하세요");
        println!("    - 정기적인 위험평가 업데이트가 필요합니다");
    }

    Ok(())
}

/// Markdown 보고서 생성
fn generate_markdown_report(report: &RiskReport) -> String {
    let mut md = String::new();

    // 헤더
    md.push_str(&format!("# {} 위험평가 보고서\n\n", report.system_name));
    md.push_str(&format!("> **평가일**: {}  \n", report.assessment_date));
    md.push_str(&format!("> **평가자**: {}  \n", report.assessor));
    md.push_str(&format!("> **버전**: {}  \n", report.version));
    md.push_str(&format!("> **상태**: Draft  \n\n"));

    // 1. 대상 시스템 식별
    md.push_str("## 1. 대상 시스템 식별\n\n");
    md.push_str(&format!("**시스템명**: {}\n\n", report.system_name));
    md.push_str(&format!("**설명**: {}\n\n", report.system_description));
    md.push_str("**주요 기능**:\n");
    for func in &report.main_functions {
        md.push_str(&format!("- {}\n", func));
    }
    md.push_str("\n");

    // 2. 고영향 AI 판단
    md.push_str("## 2. 고영향 AI 판단 (KLAW_001)\n\n");
    md.push_str(&format!("**해당 여부**: {}\n\n",
        if report.is_high_impact { "✅ YES" } else { "❌ NO" }));

    if let Some(ref domain) = report.high_impact_domain {
        md.push_str(&format!("**적용 영역**: {}\n\n", domain));
    }
    md.push_str(&format!("**판단 근거**: {}\n\n", report.high_impact_reason));

    if report.is_high_impact {
        md.push_str("**법적 근거**: AI 기본법 2026 고영향 AI 10대 영역\n\n");
    }

    // 3. 세부 위험 평가
    md.push_str("## 3. 세부 위험 평가 (Risk Matrix)\n\n");
    md.push_str("| 위험 요소 | 위험 수준 | 설명 | 완화 조치 |\n");
    md.push_str("|-----------|----------|------|----------|\n");

    for risk in &report.risks {
        md.push_str(&format!("| {} | {} {} | {} | {} |\n",
            risk.category,
            risk.level.emoji(),
            risk.level.as_str(),
            risk.description,
            risk.mitigation
        ));
    }
    md.push_str("\n");

    // 4. 데이터 처리 정보
    md.push_str("## 4. 데이터 처리 정보\n\n");
    md.push_str("**처리 데이터 유형**:\n");
    for dtype in &report.data_types {
        md.push_str(&format!("- {}\n", dtype));
    }
    md.push_str(&format!("\n**보관 기간**: {}\n\n", report.data_retention));

    // 5. 필수 조치사항
    md.push_str("## 5. 필수 조치사항\n\n");
    if report.is_high_impact {
        md.push_str("### 고영향 AI 의무사항 (AI 기본법 2026)\n\n");
        md.push_str("- [ ] 위험관리체계 수립 및 문서화\n");
        md.push_str("- [ ] 편향성 테스트 및 공정성 검증\n");
        md.push_str("- [ ] 설명가능성 확보 (결정 근거 제시)\n");
        md.push_str("- [ ] 인간 감독 체계 구축\n");
        md.push_str("- [ ] 이용자 고지 및 동의 절차\n");
        md.push_str("- [ ] 정기 모니터링 및 감사 계획\n");
        md.push_str("- [ ] 이의제기 처리 절차 마련\n\n");
    } else {
        md.push_str("- [ ] 개인정보 처리 방침 준수\n");
        md.push_str("- [ ] AI 생성 콘텐츠 표시\n");
        md.push_str("- [ ] 정기 점검 계획 수립\n\n");
    }

    // 6. 서명
    md.push_str("## 6. 승인\n\n");
    md.push_str("| 구분 | 이름 | 서명 | 날짜 |\n");
    md.push_str("|------|------|------|------|\n");
    md.push_str(&format!("| 작성자 | {} | | {} |\n", report.assessor, report.assessment_date));
    md.push_str("| 검토자 | | | |\n");
    md.push_str("| 승인자 | | | |\n\n");

    // 푸터
    md.push_str("---\n");
    md.push_str("*이 보고서는 GIDO CLI `gido compliance report` 명령으로 생성되었습니다.*\n");

    md
}

/// TOML 보고서 생성
fn generate_toml_report(report: &RiskReport) -> String {
    let mut toml = String::new();

    toml.push_str("# AI 위험평가 보고서 (구조화 데이터)\n");
    toml.push_str("# Generated by: gido compliance report\n\n");

    // 메타데이터
    toml.push_str("[meta]\n");
    toml.push_str(&format!("version = \"{}\"\n", report.version));
    toml.push_str(&format!("assessment_date = \"{}\"\n", report.assessment_date));
    toml.push_str(&format!("assessor = \"{}\"\n", report.assessor));
    toml.push_str("status = \"draft\"\n\n");

    // 시스템 정보
    toml.push_str("[system]\n");
    toml.push_str(&format!("name = \"{}\"\n", report.system_name));
    toml.push_str(&format!("description = \"{}\"\n", report.system_description));
    toml.push_str(&format!("functions = {:?}\n\n", report.main_functions));

    // 고영향 AI 판단
    toml.push_str("[high_impact]\n");
    toml.push_str(&format!("is_high_impact = {}\n", report.is_high_impact));
    if let Some(ref domain) = report.high_impact_domain {
        toml.push_str(&format!("domain = \"{}\"\n", domain));
    }
    toml.push_str(&format!("reason = \"{}\"\n\n", report.high_impact_reason));

    // 위험 요소
    for (i, risk) in report.risks.iter().enumerate() {
        toml.push_str(&format!("[[risks]]\n"));
        toml.push_str(&format!("id = \"RISK_{:03}\"\n", i + 1));
        toml.push_str(&format!("category = \"{}\"\n", risk.category));
        toml.push_str(&format!("description = \"{}\"\n", risk.description));
        toml.push_str(&format!("level = \"{}\"\n", risk.level.as_str()));
        toml.push_str(&format!("mitigation = \"{}\"\n\n", risk.mitigation));
    }

    // 데이터 처리
    toml.push_str("[data]\n");
    toml.push_str(&format!("types = {:?}\n", report.data_types));
    toml.push_str(&format!("retention = \"{}\"\n\n", report.data_retention));

    toml
}

/// HTML 보고서 생성 (PDF 변환용)
fn generate_html_report(report: &RiskReport) -> String {
    let mut html = String::new();

    // HTML 헤더 (한글 지원, 인쇄 최적화 스타일)
    html.push_str(r#"<!DOCTYPE html>
<html lang="ko">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>AI 위험평가 보고서</title>
    <style>
        @page {
            size: A4;
            margin: 20mm;
        }
        body {
            font-family: 'Malgun Gothic', '맑은 고딕', 'Apple SD Gothic Neo', sans-serif;
            line-height: 1.6;
            color: #333;
            max-width: 210mm;
            margin: 0 auto;
            padding: 20px;
        }
        h1 {
            color: #1a365d;
            border-bottom: 3px solid #2b6cb0;
            padding-bottom: 10px;
            font-size: 24px;
        }
        h2 {
            color: #2c5282;
            border-left: 4px solid #4299e1;
            padding-left: 10px;
            margin-top: 30px;
            font-size: 18px;
        }
        .meta-box {
            background: #f7fafc;
            border: 1px solid #e2e8f0;
            border-radius: 8px;
            padding: 15px;
            margin: 20px 0;
        }
        .meta-box p {
            margin: 5px 0;
        }
        .meta-label {
            font-weight: bold;
            color: #4a5568;
        }
        table {
            width: 100%;
            border-collapse: collapse;
            margin: 15px 0;
            font-size: 14px;
        }
        th, td {
            border: 1px solid #cbd5e0;
            padding: 10px;
            text-align: left;
        }
        th {
            background: #edf2f7;
            font-weight: bold;
        }
        .risk-critical { background: #fed7d7; color: #c53030; }
        .risk-high { background: #feebc8; color: #c05621; }
        .risk-medium { background: #fefcbf; color: #975a16; }
        .risk-low { background: #c6f6d5; color: #276749; }
        .badge {
            display: inline-block;
            padding: 2px 8px;
            border-radius: 4px;
            font-size: 12px;
            font-weight: bold;
        }
        .high-impact-yes {
            background: #c53030;
            color: white;
            padding: 5px 15px;
            border-radius: 4px;
        }
        .high-impact-no {
            background: #38a169;
            color: white;
            padding: 5px 15px;
            border-radius: 4px;
        }
        ul {
            margin: 10px 0;
            padding-left: 25px;
        }
        li {
            margin: 5px 0;
        }
        .checklist {
            list-style: none;
            padding-left: 5px;
        }
        .checklist li::before {
            content: "☐ ";
        }
        .footer {
            margin-top: 40px;
            padding-top: 20px;
            border-top: 1px solid #e2e8f0;
            font-size: 12px;
            color: #718096;
            text-align: center;
        }
        .signature-table td {
            height: 50px;
            vertical-align: middle;
        }
        @media print {
            body { padding: 0; }
            h1, h2 { page-break-after: avoid; }
            table { page-break-inside: avoid; }
        }
    </style>
</head>
<body>
"#);

    // 제목
    html.push_str(&format!("<h1>📋 {} 위험평가 보고서</h1>\n", report.system_name));

    // 메타 정보
    html.push_str(r#"<div class="meta-box">"#);
    html.push_str(&format!(r#"<p><span class="meta-label">평가일:</span> {}</p>"#, report.assessment_date));
    html.push_str(&format!(r#"<p><span class="meta-label">평가자:</span> {}</p>"#, report.assessor));
    html.push_str(&format!(r#"<p><span class="meta-label">버전:</span> {}</p>"#, report.version));
    html.push_str(r#"<p><span class="meta-label">상태:</span> <span class="badge" style="background:#ecc94b;color:#744210;">Draft</span></p>"#);
    html.push_str("</div>\n");

    // 1. 대상 시스템 식별
    html.push_str("<h2>1. 대상 시스템 식별</h2>\n");
    html.push_str(&format!("<p><strong>시스템명:</strong> {}</p>\n", report.system_name));
    html.push_str(&format!("<p><strong>설명:</strong> {}</p>\n", report.system_description));
    html.push_str("<p><strong>주요 기능:</strong></p>\n<ul>\n");
    for func in &report.main_functions {
        html.push_str(&format!("<li>{}</li>\n", func));
    }
    html.push_str("</ul>\n");

    // 2. 고영향 AI 판단
    html.push_str("<h2>2. 고영향 AI 판단 (KLAW_001)</h2>\n");
    if report.is_high_impact {
        html.push_str(r#"<p><strong>해당 여부:</strong> <span class="high-impact-yes">✅ YES - 고영향 AI</span></p>"#);
    } else {
        html.push_str(r#"<p><strong>해당 여부:</strong> <span class="high-impact-no">❌ NO - 일반 AI</span></p>"#);
    }
    html.push_str("\n");

    if let Some(ref domain) = report.high_impact_domain {
        let domain_desc = HIGH_IMPACT_DOMAINS.iter()
            .find(|(d, _)| *d == domain)
            .map(|(_, desc)| *desc)
            .unwrap_or(domain);
        html.push_str(&format!("<p><strong>적용 영역:</strong> {}</p>\n", domain_desc));
    }
    html.push_str(&format!("<p><strong>판단 근거:</strong> {}</p>\n", report.high_impact_reason));

    if report.is_high_impact {
        html.push_str("<p><strong>법적 근거:</strong> AI 기본법 2026 고영향 AI 10대 영역</p>\n");
    }

    // 3. 세부 위험 평가
    html.push_str("<h2>3. 세부 위험 평가 (Risk Matrix)</h2>\n");
    html.push_str("<table>\n<thead>\n<tr><th>위험 요소</th><th>위험 수준</th><th>설명</th><th>완화 조치</th></tr>\n</thead>\n<tbody>\n");

    for risk in &report.risks {
        let (class, emoji) = match risk.level {
            RiskLevel::Critical => ("risk-critical", "🔴"),
            RiskLevel::High => ("risk-high", "🟠"),
            RiskLevel::Medium => ("risk-medium", "🟡"),
            RiskLevel::Low => ("risk-low", "🟢"),
        };
        html.push_str(&format!(
            r#"<tr><td>{}</td><td class="{}">{} {}</td><td>{}</td><td>{}</td></tr>"#,
            risk.category, class, emoji, risk.level.as_str(), risk.description, risk.mitigation
        ));
        html.push_str("\n");
    }
    html.push_str("</tbody>\n</table>\n");

    // 4. 데이터 처리 정보
    html.push_str("<h2>4. 데이터 처리 정보</h2>\n");
    html.push_str("<p><strong>처리 데이터 유형:</strong></p>\n<ul>\n");
    for dtype in &report.data_types {
        html.push_str(&format!("<li>{}</li>\n", dtype));
    }
    html.push_str("</ul>\n");
    html.push_str(&format!("<p><strong>보관 기간:</strong> {}</p>\n", report.data_retention));

    // 5. 필수 조치사항
    html.push_str("<h2>5. 필수 조치사항</h2>\n");
    if report.is_high_impact {
        html.push_str("<h3>고영향 AI 의무사항 (AI 기본법 2026)</h3>\n");
        html.push_str(r#"<ul class="checklist">"#);
        html.push_str("<li>위험관리체계 수립 및 문서화</li>\n");
        html.push_str("<li>편향성 테스트 및 공정성 검증</li>\n");
        html.push_str("<li>설명가능성 확보 (결정 근거 제시)</li>\n");
        html.push_str("<li>인간 감독 체계 구축</li>\n");
        html.push_str("<li>이용자 고지 및 동의 절차</li>\n");
        html.push_str("<li>정기 모니터링 및 감사 계획</li>\n");
        html.push_str("<li>이의제기 처리 절차 마련</li>\n");
        html.push_str("</ul>\n");
    } else {
        html.push_str(r#"<ul class="checklist">"#);
        html.push_str("<li>개인정보 처리 방침 준수</li>\n");
        html.push_str("<li>AI 생성 콘텐츠 표시</li>\n");
        html.push_str("<li>정기 점검 계획 수립</li>\n");
        html.push_str("</ul>\n");
    }

    // 6. 서명
    html.push_str("<h2>6. 승인</h2>\n");
    html.push_str(r#"<table class="signature-table">"#);
    html.push_str("<thead><tr><th>구분</th><th>이름</th><th>서명</th><th>날짜</th></tr></thead>\n<tbody>\n");
    html.push_str(&format!("<tr><td>작성자</td><td>{}</td><td></td><td>{}</td></tr>\n",
        report.assessor, report.assessment_date));
    html.push_str("<tr><td>검토자</td><td></td><td></td><td></td></tr>\n");
    html.push_str("<tr><td>승인자</td><td></td><td></td><td></td></tr>\n");
    html.push_str("</tbody></table>\n");

    // 푸터
    html.push_str(r#"<div class="footer">"#);
    html.push_str("<p>이 보고서는 GIDO CLI <code>gido compliance report</code> 명령으로 생성되었습니다.</p>\n");
    html.push_str(&format!("<p>한국 AI 기본법 2026 준수 | 생성일: {}</p>", report.assessment_date));
    html.push_str("</div>\n");

    html.push_str("</body>\n</html>\n");

    html
}

/// PDF 생성 (외부 도구 활용)
/// 지원 도구: wkhtmltopdf, weasyprint, Chrome/Chromium headless
fn generate_pdf(html_path: &Path, pdf_path: &Path) -> Result<(), String> {
    use std::process::Command;

    let html_str = html_path.to_string_lossy().to_string();
    let pdf_str = pdf_path.to_string_lossy().to_string();

    // 1. wkhtmltopdf 시도 (가장 일반적)
    let wkhtmltopdf = Command::new("wkhtmltopdf")
        .args(["--enable-local-file-access", "--encoding", "utf-8"])
        .arg(&html_str)
        .arg(&pdf_str)
        .output();

    if let Ok(output) = wkhtmltopdf {
        if output.status.success() {
            return Ok(());
        }
    }

    // 2. weasyprint 시도 (Python 기반)
    let weasyprint = Command::new("weasyprint")
        .arg(&html_str)
        .arg(&pdf_str)
        .output();

    if let Ok(output) = weasyprint {
        if output.status.success() {
            return Ok(());
        }
    }

    // 3. Chrome/Chromium headless 시도
    let chrome_commands = ["google-chrome", "chromium", "chromium-browser", "chrome"];
    let html_abs = html_path.canonicalize().unwrap_or(html_path.to_path_buf());
    let file_url = format!("file://{}", html_abs.display());
    let print_arg = format!("--print-to-pdf={}", pdf_str);

    for chrome in chrome_commands {
        let chrome_result = Command::new(chrome)
            .args(["--headless", "--disable-gpu", "--no-sandbox"])
            .arg(&print_arg)
            .arg(&file_url)
            .output();

        if let Ok(output) = chrome_result {
            if output.status.success() {
                return Ok(());
            }
        }
    }

    // 4. Edge (Windows)
    #[cfg(target_os = "windows")]
    {
        let file_url_win = format!("file:///{}", html_abs.display());
        let edge = Command::new("msedge")
            .args(["--headless", "--disable-gpu"])
            .arg(&print_arg)
            .arg(&file_url_win)
            .output();

        if let Ok(output) = edge {
            if output.status.success() {
                return Ok(());
            }
        }
    }

    Err("PDF 변환 도구를 찾을 수 없습니다. 다음 중 하나를 설치하세요:\n  • wkhtmltopdf: https://wkhtmltopdf.org\n  • weasyprint: pip install weasyprint\n  • Chrome/Chromium (headless 모드)".to_string())
}
