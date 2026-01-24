//! Fix - 문제 해결 모듈
//!
//! 빌드 오류, 디버깅, 자동 수정 기능을 제공합니다.
//! - build: 빌드 오류 분석 및 수정
//! - debug: 4단계 체계적 디버깅
//! - auto: 자동 수정 루프

use clap::Subcommand;
use colored::Colorize;
use std::fs;

/// Fix 액션
#[derive(Subcommand, Clone)]
pub enum FixAction {
    /// 빌드 오류 분석 및 수정
    Build {
        /// 빌드 로그 파일
        #[arg(short, long)]
        log: Option<String>,

        /// 자동 수정 시도
        #[arg(long)]
        auto_fix: bool,
    },
    /// 4단계 체계적 디버깅
    Debug {
        /// 디버그 대상 (파일/모듈)
        target: Option<String>,

        /// 에러 메시지
        #[arg(short, long)]
        error: Option<String>,

        /// 상세 모드
        #[arg(short, long)]
        verbose: bool,
    },
    /// 자동 수정 루프
    Auto {
        /// 대상 디렉토리
        #[arg(default_value = ".")]
        path: String,

        /// 최대 반복 횟수
        #[arg(short, long, default_value = "5")]
        max_iterations: u32,

        /// 드라이런 (실제 수정 없이 분석만)
        #[arg(long)]
        dry_run: bool,
    },
}

/// 디버깅 단계
#[derive(Debug, Clone)]
enum DebugPhase {
    Reproduce,   // 1. 재현
    Isolate,     // 2. 격리
    Identify,    // 3. 원인 파악
    Fix,         // 4. 수정
}

impl DebugPhase {
    fn icon(&self) -> &'static str {
        match self {
            DebugPhase::Reproduce => "1️⃣",
            DebugPhase::Isolate => "2️⃣",
            DebugPhase::Identify => "3️⃣",
            DebugPhase::Fix => "4️⃣",
        }
    }

    fn label(&self) -> &'static str {
        match self {
            DebugPhase::Reproduce => "재현 (Reproduce)",
            DebugPhase::Isolate => "격리 (Isolate)",
            DebugPhase::Identify => "원인 파악 (Identify)",
            DebugPhase::Fix => "수정 (Fix)",
        }
    }

    fn description(&self) -> &'static str {
        match self {
            DebugPhase::Reproduce => "문제를 일관되게 재현할 수 있는 조건 확인",
            DebugPhase::Isolate => "문제 범위를 좁혀 최소 재현 케이스 생성",
            DebugPhase::Identify => "근본 원인 분석 및 가설 검증",
            DebugPhase::Fix => "수정 적용 및 회귀 테스트",
        }
    }
}

/// Fix 명령어 핸들러
pub fn handle_fix(action: FixAction) -> Result<(), String> {
    match action {
        FixAction::Build { log, auto_fix } => handle_build(log.as_deref(), auto_fix),
        FixAction::Debug { target, error, verbose } => {
            handle_debug(target.as_deref(), error.as_deref(), verbose)
        }
        FixAction::Auto { path, max_iterations, dry_run } => {
            handle_auto(&path, max_iterations, dry_run)
        }
    }
}

fn handle_build(log: Option<&str>, auto_fix: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🔧 빌드 오류 분석".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    // 빌드 로그 분석
    if let Some(log_path) = log {
        println!("\n  {} 로그 파일: {}", "📄".cyan(), log_path);

        if let Ok(content) = fs::read_to_string(log_path) {
            analyze_build_log(&content);
        } else {
            println!("  {} 로그 파일을 읽을 수 없습니다.", "❌".red());
        }
    } else {
        // 일반적인 빌드 오류 패턴
        println!("\n  {}", "📋 일반적인 빌드 오류 패턴".yellow());
        println!("  {}", "─".repeat(40));

        let patterns = [
            ("TypeScript", "TS2xxx", "타입 오류"),
            ("Rust", "E0xxx", "컴파일 오류"),
            ("Python", "SyntaxError", "문법 오류"),
            ("Node.js", "MODULE_NOT_FOUND", "모듈 없음"),
        ];

        for (lang, code, desc) in patterns {
            println!("    {}: {} - {}", lang.cyan(), code, desc);
        }
    }

    if auto_fix {
        println!("\n  {}", "🔄 자동 수정 시도".yellow());
        println!("  {}", "─".repeat(40));
        println!("    - eslint --fix / cargo fix / ruff --fix");
        println!("    - 의존성 재설치: npm install / cargo update");
    }

    // 권장 명령어
    println!("\n  {}", "💡 권장 명령어".yellow());
    println!("  {}", "─".repeat(40));
    println!("    npm run build 2>&1 | tee build.log");
    println!("    cargo build 2>&1 | tee build.log");
    println!("    gido fix build --log build.log --auto-fix");

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 빌드 오류 수정".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:fix build 실행");
    println!("    → AI가 빌드 로그 분석 및 자동 수정 제안");
    println!("    → 에러 패턴 인식, 수정 코드 생성");

    Ok(())
}

