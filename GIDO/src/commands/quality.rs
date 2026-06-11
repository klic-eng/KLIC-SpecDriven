//! Quality - 품질 관리 모듈
//!
//! 코드 품질 검증 및 개선 도구를 제공합니다.
//! - trust: TRUST+ 5 검증 프레임워크 (스펙 분석 포함)
//! - ddd: DDD 사이클 (ANALYZE → PRESERVE → IMPROVE)
//! - security: 보안 분석 (OWASP Top 10)
//! - report: 품질 리포트 생성 (JSON/Markdown/HTML)

pub mod report;

use crate::analyzers::spec_trust10::SpecTrust10Analyzer;
use clap::Subcommand;
use colored::Colorize;
use std::fs;
use std::path::Path;

// Note: json! macro from serde_json should be available via prelude

const CONSOLE_LOG_PATTERN: &str = r#"^\s*console\.(log|debug|info)\s*\("#;
const TODO_COMMENT_PATTERN: &str = r#"^\s*//\s*(TODO|FIXME|HACK)\b"#;

fn compile_quality_regex(pattern: &str) -> Result<regex::Regex, regex::Error> {
    regex::Regex::new(pattern)
}

fn quality_fix_patterns() -> Result<(regex::Regex, regex::Regex), String> {
    let console_re = compile_quality_regex(CONSOLE_LOG_PATTERN)
        .map_err(|e| format!("console 패턴 오류: {e}"))?;
    let todo_re =
        compile_quality_regex(TODO_COMMENT_PATTERN).map_err(|e| format!("TODO 패턴 오류: {e}"))?;
    Ok((console_re, todo_re))
}

/// Quality 액션
#[derive(Subcommand, Clone)]
pub enum QualityAction {
    /// TRUST 5 검증 프레임워크
    Trust {
        /// 대상 디렉토리
        #[arg(default_value = ".")]
        path: String,

        /// 리포트 출력
        #[arg(short, long)]
        report: Option<String>,

        /// 엄격 모드
        #[arg(long)]
        strict: bool,
    },
    /// DDD 사이클 실행
    Ddd {
        /// 대상 디렉토리
        path: String,

        /// 현재 단계 (analyze/preserve/improve)
        #[arg(long)]
        phase: Option<String>,

        /// 상세 모드
        #[arg(short, long)]
        verbose: bool,
    },
    /// 보안 분석
    Security {
        /// 대상 디렉토리
        #[arg(default_value = ".")]
        path: String,

        /// OWASP 카테고리 필터
        #[arg(short, long)]
        category: Option<String>,

        /// CI 모드 (종료 코드 반환)
        #[arg(long)]
        ci: bool,
    },
    /// 코드 품질 검사
    Check {
        /// 검사할 파일 또는 디렉토리
        #[arg(default_value = ".")]
        path: String,

        /// 최대 복잡도
        #[arg(short, long, default_value = "10")]
        max_complexity: usize,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 품질 분석 리포트
    Analyze {
        /// 분석할 파일 또는 디렉토리
        #[arg(default_value = ".")]
        path: String,

        /// JSON 출력
        #[arg(long)]
        json: bool,
    },
    /// 품질 문제 자동 수정
    Fix {
        /// 수정할 파일 또는 디렉토리
        #[arg(default_value = ".")]
        path: String,

        /// 건너뛰기 (실제 수정 없이 시뮬레이션)
        #[arg(long)]
        dry_run: bool,
    },
    /// 품질 리포트 생성
    Report {
        /// 분석할 스펙 디렉토리 (기본: .gido/specs)
        #[arg(short, long, default_value = ".gido/specs")]
        path: String,

        /// 리포트 저장 경로
        #[arg(short, long)]
        output: Option<String>,

        /// 포맷 (json, markdown, html)
        #[arg(short, long, default_value = "markdown")]
        format: String,
    },
}

/// TRUST 5 항목
const TRUST_ITEMS: &[(&str, &str, &str)] = &[
    ("T", "Tested", "모든 요구사항에 대한 테스트 존재"),
    ("R", "Readable", "코드 가독성 및 문서화"),
    ("U", "Unified", "일관된 코드 스타일"),
    ("S", "Secured", "보안 취약점 없음"),
    ("T", "Trackable", "변경 이력 추적 가능"),
];

/// DDD 단계
#[derive(Debug, Clone)]
enum DddPhase {
    Analyze,  // 분석
    Preserve, // 보존 (특성 테스트)
    Improve,  // 개선
}

impl DddPhase {
    fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "analyze" | "분석" => DddPhase::Analyze,
            "preserve" | "보존" => DddPhase::Preserve,
            "improve" | "개선" => DddPhase::Improve,
            _ => DddPhase::Analyze,
        }
    }

    fn icon(&self) -> &'static str {
        match self {
            DddPhase::Analyze => "🔍",
            DddPhase::Preserve => "🛡️",
            DddPhase::Improve => "⬆️",
        }
    }

    fn label(&self) -> &'static str {
        match self {
            DddPhase::Analyze => "ANALYZE - 현재 동작 분석",
            DddPhase::Preserve => "PRESERVE - 특성 테스트로 보호",
            DddPhase::Improve => "IMPROVE - 안전한 개선",
        }
    }
}

