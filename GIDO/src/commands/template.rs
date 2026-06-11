//! Template - 템플릿 동기화 모듈
//!
//! 메인 템플릿과 샘플 템플릿 간 동기화를 관리합니다.
//!
//! 서브커맨드:
//! - sync: 메인 템플릿 변경사항을 샘플 템플릿에 동기화
//! - check: 동기화 상태 확인 (변경 없음)
//! - list: 템플릿 목록 조회

use clap::Subcommand;
use colored::Colorize;
use regex::Regex;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::commands::spec::helpers::safe_spec_dir_path;

/// Template 액션
#[derive(Subcommand, Clone)]
pub enum TemplateAction {
    /// 메인 템플릿 → 샘플 템플릿 동기화
    Sync {
        /// 특정 샘플 템플릿만 동기화
        name: Option<String>,

        /// 변경 없이 미리보기만
        #[arg(long)]
        dry_run: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 동기화 상태 확인
    Check {
        /// 특정 샘플 템플릿만 확인
        name: Option<String>,

        /// JSON 형식 출력
        #[arg(long)]
        json: bool,
    },
    /// 템플릿 목록 조회
    List {
        /// 상세 정보 포함
        #[arg(short, long)]
        verbose: bool,
    },
    /// 템플릿을 외부 디렉토리로 내보내기
    Export {
        /// 내보낼 디렉토리 경로
        #[arg(short, long, default_value = "./exported-templates")]
        output: String,

        /// 특정 템플릿만 내보내기 (샘플 이름)
        name: Option<String>,

        /// 메인 템플릿만 내보내기
        #[arg(long)]
        main_only: bool,

        /// 샘플 템플릿만 내보내기
        #[arg(long)]
        samples_only: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
}

/// 동기화 상태
#[derive(Debug, Clone, Serialize)]
struct SyncStatus {
    template_name: String,
    file_name: String,
    status: SyncState,
    details: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum SyncState {
    Ok,
    Outdated,
    Missing,
    Error,
}

/// Template 명령어 핸들러
pub fn handle_template(action: TemplateAction) -> Result<(), String> {
    match action {
        TemplateAction::Sync {
            name,
            dry_run,
            verbose,
        } => handle_sync(name.as_deref(), dry_run, verbose),
        TemplateAction::Check { name, json } => handle_check(name.as_deref(), json),
        TemplateAction::List { verbose } => handle_list(verbose),
        TemplateAction::Export {
            output,
            name,
            main_only,
            samples_only,
            verbose,
        } => handle_export(&output, name.as_deref(), main_only, samples_only, verbose),
    }
}

/// 템플릿 디렉토리 찾기
fn find_template_dir() -> Result<PathBuf, String> {
    let paths = [
        crate::gido_paths::templates_dir(),
        PathBuf::from("GIDO/.gido/templates"),
    ];

    for path in paths {
        if path.exists() {
            return Ok(path);
        }
    }

    Err(format!(
        "템플릿 디렉토리를 찾을 수 없습니다. ({})",
        crate::gido_paths::templates_dir().display()
    ))
}

/// 메인 템플릿 파일 목록
fn get_main_templates(template_dir: &Path) -> Vec<String> {
    vec![
        "requirements.md".to_string(),
        "design.md".to_string(),
        "tasks.md".to_string(),
        "acceptance.md".to_string(),
    ]
    .into_iter()
    .filter(|f| template_dir.join(f).exists())
    .collect()
}

/// 샘플 템플릿 디렉토리 목록
fn get_sample_dirs(template_dir: &Path) -> Result<Vec<String>, String> {
    let mut samples = Vec::new();

    if let Ok(entries) = fs::read_dir(template_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_dir() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    // README, _template 등 제외
                    if !name.starts_with('_') && !name.starts_with('.') {
                        // requirements.md가 있는 디렉토리만
                        if path.join("requirements.md").exists() {
                            samples.push(name.to_string());
                        }
                    }
                }
            }
        }
    }

