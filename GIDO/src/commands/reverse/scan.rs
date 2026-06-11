//! 코드 스캔 및 스펙 생성

use chrono::Local;
use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::analyzers::{AnalyzerRegistry, FileAnalysis};
use crate::reverse::SpecGenerator;

use super::helpers::{
    is_excluded, output_spec_dir_path, print_ast_analysis_notice, safe_output_file_stem,
    save_spec_metadata,
};
use crate::commands::spec::templates::generate_constitution_md;

/// 코드 스캔 핸들러
#[allow(clippy::too_many_arguments)]
pub fn handle_scan(
    scan_path: &str,
    spec_name: Option<&str>,
    output_dir: Option<&str>,
    min_confidence: f64,
    use_english: bool,
    verbose: bool,
    // Phase 6: 새 옵션
    extract_only: bool,
    merge_mode: bool,
    show_domains: bool,
    detailed_confidence: bool,
) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!(
        "{}",
        "       🔄 Reverse Engineering: Code → Spec".cyan().bold()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // AST 분석 정당성 공지
    print_ast_analysis_notice();

    let path = Path::new(scan_path);
    if !path.exists() {
        return Err(format!("경로가 존재하지 않습니다: {}", scan_path));
    }

    // 스펙 이름 결정
    let name = spec_name.unwrap_or_else(|| {
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("legacy")
    });

    // 출력 디렉토리 설정
    let output_path = output_dir
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::gido_paths::specs_dir().join("legacy"));

    println!("\n  {} 스캔 대상: {}", "📁".cyan(), scan_path);
    println!("  {} 스펙 이름: {}", "📜".cyan(), name);
    println!("  {} 출력 경로: {}", "📂".cyan(), output_path.display());
    println!(
        "  {} 최소 신뢰도: {:.0}%",
        "📊".cyan(),
        min_confidence * 100.0
    );

    // 분석기 레지스트리 초기화
    let registry = AnalyzerRegistry::new();
    let supported_exts: Vec<_> = registry.supported_extensions();
    println!("  {} 지원 언어: {}", "🔧".cyan(), supported_exts.join(", "));

    println!("\n  {}", "스캔 중...".yellow());

    // 파일 수집
    let mut analyses: Vec<FileAnalysis> = Vec::new();
    let mut scanned_files = 0;
    let mut skipped_files = 0;

    for file_path in collect_scan_files(path, &registry) {
        // 분석기 확인
        if let Some(analyzer) = registry.get_analyzer(&file_path) {
            match fs::read_to_string(&file_path) {
                Ok(content) => match analyzer.analyze_file(&file_path, &content) {
                    Ok(analysis) => {
                        if verbose {
                            println!(
                                "    {} {} ({} 함수, {} 구조체)",
                                "✓".green(),
                                file_path.display(),
                                analysis.functions.len(),
                                analysis.structs.len()
                            );
                        }
                        analyses.push(analysis);
                        scanned_files += 1;
                    }
                    Err(e) => {
                        if verbose {
                            println!("    {} {} - {}", "⚠".yellow(), file_path.display(), e);
                        }
                        skipped_files += 1;
                    }
                },
                Err(e) => {
                    if verbose {
                        println!(
                            "    {} {} - 읽기 실패: {}",
                            "⚠".yellow(),
                            file_path.display(),
                            e
                        );
                    }
                    skipped_files += 1;
                }
            }
        }
    }

    println!("\n  {}", "스캔 결과:".yellow());
    println!("    분석된 파일: {} 개", scanned_files);
    println!("    스킵된 파일: {} 개", skipped_files);

    if analyses.is_empty() {
        return Err("분석할 수 있는 파일이 없습니다. 지원되는 언어: rs".to_string());
    }

    // 통계
    let total_functions: usize = analyses.iter().map(|a| a.functions.len()).sum();
    let total_structs: usize = analyses.iter().map(|a| a.structs.len()).sum();
    let total_traits: usize = analyses.iter().map(|a| a.traits.len()).sum();
    let total_enums: usize = analyses.iter().map(|a| a.enums.len()).sum();

    println!("\n  {}", "추출된 요소:".yellow());
    println!("    함수: {} 개", total_functions);
    println!("    구조체/클래스: {} 개", total_structs);
    println!("    트레이트/인터페이스: {} 개", total_traits);
    println!("    열거형: {} 개", total_enums);

    // Phase 6: 생성기 초기화 (도메인 감지 포함)
    let mut generator = SpecGenerator::new()
        .with_min_confidence(min_confidence)
        .with_english(use_english);

    // ========================================================================
    // Phase 6: Extract-Only 모드 (심볼만 추출)
    // ========================================================================
    if extract_only {
        println!("\n  {}", "심볼 추출 모드...".yellow());

        let extraction = generator.extract_symbols(name, &analyses);
        let json_output = extraction.to_json();

        // JSON 파일로 저장
        let json_stem = safe_output_file_stem(name, "symbols");
        let json_path = output_path.join(format!("{}-symbols.json", json_stem));
        fs::create_dir_all(&output_path).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
        fs::write(&json_path, &json_output).map_err(|e| format!("JSON 저장 실패: {}", e))?;

        println!(
            "\n{}",
            "═══════════════════════════════════════════════".cyan()
        );
        println!("  {} 심볼 추출 완료!", "✅".green());
        println!("  {} {}", "📄".cyan(), json_path.display());
        println!(
            "    총 {} 개 심볼 ({}개 파일)",
            extraction.total_symbols, extraction.file_count
        );
        println!(
            "{}",
            "═══════════════════════════════════════════════".cyan()
        );

        // 도메인 분포 표시
        println!("\n  {} 감지된 도메인:", "🔍".cyan());
        for (domain, count) in generator.detected_domains() {
            println!(
                "    {} {} : {} 파일",
                domain.icon(),
                domain.display_name(),
                count
            );
        }

        println!("\n  {} 다음 단계:", "📋".cyan());
        println!(
            "    gido reverse scan {} --name {}  # 스펙 생성",
            scan_path, name
        );

        return Ok(());
    }

    // ========================================================================
    // Phase 6: 도메인 표시 (--show-domains)
    // ========================================================================
    if show_domains {
        // 먼저 도메인 감지 실행
        generator.detect_domains(&analyses);

        println!("\n  {} 감지된 도메인:", "🔍".cyan());
        println!("  {}", "─".repeat(40));
        for (domain, count) in generator.detected_domains() {
            let percentage = (count as f64 / analyses.len() as f64) * 100.0;
            println!(
                "    {} {:<25} {:>3} 파일 ({:.1}%)",
                domain.icon(),
                domain.display_name(),
                count,
                percentage
            );
        }

        let primary = generator.primary_domain();
        println!(
            "\n  {} 주요 도메인: {} {}",
            "🎯".cyan(),
            primary.icon(),
            primary.display_name()
        );
    }

    // 스펙 생성
    println!("\n  {}", "스펙 생성 중...".yellow());
    let spec = generator.generate(name, &analyses);

    // 감지된 프레임워크 및 필터링 통계 표시
    let framework = generator.detected_framework();
    let skipped = generator.skipped_count();
    println!("\n  {} 프레임워크 감지:", "🔍".cyan());
    println!("    사용 프레임워크: {}", framework.display_name().green());
    if skipped > 0 {
        println!(
            "    필터링된 보일러플레이트: {} 건 ({})",
            skipped,
            "프레임워크 기본 코드 제외".yellow()
        );
    }

    // ========================================================================
    // Phase 6: Merge 모드 (기존 스펙과 병합)
    // ========================================================================
    let spec_dir = output_spec_dir_path(&output_path, name)?;

    let final_spec = if merge_mode {
        let existing_spec_path = spec_dir.join("metadata.json");
        if existing_spec_path.exists() {
            println!("\n  {} 기존 스펙과 병합 중...", "🔀".cyan());

            // 기존 스펙 로드 (간단한 파싱)
            if let Ok(meta_content) = fs::read_to_string(&existing_spec_path) {
                // 기존 요구사항 수 파싱
                let existing_count: usize = meta_content
                    .lines()
                    .find(|l| l.contains("\"requirements_count\""))
                    .and_then(|l| l.split(':').nth(1))
                    .and_then(|v| v.trim().trim_matches(&[',', ' '][..]).parse().ok())
                    .unwrap_or(0);

                let new_count = spec.requirements.len();
                let added = new_count.saturating_sub(existing_count);

                println!("    기존 요구사항: {} 건", existing_count);
                println!("    새로 추가: {} 건", added);
                println!("    총 요구사항: {} 건", new_count);
            }
        } else {
            println!("\n  {} 기존 스펙 없음, 새로 생성합니다.", "ℹ".blue());
        }
        spec
    } else {
        spec
    };

    // Phase 6: 도메인별 요구사항 분류 표시 (final_spec 생성 후)
    if show_domains {
        println!("\n  {} 도메인별 요구사항:", "📊".cyan());
        for group in generator.group_by_domain(&final_spec) {
            if !group.requirements.is_empty() {
                println!(
                    "    {} {} : {} 건",
                    group.domain.icon(),
                    group.domain.display_name(),
                    group.requirements.len()
                );
            }
        }
    }

    println!("\n  {}", "생성 결과:".yellow());
    println!("    요구사항: {} 건", final_spec.requirements.len());
    println!(
        "    전체 신뢰도: {:.1}%",
        final_spec.overall_confidence * 100.0
    );

    // 신뢰도별 분류
    let high = final_spec
        .requirements
        .iter()
        .filter(|r| r.confidence >= 0.8)
        .count();
    let medium = final_spec
        .requirements
        .iter()
        .filter(|r| r.confidence >= 0.6 && r.confidence < 0.8)
        .count();
    let low = final_spec
        .requirements
        .iter()
        .filter(|r| r.confidence < 0.6)
        .count();

    println!("    높은 신뢰도 (≥80%): {} 건", high);
    println!("    중간 신뢰도 (60-79%): {} 건", medium);
    println!("    낮은 신뢰도 (<60%): {} 건", low);

    // Phase 6: 상세 신뢰도 표시
    if detailed_confidence && verbose {
        println!("\n  {} 상세 신뢰도 (샘플):", "📈".cyan());
        println!("    {}", "─".repeat(50));
        for (i, req) in final_spec.requirements.iter().take(5).enumerate() {
            println!(
                "    {}. {} ({:.0}%)",
                i + 1,
                req.source.element_name,
                req.confidence * 100.0
            );
            println!("       └─ {}", req.id);
        }
        if final_spec.requirements.len() > 5 {
            println!("    ... 외 {} 건", final_spec.requirements.len() - 5);
        }
    }

    // 출력 디렉토리 생성
    fs::create_dir_all(&spec_dir).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    // GIDO 템플릿 형식의 4개 파일 생성
    println!("\n  {}", "템플릿 파일 생성 중...".yellow());

    // 1. requirements.md
    let req_markdown = generator.to_markdown(&final_spec);
    let req_path = spec_dir.join("requirements.md");
    fs::write(&req_path, &req_markdown).map_err(|e| format!("requirements.md 저장 실패: {}", e))?;
    println!("    {} requirements.md", "✓".green());

    // 2. design.md
    let design_markdown = generator.to_design_markdown(&final_spec);
    let design_path = spec_dir.join("design.md");
    fs::write(&design_path, &design_markdown).map_err(|e| format!("design.md 저장 실패: {}", e))?;
    println!("    {} design.md", "✓".green());

    // 3. tasks.md
    let tasks_markdown = generator.to_tasks_markdown(&final_spec);
    let tasks_path = spec_dir.join("tasks.md");
    fs::write(&tasks_path, &tasks_markdown).map_err(|e| format!("tasks.md 저장 실패: {}", e))?;
    println!("    {} tasks.md", "✓".green());

    // 4. acceptance.md
    let acceptance_markdown = generator.to_acceptance_markdown(&final_spec);
    let acceptance_path = spec_dir.join("acceptance.md");
    fs::write(&acceptance_path, &acceptance_markdown)
        .map_err(|e| format!("acceptance.md 저장 실패: {}", e))?;
    println!("    {} acceptance.md", "✓".green());

    // 5. constitution.md (K-SPEC-004: 헌법 준수 요구사항 포함)
    let date = Local::now().format("%Y-%m-%d").to_string();
    let constitution_markdown = generate_constitution_md(name, &date);
    let constitution_path = spec_dir.join("constitution.md");
    fs::write(&constitution_path, &constitution_markdown)
        .map_err(|e| format!("constitution.md 저장 실패: {}", e))?;
    println!("    {} constitution.md", "✓".green());

    // 메타데이터 저장
    save_spec_metadata(&spec_dir, &final_spec)?;

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("  {} GIDO 템플릿 형식 스펙 생성 완료!", "✅".green());
    println!("  {} {}/", "📂".cyan(), spec_dir.display());
    println!("    ├── requirements.md  (요구사항)");
    println!("    ├── design.md        (설계)");
    println!("    ├── tasks.md         (태스크)");
    println!("    ├── acceptance.md    (인수 조건)");
    println!("    └── constitution.md  (헌법 준수)");
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // 다음 단계 안내
    println!("\n  {} 다음 단계:", "📋".cyan());
    println!("    1. gido reverse review {}   # 생성된 스펙 리뷰", name);
    println!("    2. gido reverse approve {}  # 스펙 승인", name);
    println!("    3. gido reverse finalize {} # 최종 확정", name);

    if final_spec.overall_confidence < 0.7 {
        println!(
            "\n  {} 신뢰도가 낮습니다. 수동 리뷰를 권장합니다.",
            "⚠".yellow()
        );
    }

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 스펙 정제".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:reverse refine {} 실행", name);
    println!(
        "    → CLI가 추출한 {} 함수, {} 구조체 데이터를 AI가 분석",
        total_functions, total_structs
    );
    println!("    → EARS 형식으로 정교한 요구사항 재생성");
    println!("    → 도메인 로직 추론 및 비즈니스 규칙 추출");

    Ok(())
}

fn collect_scan_files(path: &Path, registry: &AnalyzerRegistry) -> Vec<PathBuf> {
    WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| !is_excluded(entry.path()))
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let file_path = entry.path();
            if file_path.is_file() && registry.get_analyzer(file_path).is_some() {
                Some(file_path.to_path_buf())
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn collect_scan_files_does_not_follow_symlinked_directories() {
        let dir = tempfile::tempdir().expect("temp dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::fs::write(dir.path().join("local.rs"), "pub fn local() {}\n").expect("local file");
        std::fs::write(outside.path().join("outside.rs"), "pub fn outside() {}\n")
            .expect("outside file");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("linked")).expect("symlink dir");

        let registry = AnalyzerRegistry::new();
        let files = collect_scan_files(dir.path(), &registry);

        assert_eq!(files, vec![dir.path().join("local.rs")]);
    }
}