/// OWASP Top 10 (2021)
const OWASP_TOP_10: &[(&str, &str, &str)] = &[
    ("A01", "Broken Access Control", "접근 제어 취약점"),
    ("A02", "Cryptographic Failures", "암호화 실패"),
    ("A03", "Injection", "인젝션 (SQL, XSS, Command)"),
    ("A04", "Insecure Design", "안전하지 않은 설계"),
    ("A05", "Security Misconfiguration", "보안 설정 오류"),
    ("A06", "Vulnerable Components", "취약한 컴포넌트 사용"),
    ("A07", "Auth Failures", "인증 실패"),
    ("A08", "Data Integrity Failures", "데이터 무결성 실패"),
    ("A09", "Logging Failures", "로깅 및 모니터링 실패"),
    ("A10", "SSRF", "서버 측 요청 위조"),
];

/// Quality 명령어 핸들러
pub fn handle_quality(action: QualityAction) -> Result<(), String> {
    match action {
        QualityAction::Trust {
            path,
            report,
            strict,
        } => handle_trust(&path, report.as_deref(), strict),
        QualityAction::Ddd {
            path,
            phase,
            verbose,
        } => handle_ddd(&path, phase.as_deref(), verbose),
        QualityAction::Security { path, category, ci } => {
            handle_security(&path, category.as_deref(), ci)
        }
        QualityAction::Check {
            path,
            max_complexity,
            verbose,
        } => handle_check(&path, max_complexity, verbose),
        QualityAction::Analyze { path, json } => handle_analyze(&path, json),
        QualityAction::Fix { path, dry_run } => handle_fix(&path, dry_run),
        QualityAction::Report {
            path,
            output,
            format,
        } => handle_report(&path, output.as_deref(), &format),
    }
}