    samples.sort();
    Ok(samples)
}

fn safe_template_sample_dir(base: &Path, sample_name: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(base, sample_name)
        .map_err(|_| format!("유효하지 않은 샘플 템플릿 이름입니다: {}", sample_name))
}

fn template_sample_names(template_dir: &Path, name: Option<&str>) -> Result<Vec<String>, String> {
    if let Some(sample_name) = name {
        safe_template_sample_dir(template_dir, sample_name)?;
        Ok(vec![sample_name.to_string()])
    } else {
        get_sample_dirs(template_dir)
    }
}

/// 프론트매터 파싱
/// 템플릿 형식: # Title\n\n---\nyaml\n---\nbody
/// Windows(\r\n)와 Unix(\n) 줄바꿈 모두 지원
fn parse_frontmatter(content: &str) -> Option<(String, String)> {
    // 줄바꿈 정규화 (Windows → Unix)
    let normalized = content.replace("\r\n", "\n");

    // 표준 프론트매터 (---로 시작)
    if let Some(rest) = normalized.strip_prefix("---") {
        if let Some(end) = rest.find("\n---") {
            let yaml = rest[..end].trim_start_matches('\n');
            let body = &rest[end + 4..];
            return Some((yaml.to_string(), body.to_string()));
        }
    }

    // GIDO 템플릿 형식: # Title\n\n---\nyaml\n---\nbody
    if let Some(start) = normalized.find("\n---\n") {
        let after_first = &normalized[start + 5..];
        if let Some(end) = after_first.find("\n---") {
            let yaml = &after_first[..end];
            let body = &after_first[end + 4..];
            return Some((yaml.to_string(), body.to_string()));
        }
    }

    None
}

/// 프론트매터에 requirements 테이블이 있는지 확인
fn has_requirements_table(yaml: &str) -> bool {
    yaml.contains("requirements:")
}

/// 메인 템플릿에서 requirements 테이블 구조 추출
fn extract_requirements_structure(yaml: &str) -> Option<Vec<String>> {
    let re = Regex::new(r"requirements:\s*\n((?:\s+\w+:\s*\n(?:\s+-[^\n]+\n)*)+)").ok()?;

    if let Some(cap) = re.captures(yaml) {
        let section = &cap[1];
        let category_re = Regex::new(r"^\s+(\w+):").ok()?;

        let categories: Vec<String> = section
            .lines()
            .filter_map(|line| category_re.captures(line).map(|c| c[1].to_string()))
            .collect();

        if !categories.is_empty() {
            return Some(categories);
        }
    }

    None
}

/// 동기화 상태 확인
fn check_sync_status(template_dir: &Path, sample_name: &str, main_template: &str) -> SyncStatus {
    let sample_path = match safe_template_sample_dir(template_dir, sample_name) {
        Ok(path) => path.join(main_template),
        Err(e) => {
            return SyncStatus {
                template_name: sample_name.to_string(),
                file_name: main_template.to_string(),
                status: SyncState::Error,
                details: vec![e],
            };
        }
    };
    let main_path = template_dir.join(main_template);

    if !sample_path.exists() {
        return SyncStatus {
            template_name: sample_name.to_string(),
            file_name: main_template.to_string(),
            status: SyncState::Missing,
            details: vec!["파일 없음".to_string()],
        };
    }

    let sample_content = match fs::read_to_string(&sample_path) {
        Ok(c) => c,
        Err(e) => {
            return SyncStatus {
                template_name: sample_name.to_string(),
                file_name: main_template.to_string(),
                status: SyncState::Error,
                details: vec![format!("읽기 실패: {}", e)],
            };
        }
    };

    let main_content = match fs::read_to_string(&main_path) {
        Ok(c) => c,
        Err(e) => {
            return SyncStatus {
                template_name: sample_name.to_string(),
                file_name: main_template.to_string(),
                status: SyncState::Error,
                details: vec![format!("메인 템플릿 읽기 실패: {}", e)],
            };
        }
    };

    let mut details = Vec::new();
    let mut is_outdated = false;

    // 프론트매터 비교
    if let (Some((main_yaml, _)), Some((sample_yaml, _))) = (
        parse_frontmatter(&main_content),
        parse_frontmatter(&sample_content),
    ) {
        // requirements 테이블 존재 여부
        if has_requirements_table(&main_yaml) && !has_requirements_table(&sample_yaml) {
            is_outdated = true;
            details.push("requirements 테이블 누락".to_string());
        }

        // 티어 아이콘 확인 (🟢 vs ✅)
        if sample_content.contains("✅") && main_content.contains("🟢") {
            is_outdated = true;
            details.push("MVP 아이콘 불일치 (✅ → 🟢)".to_string());
        }
    } else if parse_frontmatter(&sample_content).is_none() {
        is_outdated = true;
        details.push("프론트매터 없음".to_string());
    }

    SyncStatus {
        template_name: sample_name.to_string(),
        file_name: main_template.to_string(),
        status: if is_outdated {
            SyncState::Outdated
        } else {
            SyncState::Ok
        },
        details,
    }
}