fn analyze_build_log(content: &str) {
    println!("\n  {}", "📊 오류 분석".yellow());
    println!("  {}", "─".repeat(40));

    let mut error_count = 0;
    let mut warning_count = 0;

    for line in content.lines() {
        let lower = line.to_lowercase();
        if lower.contains("error") {
            error_count += 1;
        }
        if lower.contains("warning") {
            warning_count += 1;
        }
    }

    println!("    {} 에러: {} 개", "❌".red(), error_count);
    println!("    {} 경고: {} 개", "⚠".yellow(), warning_count);

    // 주요 에러 추출 (최대 5개)
    println!("\n  {}", "🔍 주요 에러".yellow());
    println!("  {}", "─".repeat(40));

    let errors: Vec<&str> = content
        .lines()
        .filter(|l| l.to_lowercase().contains("error"))
        .take(5)
        .collect();

    for err in errors {
        let truncated = if err.len() > 60 {
            format!("{}...", &err[..60])
        } else {
            err.to_string()
        };
        println!("    {}", truncated.red());
    }
}

fn handle_debug(target: Option<&str>, error: Option<&str>, verbose: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🐛 4단계 체계적 디버깅".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    if let Some(t) = target {
        println!("\n  {} 대상: {}", "🎯".cyan(), t.bold());
    }
    if let Some(e) = error {
        println!("  {} 에러: {}", "❌".red(), e);
    }

    // 4단계 디버깅 프로세스
    let phases = [
        DebugPhase::Reproduce,
        DebugPhase::Isolate,
        DebugPhase::Identify,
        DebugPhase::Fix,
    ];

    println!("\n  {}", "📋 4단계 디버깅 프로세스".yellow());
    println!("  {}", "─".repeat(40));

    for phase in &phases {
        println!("\n  {} {}", phase.icon(), phase.label().bold());
        println!("    {}", phase.description());

        if verbose {
            match phase {
                DebugPhase::Reproduce => {
                    println!("    체크리스트:");
                    println!("      □ 재현 가능한가?");
                    println!("      □ 재현 조건은 무엇인가?");
                    println!("      □ 100% 재현되는가, 간헐적인가?");
                }
                DebugPhase::Isolate => {
                    println!("    체크리스트:");
                    println!("      □ 최소 재현 코드 작성");
                    println!("      □ 관련 없는 코드 제거");
                    println!("      □ 바이너리 서치로 범위 좁히기");
                }
                DebugPhase::Identify => {
                    println!("    체크리스트:");
                    println!("      □ 가설 수립");
                    println!("      □ 로그 분석");
                    println!("      □ 디버거로 단계별 실행");
                    println!("      □ 가설 검증/반증");
                }
                DebugPhase::Fix => {
                    println!("    체크리스트:");
                    println!("      □ 수정 적용");
                    println!("      □ 회귀 테스트");
                    println!("      □ 엣지 케이스 확인");
                    println!("      □ 테스트 추가");
                }
            }
        }
    }

    // 유용한 도구
    println!("\n  {}", "🛠️ 유용한 도구".yellow());
    println!("  {}", "─".repeat(40));
    println!("    JavaScript: console.log, debugger, Chrome DevTools");
    println!("    Rust: dbg!, println!, rust-gdb/rust-lldb");
    println!("    Python: pdb, print, ipdb");

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 디버깅".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:fix debug 실행");
    println!("    → AI가 4단계 체계적 디버깅 프로세스 진행");
    println!("    → 재현 → 격리 → 원인 파악 → 수정 자동화");

    Ok(())
}

fn handle_auto(path: &str, max_iterations: u32, dry_run: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🔄 자동 수정 루프".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n  {} 대상: {}", "📁".cyan(), path);
    println!("  {} 최대 반복: {} 회", "🔁".cyan(), max_iterations);
    if dry_run {
        println!("  {} 드라이런 모드 (실제 수정 없음)", "👁️".yellow());
    }

    // 자동 수정 루프 설명
    println!("\n  {}", "📋 자동 수정 루프".yellow());
    println!("  {}", "─".repeat(40));
    println!("    ┌─────────────────────────────────┐");
    println!("    │  1. 빌드/테스트 실행            │");
    println!("    │         ↓                       │");
    println!("    │  2. 오류 수집                   │");
    println!("    │         ↓                       │");
    println!("    │  3. 자동 수정 적용              │");
    println!("    │         ↓                       │");
    println!("    │  4. 반복 (성공 또는 최대까지)   │");
    println!("    └─────────────────────────────────┘");

    // 지원되는 자동 수정
    println!("\n  {}", "🛠️ 지원되는 자동 수정".yellow());
    println!("  {}", "─".repeat(40));

    let fixers = [
        ("ESLint", "eslint --fix", "JavaScript/TypeScript"),
        ("Prettier", "prettier --write", "코드 포매팅"),
        ("Cargo", "cargo fix", "Rust"),
        ("Ruff", "ruff --fix", "Python"),
        ("gofmt", "gofmt -w", "Go"),
    ];

    for (name, cmd, lang) in fixers {
        println!("    {} {}: {}", "•".cyan(), name.bold(), lang);
        println!("      {}", cmd.dimmed());
    }

    if !dry_run {
        println!("\n  {}", "⚠️ 주의".yellow());
        println!("    자동 수정은 코드를 변경합니다.");
        println!("    실행 전 git 커밋을 권장합니다.");
    }

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 자동 수정".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:fix auto 실행");
    println!("    → AI가 빌드/테스트 실행 + 오류 수정 반복");
    println!("    → 성공할 때까지 자동 반복 (최대 {} 회)", max_iterations);

    Ok(())
}