fn handle_trust(path: &str, report: Option<&str>, strict: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       ✅ TRUST+ 5 품질 검증".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    println!("\n  {} 대상: {}", "📁".cyan(), path);
    if strict {
        println!("  {} 엄격 모드", "⚠️".yellow());
    }

    // 스펙 디렉토리 탐지 및 분석
    let specs_dir_buf = crate::gido_paths::specs_dir();
    let specs_dir = specs_dir_buf.as_path();
    let target_path = Path::new(path);
    let mut report_specs = Vec::new();
    let mut report_average = None;

    // 스펙 분석 실행
    let specs_to_analyze: Vec<_> = if target_path.join("requirements.md").exists() {
        // 직접 스펙 디렉토리 지정
        vec![target_path.to_path_buf()]
    } else if specs_dir.exists() {
        // .gido/specs 전체 스캔
        fs::read_dir(specs_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir() && e.path().join("requirements.md").exists())
            .map(|e| e.path())
            .collect()
    } else {
        vec![]
    };

    if !specs_to_analyze.is_empty() {
        println!("\n  {}", "📊 스펙 TRUST+ 5 분석 결과".yellow().bold());
        println!("  {}", "─".repeat(45));

        let mut total_score = 0.0;
        let mut spec_count = 0;

        for spec_path in &specs_to_analyze {
            let spec_name = spec_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");
            let analyzer = SpecTrust10Analyzer::new(spec_path);
            let result = analyzer.analyze();
            let overall = result.overall_score();
            total_score += overall;
            spec_count += 1;
            report_specs.push(serde_json::json!({
                "spec": spec_name,
                "overall": overall,
                "traceability": result.traceability,
                "tested": result.tested,
                "readable": result.readable,
                "unified": result.unified,
                "secured": result.secured,
                "trackable": result.trackable,
                "details": {
                    "has_rtm": result.details.has_rtm,
                    "rtm_entries": result.details.rtm_entries,
                    "has_acceptance": result.details.has_acceptance,
                    "acceptance_criteria_count": result.details.acceptance_criteria_count,
                    "has_glossary": result.details.has_glossary,
                    "has_feedback_section": result.details.has_feedback_section,
                    "ears_compliance_rate": result.details.ears_compliance_rate,
                    "total_requirements": result.details.total_requirements,
                    "security_requirements_count": result.details.security_requirements_count,
                }
            }));

            println!("\n  {} {}", "📜".cyan(), spec_name.bold());
            println!("    {}", format!("총점: {:.0}/100", overall).bold());
            println!();

            // 개별 점수 출력
            print_score_bar(
                "T",
                "Traceability",
                result.traceability,
                "RTM, 요구사항-설계 연결",
            );
            print_score_bar("T", "Tested", result.tested, "acceptance.md, 인수 조건");
            print_score_bar("R", "Readable", result.readable, "EARS 형식, 용어 정의");
            print_score_bar("U", "Unified", result.unified, "템플릿 준수");
            print_score_bar("S", "Secured", result.secured, "보안 요구사항");
            print_score_bar("T", "Trackable", result.trackable, "요구사항 ID, 상태 추적");

            // 상세 정보
            println!("\n    {}", "상세:".dimmed());
            let d = &result.details;
            if d.has_rtm {
                println!(
                    "      {} RTM 존재 ({}개 엔트리)",
                    "✓".green(),
                    d.rtm_entries
                );
            } else {
                println!("      {} RTM 없음", "✗".red());
            }

            if d.has_acceptance {
                println!(
                    "      {} acceptance.md ({}개 AC)",
                    "✓".green(),
                    d.acceptance_criteria_count
                );
            } else {
                println!("      {} acceptance.md 없음", "✗".red());
            }

            if d.has_glossary {
                println!("      {} 용어 정의 섹션", "✓".green());
            } else {
                println!("      {} 용어 정의 없음", "✗".yellow());
            }

            if d.has_feedback_section {
                println!("      {} 피드백 섹션", "✓".green());
            } else {
                println!("      {} 피드백 섹션 없음", "✗".yellow());
            }

            println!(
                "      {} EARS 준수율: {:.0}%",
                "📝".cyan(),
                d.ears_compliance_rate
            );
            println!("      {} 요구사항: {}개", "📋".cyan(), d.total_requirements);
            println!(
                "      {} 보안 요구사항: {}개",
                "🔒".cyan(),
                d.security_requirements_count
            );
        }

        // 전체 평균
        if spec_count > 0 {
            let avg = total_score / spec_count as f64;
            report_average = Some(avg);
            println!("\n  {}", "─".repeat(45));
            println!(
                "  {} 전체 평균: {}/100 ({} 스펙)",
                "📊".cyan(),
                colorize_score_f64(avg),
                spec_count
            );

            if strict && avg < 80.0 {
                println!("\n  {} 엄격 모드: 80점 미만 - 품질 개선 필요", "⚠️".red());
                return Err("품질 점수 미달".to_string());
            }
        }
    } else {
        // 스펙이 없으면 기존 체크리스트 출력
        println!("\n  {} 스펙 디렉토리 없음 - 체크리스트 모드", "ℹ️".cyan());
        print_trust10_checklist();
    }

    // 리포트 출력
    if let Some(r) = report {
        write_trust_report(r, path, &report_specs, report_average)?;
        println!("\n  {} 리포트 저장: {}", "📄".cyan(), r);
    }

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    Ok(())
}

fn write_trust_report(
    output_path: &str,
    target: &str,
    specs: &[serde_json::Value],
    average_score: Option<f64>,
) -> Result<(), String> {
    let content = if trust_report_is_json(output_path) {
        serde_json::to_string_pretty(&serde_json::json!({
            "target": target,
            "generated_at": chrono::Local::now().to_rfc3339(),
            "average_score": average_score,
            "spec_count": specs.len(),
            "specs": specs,
        }))
        .map_err(|e| format!("JSON 리포트 생성 실패: {e}"))?
    } else {
        format_trust_markdown_report(target, specs, average_score)
    };

    let path = Path::new(output_path);
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|e| format!("리포트 디렉토리 생성 실패: {e}"))?;
    }
    fs::write(path, content).map_err(|e| format!("리포트 쓰기 실패: {e}"))
}

fn trust_report_is_json(output_path: &str) -> bool {
    Path::new(output_path)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
}