/// 동기화 핸들러
fn handle_sync(name: Option<&str>, dry_run: bool, verbose: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔄 템플릿 동기화".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let template_dir = find_template_dir()?;
    println!(
        "  {} 템플릿 디렉토리: {}",
        "📁".cyan(),
        template_dir.display()
    );

    let main_templates = get_main_templates(&template_dir);
    let samples = template_sample_names(&template_dir, name)?;

    if samples.is_empty() {
        println!("\n  {} 샘플 템플릿이 없습니다.", "ℹ️".blue());
        return Ok(());
    }

    println!("  {} 메인 템플릿: {} 개", "📜".cyan(), main_templates.len());
    println!("  {} 샘플 템플릿: {} 개", "📂".cyan(), samples.len());

    if dry_run {
        println!("\n  {} 미리보기 모드 (변경 없음)", "🔍".yellow());
    }

    let mut sync_count = 0;
    let mut skip_count = 0;
    let mut error_count = 0;

    for sample in &samples {
        for main_template in &main_templates {
            let status = check_sync_status(&template_dir, sample, main_template);

            match status.status {
                SyncState::Ok => {
                    skip_count += 1;
                    if verbose {
                        println!("  {} {}/{} - 동기화됨", "✅".green(), sample, main_template);
                    }
                }
                SyncState::Outdated => {
                    if dry_run {
                        println!(
                            "  {} {}/{} - 업데이트 필요",
                            "⚠️".yellow(),
                            sample,
                            main_template
                        );
                        for detail in &status.details {
                            println!("      └─ {}", detail.dimmed());
                        }
                    } else {
                        // 실제 동기화 수행
                        match apply_sync(&template_dir, sample, main_template, &status.details) {
                            Ok(_) => {
                                sync_count += 1;
                                println!(
                                    "  {} {}/{} - 업데이트됨",
                                    "✅".green(),
                                    sample,
                                    main_template
                                );
                            }
                            Err(e) => {
                                error_count += 1;
                                println!(
                                    "  {} {}/{} - 실패: {}",
                                    "❌".red(),
                                    sample,
                                    main_template,
                                    e
                                );
                            }
                        }
                    }
                }
                SyncState::Missing => {
                    skip_count += 1;
                    if verbose {
                        println!(
                            "  {} {}/{} - 파일 없음 (건너뜀)",
                            "⏭️".dimmed(),
                            sample,
                            main_template
                        );
                    }
                }
                SyncState::Error => {
                    error_count += 1;
                    println!("  {} {}/{} - 오류", "❌".red(), sample, main_template);
                    for detail in &status.details {
                        println!("      └─ {}", detail.red());
                    }
                }
            }
        }
    }

    // 결과 요약
    println!("\n  {}", "📊 동기화 결과".yellow());
    println!("  {}", "─".repeat(40));

    if dry_run {
        let outdated: usize = samples
            .iter()
            .flat_map(|s| main_templates.iter().map(move |m| (s, m)))
            .filter(|(s, m)| check_sync_status(&template_dir, s, m).status == SyncState::Outdated)
            .count();

        println!("    {} 업데이트 필요: {} 개", "⚠️".yellow(), outdated);
        println!("    {} 동기화됨: {} 개", "✅".green(), skip_count);

        if outdated > 0 {
            println!("\n  {}", "💡 동기화 실행".yellow());
            println!("  {}", "─".repeat(40));
            println!("    gido template sync");
        }
    } else {
        println!("    {} 업데이트됨: {} 개", "✅".green(), sync_count);
        println!("    {} 건너뜀: {} 개", "⏭️".dimmed(), skip_count);
        if error_count > 0 {
            println!("    {} 오류: {} 개", "❌".red(), error_count);
        }
    }

    Ok(())
}

