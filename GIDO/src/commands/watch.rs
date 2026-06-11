//! Watch Mode - 파일 변경 감시 및 자동 영향 분석
//!
//! 파일 변경을 실시간으로 감지하고 자동으로 영향 분석을 실행합니다.

use clap::Subcommand;
use colored::Colorize;
use notify::RecursiveMode;
use notify_debouncer_mini::{new_debouncer, DebouncedEventKind};
use regex::Regex;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::Duration;

use crate::commands::impact::{handle_impact, ImpactAction};
use crate::commands::spec::helpers::safe_spec_dir_path;

const CODE_TERM_PATTERN: &str = r"`([a-zA-Z_][a-zA-Z0-9_]*)`";
const NAMED_TERM_PATTERN: &str = r"\b([A-Z][a-z]+[A-Z][a-zA-Z]*|[a-z]+_[a-z_]+)\b";

fn compile_watch_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

/// Watch 액션
#[derive(Subcommand, Clone)]
pub enum WatchAction {
    /// 파일 변경 감시 시작
    Start {
        /// 감시할 경로 (기본: src/)
        #[arg(default_value = "src")]
        path: String,

        /// 특정 스펙 관련 파일만 감시
        #[arg(long)]
        spec: Option<String>,

        /// 변경 시 자동 영향 분석 실행
        #[arg(long)]
        auto_analyze: bool,

        /// 디바운스 시간 (ms, 기본: 500)
        #[arg(long, default_value = "500")]
        debounce: u64,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 감시 상태 확인
    Status,
}

/// Watch 명령어 핸들러
pub fn handle_watch(action: WatchAction) -> Result<(), String> {
    match action {
        WatchAction::Start {
            path,
            spec,
            auto_analyze,
            debounce,
            verbose,
        } => handle_watch_start(&path, spec.as_deref(), auto_analyze, debounce, verbose),
        WatchAction::Status => handle_watch_status(),
    }
}

/// 파일 감시 시작
fn handle_watch_start(
    watch_path: &str,
    spec_filter: Option<&str>,
    auto_analyze: bool,
    debounce_ms: u64,
    verbose: bool,
) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       👁️ GIDO Watch Mode".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let path = Path::new(watch_path);
    if !path.exists() {
        return Err(format!("경로가 존재하지 않습니다: {}", watch_path));
    }

    println!("\n  {} 감시 경로: {}", "📁".cyan(), watch_path);
    if let Some(spec) = spec_filter {
        println!("  {} 스펙 필터: {}", "🔍".cyan(), spec);
    }
    println!(
        "  {} 자동 분석: {}",
        "⚡".cyan(),
        if auto_analyze { "켜짐" } else { "꺼짐" }
    );
    println!("  {} 디바운스: {}ms", "⏱".cyan(), debounce_ms);

    println!(
        "\n  {} 파일 변경 감시 중... (Ctrl+C로 종료)",
        "👁".green().bold()
    );
    println!("{}", "─".repeat(50));

    // 채널 생성
    let (tx, rx) = channel();

    // 디바운서 생성
    let mut debouncer = new_debouncer(Duration::from_millis(debounce_ms), tx)
        .map_err(|e| format!("Watcher 생성 실패: {}", e))?;

    // 경로 감시 시작
    debouncer
        .watcher()
        .watch(path, RecursiveMode::Recursive)
        .map_err(|e| format!("경로 감시 실패: {}", e))?;

    // 스펙 관련 키워드 로드 (필터링용)
    let spec_keywords = if let Some(spec_name) = spec_filter {
        load_spec_keywords(spec_name)?
    } else {
        HashSet::new()
    };

    // 이벤트 루프
    let mut changed_files: HashSet<PathBuf> = HashSet::new();