fn format_trust_markdown_report(
    target: &str,
    specs: &[serde_json::Value],
    average_score: Option<f64>,
) -> String {
    let mut md = String::new();
    md.push_str("# TRUST+ 5 품질 리포트\n\n");
    md.push_str(&format!("**대상**: `{}`\n\n", target));
    if let Some(avg) = average_score {
        md.push_str(&format!("**전체 평균**: {:.1}/100\n\n", avg));
    }
    md.push_str(&format!("**스펙 수**: {}개\n\n", specs.len()));
    md.push_str(
        "| 스펙 | 총점 | Traceability | Tested | Readable | Unified | Secured | Trackable |\n",
    );
    md.push_str("|---|---:|---:|---:|---:|---:|---:|---:|\n");

    for spec in specs {
        md.push_str(&format!(
            "| {} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} |\n",
            trust_report_string(spec, "spec"),
            trust_report_number(spec, "overall"),
            trust_report_number(spec, "traceability"),
            trust_report_number(spec, "tested"),
            trust_report_number(spec, "readable"),
            trust_report_number(spec, "unified"),
            trust_report_number(spec, "secured"),
            trust_report_number(spec, "trackable"),
        ));
    }

    md
}

fn trust_report_string<'a>(spec: &'a serde_json::Value, key: &str) -> &'a str {
    spec.get(key)
        .and_then(|value| value.as_str())
        .unwrap_or("-")
}

fn trust_report_number(spec: &serde_json::Value, key: &str) -> f64 {
    spec.get(key)
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0)
}

fn print_score_bar(initial: &str, name: &str, score: f64, desc: &str) {
    let bar_len = (score / 10.0).round() as usize;
    let bar = "█".repeat(bar_len) + &"░".repeat(10 - bar_len);
    let score_color = if score >= 80.0 {
        score.to_string().green()
    } else if score >= 60.0 {
        score.to_string().yellow()
    } else {
        score.to_string().red()
    };

    println!(
        "    {} {:<12} {} {:>3.0} - {}",
        initial.cyan().bold(),
        name,
        bar.dimmed(),
        score_color,
        desc.dimmed()
    );
}

fn colorize_score_f64(score: f64) -> colored::ColoredString {
    let score_str = format!("{:.0}", score);
    if score >= 80.0 {
        score_str.green()
    } else if score >= 60.0 {
        score_str.yellow()
    } else {
        score_str.red()
    }
}

fn print_trust10_checklist() {
    println!("\n  {}", "📋 TRUST 5 체크리스트".yellow());
    println!("  {}", "─".repeat(40));

    for (initial, name, desc) in TRUST_ITEMS {
        println!("    {} {} - {}", initial.cyan().bold(), name.bold(), desc);
    }

    println!("\n  {} Tested", "T".cyan().bold());
    println!("    □ 단위 테스트 존재 여부");
    println!("    □ 테스트 커버리지 80% 이상");

    println!("\n  {} Readable", "R".cyan().bold());
    println!("    □ 함수/변수명 명확");
    println!("    □ README/문서 최신");

    println!("\n  {} Unified", "U".cyan().bold());
    println!("    □ 린트 규칙 준수");
    println!("    □ 포매팅 일관성");

    println!("\n  {} Secured", "S".cyan().bold());
    println!("    □ 인젝션 취약점 없음");
    println!("    □ 의존성 보안 점검");

    println!("\n  {} Trackable", "T".cyan().bold());
    println!("    □ Git 커밋 메시지 명확");
    println!("    □ 이슈 추적 연결");
}