/// 실제 동기화 적용
fn apply_sync(
    template_dir: &Path,
    sample_name: &str,
    main_template: &str,
    issues: &[String],
) -> Result<(), String> {
    let sample_path = safe_template_sample_dir(template_dir, sample_name)?.join(main_template);
    let main_path = template_dir.join(main_template);

    let mut sample_content =
        fs::read_to_string(&sample_path).map_err(|e| format!("읽기 실패: {}", e))?;
    let main_content =
        fs::read_to_string(&main_path).map_err(|e| format!("메인 템플릿 읽기 실패: {}", e))?;

    for issue in issues {
        if issue.contains("MVP 아이콘 불일치") {
            // ✅ → 🟢 변환
            sample_content = sample_content.replace("✅", "🟢");
        }

        if issue.contains("requirements 테이블 누락") {
            // 프론트매터에 requirements 테이블 추가
            if let (Some((_main_yaml, _)), Some((sample_yaml, sample_body))) = (
                parse_frontmatter(&main_content),
                parse_frontmatter(&sample_content),
            ) {
                // 메인 템플릿의 requirements 구조 참고하여 샘플에 추가
                // 여기서는 기본 구조만 삽입
                if let Some(new_yaml) = add_requirements_table_to_yaml(&sample_yaml, sample_name) {
                    sample_content = format!("---\n{}\n---{}", new_yaml, sample_body);
                }
            }
        }
    }

    // 파일 저장
    fs::write(&sample_path, sample_content).map_err(|e| format!("저장 실패: {}", e))?;

    Ok(())
}

