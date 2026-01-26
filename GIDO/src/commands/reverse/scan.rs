//! 코드 스캔 및 스펙 생성

use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::analyzers::{AnalyzerRegistry, FileAnalysis};
use crate::reverse::SpecGenerator;

use super::helpers::{is_excluded, save_spec_metadata};

/// 코드 스캔 핸들러
pub fn handle_scan(
    scan_path: &str,
    spec_name: Option<&str>,
    output_dir: Option<&str>,
    min_confidence: f64,
    use_english: bool,
    verbose: bool,
) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🔄 Reverse Engineering: Code → Spec".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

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
    let output_path = output_dir.map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(".specs").join("legacy"));

    println!("\n  {} 스캔 대상: {}", "📁".cyan(), scan_path);
    println!("  {} 스펙 이름: {}", "📜".cyan(), name);
    println!("  {} 출력 경로: {}", "📂".cyan(), output_path.display());
    println!("  {} 최소 신뢰도: {:.0}%", "📊".cyan(), min_confidence * 100.0);

    // 분석기 레지스트리 초기화
    let registry = AnalyzerRegistry::new();
    let supported_exts: Vec<_> = registry.supported_extensions();
    println!("  {} 지원 언어: {}", "🔧".cyan(), supported_exts.join(", "));

    println!("\n  {}", "스캔 중...".yellow());

    // 파일 수집
    let mut analyses: Vec<FileAnalysis> = Vec::new();
    let mut scanned_files = 0;
    let mut skipped_files = 0;

    for entry in WalkDir::new(path)
        .follow_links(true)
        .into_iter()
        .filter_entry(|e| !is_excluded(e.path()))
        .filter_map(|e| e.ok())
    {
        let file_path = entry.path();
        if !file_path.is_file() {
            continue;
        }

        // 분석기 확인
        if let Some(analyzer) = registry.get_analyzer(file_path) {
            match fs::read_to_string(file_path) {
                Ok(content) => {
                    match analyzer.analyze_file(file_path, &content) {
                        Ok(analysis) => {
                            if verbose {
                                println!("    {} {} ({} 함수, {} 구조체)",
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
                    }
                }
                Err(e) => {
                    if verbose {
                        println!("    {} {} - 읽기 실패: {}", "⚠".yellow(), file_path.display(), e);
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

    // 스펙 생성
    println!("\n  {}", "스펙 생성 중...".yellow());

    let mut generator = SpecGenerator::new()
        .with_min_confidence(min_confidence)
        .with_english(use_english);
    let spec = generator.generate(name, &analyses);

    // 감지된 프레임워크 표시
    let framework = generator.detected_framework();
    println!("\n  {} 감지된 프레임워크: {}", "🔍".cyan(), framework.display_name().green());

    println!("\n  {}", "생성 결과:".yellow());
    println!("    요구사항: {} 건", spec.requirements.len());
    println!("    전체 신뢰도: {:.1}%", spec.overall_confidence * 100.0);

    // 신뢰도별 분류
    let high = spec.requirements.iter().filter(|r| r.confidence >= 0.8).count();
    let medium = spec.requirements.iter().filter(|r| r.confidence >= 0.6 && r.confidence < 0.8).count();
    let low = spec.requirements.iter().filter(|r| r.confidence < 0.6).count();

    println!("    높은 신뢰도 (≥80%): {} 건", high);
    println!("    중간 신뢰도 (60-79%): {} 건", medium);
    println!("    낮은 신뢰도 (<60%): {} 건", low);

    // 출력 디렉토리 생성
    let spec_dir = output_path.join(name);
    fs::create_dir_all(&spec_dir)
        .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    // requirements.md 저장
    let markdown = generator.to_markdown(&spec);
    let req_path = spec_dir.join("requirements.md");
    fs::write(&req_path, &markdown)
        .map_err(|e| format!("파일 저장 실패: {}", e))?;

    // 메타데이터 저장
    save_spec_metadata(&spec_dir, &spec)?;

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("  {} 스펙 생성 완료!", "✅".green());
    println!("  {} {}", "📄".cyan(), req_path.display());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    // 다음 단계 안내
    println!("\n  {} 다음 단계:", "📋".cyan());
    println!("    1. gido reverse review {}   # 생성된 스펙 리뷰", name);
    println!("    2. gido reverse approve {}  # 스펙 승인", name);
    println!("    3. gido reverse finalize {} # 최종 확정", name);

    if spec.overall_confidence < 0.7 {
        println!("\n  {} 신뢰도가 낮습니다. 수동 리뷰를 권장합니다.", "⚠".yellow());
    }

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 스펙 정제".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:reverse refine {} 실행", name);
    println!("    → CLI가 추출한 {} 함수, {} 구조체 데이터를 AI가 분석", total_functions, total_structs);
    println!("    → EARS 형식으로 정교한 요구사항 재생성");
    println!("    → 도메인 로직 추론 및 비즈니스 규칙 추출");

    Ok(())
}