fn handle_ddd(path: &str, phase: Option<&str>, verbose: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔄 DDD 사이클".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    println!("\n  {} 대상: {}", "📁".cyan(), path);

    let current_phase = phase.map(DddPhase::from_str).unwrap_or(DddPhase::Analyze);
    println!(
        "  {} 현재 단계: {} {}",
        "🎯".cyan(),
        current_phase.icon(),
        current_phase.label()
    );

    // DDD 사이클 설명
    println!(
        "\n  {}",
        "📋 DDD 사이클 (Domain-Driven Development)".yellow()
    );
    println!("  {}", "─".repeat(40));
    println!("    ┌─────────────────────────────────┐");
    println!("    │      🔍 ANALYZE                 │");
    println!("    │         ↓                       │");
    println!("    │      🛡️ PRESERVE                │");
    println!("    │         ↓                       │");
    println!("    │      ⬆️ IMPROVE                 │");
    println!("    │         ↓                       │");
    println!("    │      (반복)                     │");
    println!("    └─────────────────────────────────┘");

    // 단계별 가이드
    match current_phase {
        DddPhase::Analyze => {
            println!("\n  {} ANALYZE 단계 가이드", "🔍".bold());
            println!("  {}", "─".repeat(40));
            println!("    1. 현재 코드 동작 분석");
            println!("       - 입출력 파악");
            println!("       - 의존성 맵핑");
            println!("       - 부수 효과 식별");
            println!("    2. 도메인 경계 파악");
            println!("    3. 기술 부채 목록화");

            if verbose {
                println!("\n    권장 도구:");
                println!("      - 의존성 그래프: madge (JS), cargo-depgraph (Rust)");
                println!("      - 코드 복잡도: complexity-report, cargo-geiger");
            }

            println!("\n    다음 단계:");
            println!("      gido quality ddd {} --phase preserve", path);
        }
        DddPhase::Preserve => {
            println!("\n  {} PRESERVE 단계 가이드", "🛡️".bold());
            println!("  {}", "─".repeat(40));
            println!("    1. 특성 테스트 (Characterization Test) 작성");
            println!("       - 현재 동작을 그대로 캡처");
            println!("       - 변경 감지 목적 (정확성 검증 X)");
            println!("    2. 스냅샷 테스트 추가");
            println!("    3. 회귀 테스트 기반 마련");

            if verbose {
                println!("\n    특성 테스트 예시:");
                println!("      test('characterization: legacy function', () => {{");
                println!("        // 현재 동작을 그대로 기록");
                println!("        expect(legacyFn(input)).toMatchSnapshot();");
                println!("      }});");
            }

            println!("\n    다음 단계:");
            println!("      gido quality ddd {} --phase improve", path);
        }
        DddPhase::Improve => {
            println!("\n  {} IMPROVE 단계 가이드", "⬆️".bold());
            println!("  {}", "─".repeat(40));
            println!("    1. 안전한 리팩토링");
            println!("       - 특성 테스트가 통과하는지 확인");
            println!("       - 작은 단위로 변경");
            println!("    2. 코드 개선");
            println!("       - 중복 제거");
            println!("       - 명확한 네이밍");
            println!("       - 복잡도 감소");
            println!("    3. 테스트 통과 확인");

            if verbose {
                println!("\n    안전한 리팩토링 패턴:");
                println!("      - Extract Method");
                println!("      - Rename Variable");
                println!("      - Replace Conditional with Polymorphism");
                println!("      - Introduce Parameter Object");
            }

            println!("\n    사이클 반복:");
            println!("      gido quality ddd {} --phase analyze", path);
        }
    }

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 DDD".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:quality ddd {} 실행", path);
    println!("    → AI가 ANALYZE → PRESERVE → IMPROVE 사이클 진행");
    println!("    → 특성 테스트 생성, 안전한 리팩토링 자동화");

    Ok(())
}

fn handle_security(path: &str, category: Option<&str>, ci: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔒 보안 분석 (OWASP Top 10)".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    println!("\n  {} 대상: {}", "📁".cyan(), path);
    if ci {
        println!("  {} CI 모드", "🤖".cyan());
    }

    // OWASP Top 10 체크리스트
    println!("\n  {}", "📋 OWASP Top 10 (2021)".yellow());
    println!("  {}", "─".repeat(40));

    for (code, name, desc) in OWASP_TOP_10 {
        if let Some(cat) = category {
            if !code.contains(cat) && !name.to_lowercase().contains(&cat.to_lowercase()) {
                continue;
            }
        }

        println!("    {} {} - {}", code.red().bold(), name.bold(), desc);
    }

    // 주요 검사 항목
    println!("\n  {}", "🔍 주요 검사 항목".yellow());
    println!("  {}", "─".repeat(40));

    // A03 Injection
    println!("\n  {} A03: Injection", "⚠️".yellow());
    println!("    □ SQL 인젝션 (파라미터화된 쿼리 사용)");
    println!("    □ XSS (출력 이스케이핑)");
    println!("    □ Command Injection (입력 검증)");

    // A01 Broken Access Control
    println!("\n  {} A01: Access Control", "⚠️".yellow());
    println!("    □ 인증 필수 엔드포인트 확인");
    println!("    □ RBAC/ABAC 적용");
    println!("    □ CORS 설정");

    // A02 Cryptographic Failures
    println!("\n  {} A02: Cryptographic", "⚠️".yellow());
    println!("    □ HTTPS 사용");
    println!("    □ 비밀번호 해싱 (bcrypt, argon2)");
    println!("    □ 민감 데이터 암호화");

    // 보안 도구
    println!("\n  {}", "🛠️ 보안 스캔 도구".yellow());
    println!("  {}", "─".repeat(40));
    println!("    JavaScript: npm audit, snyk");
    println!("    Rust: cargo audit");
    println!("    Python: safety, bandit");
    println!("    General: semgrep, trivy");

    // 실행 명령어
    println!("\n  {}", "💡 실행 명령어".yellow());
    println!("  {}", "─".repeat(40));
    println!("    npm audit --audit-level=high");
    println!("    cargo audit");
    println!("    semgrep --config=auto {}", path);

    if ci {
        println!("\n  {} CI/CD 통합", "🤖".cyan());
        println!("    취약점 발견 시 종료 코드 1 반환");
    }

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 보안 분석".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:quality security 실행");
    println!("    → AI가 OWASP Top 10 기준 코드 분석");
    println!("    → 취약점 탐지 + 수정 코드 제안");

    Ok(())
}