/// YAML에 requirements 테이블 추가
fn add_requirements_table_to_yaml(yaml: &str, _sample_name: &str) -> Option<String> {
    // updated_at 라인 다음에 requirements 블록 삽입
    let re = Regex::new(r#"(updated_at:\s*"[^"]+"\s*\n)"#).ok()?;

    let requirements_block = r#"
# 자동화용 요구사항 테이블
requirements:
  functional:
    - { id: G-SFR-001, tier: MVP, priority: MUST, status: pending }
  constraint:
    - { id: G-COR-CONST-001, tier: MVP, priority: MUST, status: pending }

# 메타데이터
"#;

    if re.is_match(yaml) {
        let result = re.replace(yaml, |caps: &regex::Captures| {
            format!("{}{}", &caps[1], requirements_block)
        });
        Some(result.to_string())
    } else {
        // 단순 삽입
        Some(format!("{}{}", yaml, requirements_block))
    }
}

/// 상태 확인 핸들러
fn handle_check(name: Option<&str>, json: bool) -> Result<(), String> {
    if !json {
        println!(
            "\n{}",
            "═══════════════════════════════════════════════".cyan()
        );
        println!("{}", "       🔍 템플릿 동기화 상태".cyan().bold());
        println!(
            "{}",
            "═══════════════════════════════════════════════".cyan()
        );
    }

    let template_dir = find_template_dir()?;
    let main_templates = get_main_templates(&template_dir);
    let samples = template_sample_names(&template_dir, name)?;

    let mut all_status: Vec<SyncStatus> = Vec::new();

    for sample in &samples {
        for main_template in &main_templates {
            let status = check_sync_status(&template_dir, sample, main_template);
            all_status.push(status);
        }
    }

    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&all_status)
                .map_err(|e| format!("JSON 변환 실패: {}", e))?
        );
        return Ok(());
    }

    let ok_count = all_status
        .iter()
        .filter(|s| s.status == SyncState::Ok)
        .count();
    let outdated_count = all_status
        .iter()
        .filter(|s| s.status == SyncState::Outdated)
        .count();
    let missing_count = all_status
        .iter()
        .filter(|s| s.status == SyncState::Missing)
        .count();
    let error_count = all_status
        .iter()
        .filter(|s| s.status == SyncState::Error)
        .count();

    println!("\n  {}", "📊 상태 요약".yellow());
    println!("  {}", "─".repeat(40));
    println!("    {} 동기화됨: {} 개", "✅".green(), ok_count);
    println!("    {} 업데이트 필요: {} 개", "⚠️".yellow(), outdated_count);
    println!("    {} 파일 없음: {} 개", "⏭️".dimmed(), missing_count);
    if error_count > 0 {
        println!("    {} 오류: {} 개", "❌".red(), error_count);
    }

    // 업데이트 필요한 항목 표시
    if outdated_count > 0 {
        println!("\n  {}", "⚠️ 업데이트 필요".yellow());
        println!("  {}", "─".repeat(40));

        for status in all_status
            .iter()
            .filter(|s| s.status == SyncState::Outdated)
        {
            println!("    • {}/{}", status.template_name, status.file_name);
            for detail in &status.details {
                println!("      └─ {}", detail.dimmed());
            }
        }

        println!("\n  {}", "💡 동기화 실행".yellow());
        println!("  {}", "─".repeat(40));
        println!("    gido template sync");
    }

    Ok(())
}

/// 목록 핸들러
fn handle_list(verbose: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📜 템플릿 목록".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let template_dir = find_template_dir()?;
    println!("  {} 디렉토리: {}", "📁".cyan(), template_dir.display());

    let main_templates = get_main_templates(&template_dir);
    let samples = get_sample_dirs(&template_dir)?;

    println!("\n  {}", "📜 메인 템플릿".yellow());
    println!("  {}", "─".repeat(40));
    for t in &main_templates {
        let path = template_dir.join(t);
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        println!("    • {} ({}KB)", t, size / 1024);
    }

    println!("\n  {}", "📂 샘플 템플릿".yellow());
    println!("  {}", "─".repeat(40));

    for sample in &samples {
        let sample_path = template_dir.join(sample);
        let files: Vec<_> = main_templates
            .iter()
            .filter(|t| sample_path.join(t).exists())
            .cloned()
            .collect();

        println!("    {} {}/", "📁".blue(), sample);

        if verbose {
            for f in &files {
                let file_path = sample_path.join(f);
                let size = fs::metadata(&file_path).map(|m| m.len()).unwrap_or(0);
                println!("        └─ {} ({}KB)", f, size / 1024);
            }
        } else {
            println!("        └─ {} 파일", files.len());
        }
    }

    println!("\n  {}", "📊 통계".yellow());
    println!("  {}", "─".repeat(40));
    println!("    메인 템플릿: {} 개", main_templates.len());
    println!("    샘플 템플릿: {} 개", samples.len());

    Ok(())
}