    loop {
        match rx.recv() {
            Ok(result) => {
                match result {
                    Ok(events) => {
                        for event in events {
                            let file_path = &event.path;

                            // 제외 패턴 확인
                            if should_ignore(file_path) {
                                continue;
                            }

                            // 코드 파일만 처리
                            if !is_code_file(file_path) {
                                continue;
                            }

                            // 스펙 필터 적용
                            if !spec_keywords.is_empty()
                                && !file_matches_spec(file_path, &spec_keywords)
                            {
                                continue;
                            }

                            let path_str = file_path.display().to_string();

                            // 변경 감지 출력
                            let event_type = match event.kind {
                                DebouncedEventKind::Any => "변경",
                                _ => "변경",
                            };

                            let now = chrono::Local::now().format("%H:%M:%S");
                            println!(
                                "\n  {} [{}] {} {}",
                                "📝".yellow(),
                                now.to_string().dimmed(),
                                event_type.yellow(),
                                path_str
                            );

                            changed_files.insert(file_path.clone());

                            // 자동 분석 실행
                            if auto_analyze {
                                run_auto_analysis(file_path, verbose);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("  {} 에러: {}", "⚠".red(), e);
                    }
                }
            }
            Err(e) => {
                return Err(format!("채널 에러: {}", e));
            }
        }
    }
}

/// 스펙 키워드 로드
fn load_spec_keywords(spec_name: &str) -> Result<HashSet<String>, String> {
    let spec_path = watch_spec_requirements_path(spec_name)?;

    if !spec_path.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", spec_name));
    }

    let content =
        fs::read_to_string(&spec_path).map_err(|e| format!("스펙 파일 읽기 실패: {}", e))?;

    extract_watch_keywords(&content)
}

fn watch_spec_requirements_path(spec_name: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(&crate::gido_paths::specs_dir(), spec_name)
        .map(|path| path.join("requirements.md"))
        .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", spec_name))
}

fn extract_watch_keywords(content: &str) -> Result<HashSet<String>, String> {
    // 키워드 추출 (간단한 버전)
    let mut keywords = HashSet::new();

    // 백틱 안의 코드 용어
    let code_re =
        compile_watch_regex(CODE_TERM_PATTERN).map_err(|e| format!("코드 용어 패턴 오류: {e}"))?;
    for cap in code_re.captures_iter(content) {
        if let Some(code) = cap.get(1) {
            keywords.insert(code.as_str().to_lowercase());
        }
    }

    // CamelCase/snake_case 용어
    let term_re =
        compile_watch_regex(NAMED_TERM_PATTERN).map_err(|e| format!("이름 용어 패턴 오류: {e}"))?;
    for cap in term_re.captures_iter(content) {
        if let Some(term) = cap.get(1) {
            keywords.insert(term.as_str().to_lowercase());
        }
    }

    Ok(keywords)
}

/// 파일이 스펙과 관련있는지 확인
fn file_matches_spec(file_path: &Path, keywords: &HashSet<String>) -> bool {
    // 파일 내용 읽기
    if let Ok(content) = fs::read_to_string(file_path) {
        let content_lower = content.to_lowercase();

        // 키워드 매칭 (3개 이상이면 관련 있음)
        let matches = keywords
            .iter()
            .filter(|kw| content_lower.contains(kw.as_str()))
            .count();

        return matches >= 2;
    }

    false
}

/// 제외 패턴 확인
fn should_ignore(path: &Path) -> bool {
    let ignored = [
        "node_modules",
        ".git",
        "target",
        "dist",
        "build",
        "__pycache__",
        ".pytest_cache",
        "vendor",
        ".cargo",
        ".next",
        ".nuxt",
        ".svelte-kit",
    ];

    path.components().any(|c| {
        if let std::path::Component::Normal(name) = c {
            if let Some(name_str) = name.to_str() {
                return ignored.contains(&name_str) || name_str.starts_with('.');
            }
        }
        false
    })
}

/// 코드 파일인지 확인
fn is_code_file(path: &Path) -> bool {
    let extensions = [
        "rs", "ts", "tsx", "js", "jsx", "py", "go", "java", "c", "cpp", "h", "hpp", "cs", "rb",
        "swift", "kt", "vue", "svelte", "md",
    ];

    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| extensions.contains(&ext))
        .unwrap_or(false)
}

/// 자동 영향 분석 실행
fn run_auto_analysis(file_path: &Path, verbose: bool) {
    let path_str = file_path.display().to_string();

    println!("    {} 영향 분석 실행 중...", "🔍".cyan());

    // impact file 실행
    let result = handle_impact(ImpactAction::File {
        path: path_str.clone(),
        reverse: true,
        verbose,
    });

    match result {
        Ok(_) => {
            println!("    {} 분석 완료", "✓".green());
        }
        Err(e) => {
            println!("    {} 분석 실패: {}", "✗".red(), e);
        }
    }
}

/// 감시 상태 확인
fn handle_watch_status() -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       👁️ Watch Status".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // 현재는 단일 프로세스이므로 간단한 상태만 표시
    println!(
        "\n  {} Watch 모드는 `gido watch start`로 시작합니다.",
        "ℹ".cyan()
    );
    println!("\n  사용법:");
    println!("    gido watch start                  # 기본 감시 (src/)");
    println!("    gido watch start . --auto-analyze # 자동 분석 활성화");
    println!("    gido watch start --spec user-auth # 특정 스펙 관련만");
    println!("    gido watch start --debounce 1000  # 1초 디바운스");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_ignore() {
        assert!(should_ignore(Path::new("node_modules/foo.js")));
        assert!(should_ignore(Path::new(".git/config")));
        assert!(should_ignore(Path::new("target/debug/gido")));
        assert!(!should_ignore(Path::new("src/main.rs")));
    }

    #[test]
    fn test_is_code_file() {
        assert!(is_code_file(Path::new("main.rs")));
        assert!(is_code_file(Path::new("app.tsx")));
        assert!(is_code_file(Path::new("script.py")));
        assert!(!is_code_file(Path::new("image.png")));
        assert!(!is_code_file(Path::new("data.json")));
    }

    #[test]
    fn compile_watch_regex_reports_invalid_patterns() {
        let err = compile_watch_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn extract_watch_keywords_reads_code_and_named_terms() {
        let keywords = extract_watch_keywords("`SessionStore` user_session OtherThing").unwrap();

        assert!(keywords.contains("sessionstore"));
        assert!(keywords.contains("user_session"));
        assert!(keywords.contains("otherthing"));
    }

    #[test]
    fn watch_spec_requirements_path_rejects_traversal_names() {
        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(watch_spec_requirements_path(spec_name).is_err());
        }
    }
}