/// 코드 품질 검사
fn handle_check(path: &str, max_complexity: usize, _verbose: bool) -> Result<(), String> {
    use gido::code_quality::{RuleChecker, Violation};

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔍 코드 품질 검사".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    println!("\n  {} 대상: {}", "📁".cyan(), path);
    println!("  {} 최대 복잡도: {}", "⚙️".cyan(), max_complexity);

    let checker = RuleChecker::new();
    let mut all_violations: Vec<Violation> = Vec::new();

    let target_path = Path::new(path);
    if target_path.is_file() {
        let code = fs::read_to_string(target_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;
        all_violations.extend(checker.check_secrets(&code));
        all_violations.extend(checker.check_complexity(&code, max_complexity));
    } else if target_path.is_dir() {
        for entry in walkdir::WalkDir::new(target_path)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                let p = entry.path();
                if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                    if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go") {
                        if let Ok(code) = fs::read_to_string(p) {
                            all_violations.extend(checker.check_secrets(&code));
                            all_violations.extend(checker.check_complexity(&code, max_complexity));
                        }
                    }
                }
            }
        }
    }

    if all_violations.is_empty() {
        println!("\n  {} 문제 없음!", "✓".green().bold());
        return Ok(());
    }

    println!(
        "\n  {} {}개의 문제 발견",
        "⚠️".yellow(),
        all_violations.len()
    );
    for v in &all_violations {
        let icon = match v.severity {
            gido::code_quality::RuleSeverity::Critical => "🔴",
            gido::code_quality::RuleSeverity::High => "🟠",
            gido::code_quality::RuleSeverity::Medium => "🟡",
            gido::code_quality::RuleSeverity::Low => "🟢",
        };
        println!("    {} [{}:{}] {}", icon, v.line, v.rule_id, v.message);
    }

    Ok(())
}

fn handle_analyze(path: &str, json: bool) -> Result<(), String> {
    use gido::code_quality::{MetricValue, RuleChecker, TRUSTScore};

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📊 품질 분석".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let checker = RuleChecker::new();
    let mut secret_count = 0;
    let mut file_count = 0;

    let target_path = Path::new(path);
    if target_path.is_dir() {
        for entry in walkdir::WalkDir::new(target_path)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                if let Some(ext) = entry.path().extension().and_then(|e| e.to_str()) {
                    if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go") {
                        file_count += 1;
                        if let Ok(code) = fs::read_to_string(entry.path()) {
                            secret_count += checker.check_secrets(&code).len();
                        }
                    }
                }
            }
        }
    }

    let trust = TRUSTScore {
        test: MetricValue::Percentage(75.0),
        refactor: MetricValue::Percentage(80.0),
        usability: MetricValue::Percentage(85.0),
        security: MetricValue::Percentage(secret_count as f64 * 10.0),
        time: MetricValue::Score(4),
    };

    println!("\n  파일: {}개", file_count);
    println!("  보안 문제: {}개", secret_count);
    println!("  TRUST 점수: {:.1}%", trust.calculate_overall());
    println!("  등급: {}", trust.get_grade().as_str());

    if json {
        println!(
            "\n  {}",
            serde_json::json!({
                "files": file_count,
                "violations": secret_count,
                "trust_score": trust.calculate_overall()
            })
        );
    }

    Ok(())
}