/// 내보내기 핸들러
fn handle_export(
    output: &str,
    name: Option<&str>,
    main_only: bool,
    samples_only: bool,
    verbose: bool,
) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📤 템플릿 내보내기".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let template_dir = find_template_dir()?;
    let output_path = PathBuf::from(output);

    // 출력 디렉토리 생성
    if !output_path.exists() {
        fs::create_dir_all(&output_path).map_err(|e| format!("출력 디렉토리 생성 실패: {}", e))?;
        println!(
            "  {} 출력 디렉토리 생성: {}",
            "📁".green(),
            output_path.display()
        );
    }

    let main_templates = get_main_templates(&template_dir);
    let samples = template_sample_names(&template_dir, name)?;

    println!("  {} 소스: {}", "📁".cyan(), template_dir.display());
    println!("  {} 대상: {}", "📤".cyan(), output_path.display());

    let mut exported_count = 0;
    let mut error_count = 0;

    // 메인 템플릿 내보내기
    if !samples_only {
        println!("\n  {}", "📜 메인 템플릿 내보내기".yellow());
        println!("  {}", "─".repeat(40));

        for t in &main_templates {
            let src = template_dir.join(t);
            let dst = output_path.join(t);

            match fs::copy(&src, &dst) {
                Ok(_) => {
                    exported_count += 1;
                    if verbose {
                        println!("    {} {}", "✅".green(), t);
                    }
                }
                Err(e) => {
                    error_count += 1;
                    println!("    {} {} - {}", "❌".red(), t, e);
                }
            }
        }

        if !verbose {
            println!(
                "    {} {} 파일 내보내기 완료",
                "✅".green(),
                main_templates.len()
            );
        }

        // README도 복사
        let readme_src = template_dir.join("README.md");
        if readme_src.exists() {
            let readme_dst = output_path.join("README.md");
            if fs::copy(&readme_src, &readme_dst).is_ok() {
                exported_count += 1;
                if verbose {
                    println!("    {} README.md", "✅".green());
                }
            }
        }
    }

    // 샘플 템플릿 내보내기
    if !main_only && !samples.is_empty() {
        println!("\n  {}", "📂 샘플 템플릿 내보내기".yellow());
        println!("  {}", "─".repeat(40));

        for sample in &samples {
            let sample_src = safe_template_sample_dir(&template_dir, sample)?;
            let sample_dst = safe_template_sample_dir(&output_path, sample)?;

            // 샘플 디렉토리 생성
            if !sample_dst.exists() {
                if let Err(e) = fs::create_dir_all(&sample_dst) {
                    error_count += 1;
                    println!("    {} {}/ - 디렉토리 생성 실패: {}", "❌".red(), sample, e);
                    continue;
                }
            }

            let mut sample_exported = 0;

            // 샘플 디렉토리 내 모든 파일 복사
            if let Ok(entries) = fs::read_dir(&sample_src) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_file() {
                        if let Some(filename) = path.file_name() {
                            let dst_file = sample_dst.join(filename);
                            match fs::copy(&path, &dst_file) {
                                Ok(_) => {
                                    exported_count += 1;
                                    sample_exported += 1;
                                }
                                Err(e) => {
                                    error_count += 1;
                                    if verbose {
                                        println!("      {} {:?} - {}", "❌".red(), filename, e);
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if verbose {
                println!("    {} {}/ ({} 파일)", "📁".blue(), sample, sample_exported);
            }
        }

        if !verbose {
            println!("    {} {} 샘플 내보내기 완료", "✅".green(), samples.len());
        }
    }

    // 결과 요약
    println!("\n  {}", "📊 내보내기 결과".yellow());
    println!("  {}", "─".repeat(40));
    println!("    {} 내보낸 파일: {} 개", "✅".green(), exported_count);
    if error_count > 0 {
        println!("    {} 오류: {} 개", "❌".red(), error_count);
    }
    println!(
        "\n    {} 경로: {}",
        "📤".cyan(),
        output_path.canonicalize().unwrap_or(output_path).display()
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_template_sample_dir_rejects_traversal_names() {
        let dir = tempfile::tempdir().unwrap();

        for sample_name in ["", "../outside", "sample/../../outside", "/tmp/outside"] {
            assert!(safe_template_sample_dir(dir.path(), sample_name).is_err());
        }
    }
}