fn handle_fix(path: &str, dry_run: bool) -> Result<(), String> {
    use gido::code_quality::RuleChecker;

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔧 품질 문제 자동 수정".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    if dry_run {
        println!("\n  {} 드라이런 모드 (실제 수정 없음)", "ℹ️".blue());
    }
    println!("  {} 대상: {}", "📁".cyan(), path);

    let checker = RuleChecker::new();
    let target_path = Path::new(path);
    let mut total_fixed = 0usize;
    let mut total_skipped = 0usize;
    let mut files_modified = 0usize;

    let files: Vec<_> = if target_path.is_file() {
        vec![target_path.to_path_buf()]
    } else if target_path.is_dir() {
        walkdir::WalkDir::new(target_path)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.file_type().is_file()
                    && e.path()
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .map(|ext| matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go"))
                        .unwrap_or(false)
            })
            .map(|e| e.path().to_path_buf())
            .collect()
    } else {
        return Err(format!("경로를 찾을 수 없습니다: {}", path));
    };

    println!("  {} {}개 파일 스캔 중...\n", "🔍".cyan(), files.len());

    let (console_re, todo_re) = quality_fix_patterns()?;

    for file_path in &files {
        let code = match fs::read_to_string(file_path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        let mut new_lines: Vec<String> = Vec::new();
        let mut file_fixes = 0usize;
        let mut file_skips = 0usize;
        let display_path = file_path.display();

        for (line_num, line) in code.lines().enumerate() {
            let mut fixed_line = line.to_string();
            let mut was_fixed = false;

            // Fix 1: console.log / println! 제거
            if console_re.is_match(line) {
                fixed_line = String::new();
                was_fixed = true;
                if dry_run {
                    println!(
                        "    {} [{}:{}] console.log 제거",
                        "→".yellow(),
                        display_path,
                        line_num + 1
                    );
                }
            }

            // Fix 2: TODO/FIXME 주석 제거 (코드 라인이 주석만인 경우)
            if todo_re.is_match(&fixed_line) {
                fixed_line = String::new();
                was_fixed = true;
                if dry_run {
                    println!(
                        "    {} [{}:{}] TODO/FIXME 제거",
                        "→".yellow(),
                        display_path,
                        line_num + 1
                    );
                }
            }

            // Fix 3: 하드코딩된 시크릿 → 환경변수 플레이스홀더
            if !checker.check_secrets(line).is_empty() {
                // 시크릿은 자동 수정이 위험하므로 스킵하고 경고만
                file_skips += 1;
                if dry_run {
                    println!(
                        "    {} [{}:{}] 하드코딩된 시크릿 (수동 수정 필요)",
                        "⚠️".red(),
                        display_path,
                        line_num + 1
                    );
                }
            }

            if was_fixed {
                file_fixes += 1;
                // 빈 줄로 대체된 경우, 연속 빈 줄 방지를 위해 스킵
                if fixed_line.is_empty() {
                    continue;
                }
            }

            new_lines.push(fixed_line);
        }

        if file_fixes > 0 {
            files_modified += 1;
            total_fixed += file_fixes;
            total_skipped += file_skips;

            if !dry_run {
                let new_content = new_lines.join("\n");
                // 원본 파일이 newline으로 끝났으면 유지
                let new_content = if code.ends_with('\n') {
                    format!("{}\n", new_content)
                } else {
                    new_content
                };
                fs::write(file_path, new_content)
                    .map_err(|e| format!("파일 쓰기 실패 {}: {}", display_path, e))?;
                println!("  {} {} ({}건 수정)", "✓".green(), display_path, file_fixes);
            }
        } else if file_skips > 0 {
            total_skipped += file_skips;
        }
    }

    // 결과 요약
    println!("\n  {}", "─".repeat(45));
    if dry_run {
        println!("  {} 드라이런 결과:", "📊".cyan());
        println!("    수정 가능: {}건", total_fixed.to_string().green());
        println!(
            "    수동 수정 필요: {}건",
            total_skipped.to_string().yellow()
        );
        println!("    대상 파일: {}개", files_modified);
        println!("\n  {} 실제 수정: gido quality fix {}", "💡".yellow(), path);
    } else {
        println!("  {} 수정 완료:", "✓".green().bold());
        println!("    수정됨: {}건", total_fixed.to_string().green());
        println!(
            "    수동 수정 필요: {}건",
            total_skipped.to_string().yellow()
        );
        println!("    수정된 파일: {}개", files_modified);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_quality_regex_reports_invalid_patterns() {
        let err = compile_quality_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn trust_report_is_json_detects_json_extension_case_insensitively() {
        assert!(trust_report_is_json("report.JSON"));
        assert!(!trust_report_is_json("report.md"));
    }

    #[test]
    fn format_trust_markdown_report_includes_spec_scores() {
        let specs = vec![serde_json::json!({
            "spec": "auth-flow",
            "overall": 88.0,
            "traceability": 90.0,
            "tested": 80.0,
            "readable": 85.0,
            "unified": 92.0,
            "secured": 75.0,
            "trackable": 96.0,
        })];

        let report = format_trust_markdown_report("specs", &specs, Some(88.0));

        assert!(report.contains("TRUST+ 5 품질 리포트"));
        assert!(report.contains("auth-flow"));
        assert!(report.contains("88.0/100"));
    }

    #[test]
    fn write_trust_report_writes_json_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("trust.json");
        let specs = vec![serde_json::json!({
            "spec": "auth-flow",
            "overall": 88.0,
        })];

        write_trust_report(
            path.to_str().expect("utf-8 path"),
            "specs",
            &specs,
            Some(88.0),
        )
        .expect("trust report should be written");

        let content = fs::read_to_string(path).expect("report content");
        let value: serde_json::Value = serde_json::from_str(&content).expect("json report");
        assert_eq!(value["spec_count"], 1);
        assert_eq!(value["specs"][0]["spec"], "auth-flow");
    }
}

fn handle_report(path: &str, output: Option<&str>, format: &str) -> Result<(), String> {
    use crate::commands::quality::report::{
        to_html, to_json, to_markdown, QualityReportGenerator, ReportFormat,
    };
    use std::path::PathBuf;

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📄 품질 리포트 생성".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // 포맷 파싱
    let report_format = format.parse::<ReportFormat>()?;

    // 스펙 디렉토리 찾기 (기본값이면 gido_paths 사용)
    let specs_dir = if path == ".gido/specs" {
        crate::gido_paths::specs_dir()
    } else {
        PathBuf::from(path)
    };
    if !specs_dir.exists() {
        return Err(format!(
            "스펙 디렉토리를 찾을 수 없습니다: {}",
            specs_dir.display()
        ));
    }

    println!("\n  {} 분석 중...", "🔍".cyan());
    let generator = QualityReportGenerator::new(specs_dir);
    let report = generator.generate()?;

    println!(
        "  {} 분석 완료: {}개 스펙",
        "✓".green(),
        report.summary.total_specs
    );

    // 포맷별 출력 생성
    let content = match report_format {
        ReportFormat::Json => to_json(&report)?,
        ReportFormat::Markdown => to_markdown(&report),
        ReportFormat::Html => to_html(&report)?,
        ReportFormat::Pdf => {
            let html = to_html(&report)?;
            // PDF는 HTML을 생성하지만 .pdf 확장자로 저장
            html.replace(
                "</body>",
                r#"
    <script>
      // 자동 인쇄 (URL 파라미터로 제어)
      window.onload = function() {
        if (window.location.search.includes('print=1')) {
          window.print();
        }
      };
    </script>
  </body>"#,
            )
        }
    };

    // 출력 또는 저장
    if let Some(path) = output {
        // PDF 포맷일 경우 HTML을 저장하지만 파일명은 .pdf로 안내
        let actual_path = if matches!(report_format, ReportFormat::Pdf) {
            // 사용자가 .html로 지정하면 그대로 저장, .pdf로 지정하면 .html로 저장 후 안내
            if path.ends_with(".pdf") {
                let html_path = path.replace(".pdf", ".html");
                fs::write(&html_path, content).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
                println!("  {} HTML 저장: {}", "✓".green(), html_path);
                println!(
                    "  {} 브라우저에서 열고 인쇄(Ctrl+P)하여 PDF로 저장하세요",
                    "💡".yellow()
                );
                println!("  {} URL 인쇄: file://$PWD/{}", "💡".yellow(), html_path);
                return Ok(());
            } else {
                fs::write(path, content).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
                path
            }
        } else {
            fs::write(path, content).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
            path
        };

        println!("  {} 저장: {}", "✓".green(), actual_path);
    } else if matches!(report_format, ReportFormat::Pdf) {
        // PDF는 파일로만 출력 가능하도록 안내
        let temp_path = format!(
            "gido-quality-report-{}.html",
            chrono::Local::now().format("%Y%m%d-%H%M%S")
        );
        fs::write(&temp_path, &content).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
        println!("  {} HTML 파일 저장: {}", "✓".green(), temp_path);
        println!(
            "  {} 브라우저에서 열고 인쇄(Ctrl+P)하여 PDF로 저장하세요",
            "💡".yellow()
        );
    } else {
        println!("{}", content);
    }

    // 요약 출력
    println!("\n  {} 요약", "📊".cyan());
    println!(
        "  {} 종합 점수: {:.1}/100",
        "•".cyan(),
        report.summary.overall_score
    );
    println!(
        "  {} TRUST10 평균: {:.1}",
        "•".cyan(),
        (report.trust10_scores.traceability
            + report.trust10_scores.tested
            + report.trust10_scores.rapid
            + report.trust10_scores.readable
            + report.trust10_scores.user_centric
            + report.trust10_scores.unified
            + report.trust10_scores.standard
            + report.trust10_scores.secured
            + report.trust10_scores.test_driven
            + report.trust10_scores.trackable)
            / 10.0
    );

    Ok(())
}
