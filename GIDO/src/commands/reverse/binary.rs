//! 바이너리 분석

use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::analyzers::{
    BinaryAnalyzer, GraphGenerator, PdfConverter, ReportGenerator, RizinAnalyzer,
};
use crate::reverse::SpecGenerator;

use super::advanced::{handle_cfg_generation, handle_disassembly, handle_hexdump, handle_xrefs};
use super::helpers::{
    output_spec_dir_path, print_ast_analysis_notice, save_spec_metadata, truncate_str,
};

/// 바이너리 분석 핸들러
#[allow(clippy::too_many_arguments)]
pub fn handle_binary(
    file_path: &str,
    spec_name: Option<&str>,
    output_dir: Option<&str>,
    show_strings: bool,
    show_imports: bool,
    show_exports: bool,
    show_sections: bool,
    generate_graph: bool,
    generate_pdf: bool,
    verbose: bool,
    // Phase 5.5 새 파라미터
    use_rizin: bool,
    no_rizin: bool,
    cfg_target: Option<&str>,
    disasm_addr: Option<&str>,
    hexdump_spec: Option<&str>,
    xrefs_addr: Option<&str>,
    output_format: &str,
) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!(
        "{}",
        "       🔬 Binary Analysis (ELF/PE/Mach-O)".cyan().bold()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // AST analysis legitimacy notice
    print_ast_analysis_notice();

    let path = Path::new(file_path);
    if !path.exists() {
        return Err(format!("파일이 존재하지 않습니다: {}", file_path));
    }

    // 스펙 이름 결정
    let name = spec_name.unwrap_or_else(|| {
        path.file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or("binary")
    });

    println!("\n  {} 분석 대상: {}", "🔍".cyan(), file_path);

    // 바이너리 분석
    let analyzer = BinaryAnalyzer::new();
    let analysis = analyzer
        .analyze(path)
        .map_err(|e| format!("바이너리 분석 실패: {}", e))?;

    // 기본 정보 출력
    println!("\n  {}", "바이너리 정보:".yellow());
    println!("    포맷: {}", analysis.format);
    println!(
        "    아키텍처: {} ({}bit)",
        analysis.architecture,
        if analysis.is_64bit { 64 } else { 32 }
    );
    println!("    엔트리 포인트: 0x{:x}", analysis.entry_point);

    // 섹션 정보
    if show_sections {
        println!("\n  {}", "섹션 정보:".yellow());
        println!(
            "    {:<20} {:>12} {:>12} {:>5} {:>5}",
            "이름", "주소", "크기", "실행", "쓰기"
        );
        println!("    {}", "─".repeat(60));
        for section in &analysis.sections {
            println!(
                "    {:<20} 0x{:>10x} {:>10} KB   {}   {}",
                truncate_str(&section.name, 20),
                section.address,
                section.size / 1024,
                if section.is_executable { "✓" } else { "-" },
                if section.is_writable { "✓" } else { "-" }
            );
        }
    }

    // 임포트 정보
    if show_imports && !analysis.imports.is_empty() {
        println!("\n  {}", "임포트 함수:".yellow());
        for (i, import) in analysis.imports.iter().enumerate() {
            if verbose || i < 20 {
                println!("    {} → {}", import.module.dimmed(), import.name);
            }
        }
        if !verbose && analysis.imports.len() > 20 {
            println!(
                "    {} ... 외 {} 개 (--verbose로 전체 보기)",
                "".dimmed(),
                analysis.imports.len() - 20
            );
        }
    }

    // 익스포트 정보
    if show_exports && !analysis.exports.is_empty() {
        println!("\n  {}", "익스포트 함수:".yellow());
        for (i, export) in analysis.exports.iter().enumerate() {
            if verbose || i < 20 {
                println!("    {}", export);
            }
        }
        if !verbose && analysis.exports.len() > 20 {
            println!(
                "    {} ... 외 {} 개",
                "".dimmed(),
                analysis.exports.len() - 20
            );
        }
    }

    // 문자열 정보
    if show_strings && !analysis.strings.is_empty() {
        println!("\n  {}", "추출된 문자열:".yellow());
        let interesting_strings: Vec<_> = analysis
            .strings
            .iter()
            .filter(|s| s.value.len() >= 6 && !s.value.chars().all(|c| c.is_ascii_digit()))
            .take(if verbose { 100 } else { 30 })
            .collect();

        for s in &interesting_strings {
            let display = if s.value.len() > 60 {
                format!("{}...", &s.value[..57])
            } else {
                s.value.clone()
            };
            println!("    0x{:08x} │ {}", s.address, display);
        }

        if analysis.strings.len() > interesting_strings.len() {
            println!(
                "    {} 전체 {} 개 중 {} 개 표시",
                "".dimmed(),
                analysis.strings.len(),
                interesting_strings.len()
            );
        }
    }

    // 함수 목록
    if !analysis.functions.is_empty() {
        println!("\n  {}", "발견된 함수:".yellow());
        for (i, func_name) in analysis.functions.iter().enumerate() {
            if verbose || i < 30 {
                println!("    pub {}", func_name);
            }
        }
        if !verbose && analysis.functions.len() > 30 {
            println!(
                "    {} ... 외 {} 개",
                "".dimmed(),
                analysis.functions.len() - 30
            );
        }
    }

    // 요약 통계
    println!("\n  {}", "분석 요약:".yellow());
    println!("    섹션: {} 개", analysis.sections.len());
    println!("    심볼: {} 개", analysis.symbols.len());
    println!("    임포트: {} 개", analysis.imports.len());
    println!("    익스포트: {} 개", analysis.exports.len());
    println!("    함수: {} 개", analysis.functions.len());
    println!("    문자열: {} 개", analysis.strings.len());

    // ====================================================================
    // Phase 5.5: 고급 분석 기능
    // ====================================================================

    // Rizin 사용 여부 결정
    let should_use_rizin = use_rizin && !no_rizin && RizinAnalyzer::is_available();

    if use_rizin && !RizinAnalyzer::is_available() {
        println!(
            "\n  {} Rizin이 설치되지 않았습니다. goblin+capstone으로 진행합니다.",
            "⚠".yellow()
        );
        println!(
            "    {} 설치: apt install rizin / brew install rizin",
            "→".dimmed()
        );
    }

    // Rizin 기반 분석 (CFG, disasm, xrefs)
    if should_use_rizin && (cfg_target.is_some() || disasm_addr.is_some() || xrefs_addr.is_some()) {
        println!("\n  {}", "🔬 Rizin 고급 분석 시작...".cyan().bold());

        let mut rz = RizinAnalyzer::new();
        if let Err(e) = rz.open(path) {
            println!("    {} Rizin 열기 실패: {}", "⚠".yellow(), e);
        } else {
            // CFG 생성
            if let Some(target) = cfg_target {
                handle_cfg_generation(&mut rz, target, output_format, output_dir, &analysis)?;
            }

            // 디스어셈블리
            if let Some(addr_str) = disasm_addr {
                handle_disassembly(&mut rz, addr_str, verbose)?;
            }

            // 크로스 레퍼런스
            if let Some(addr_str) = xrefs_addr {
                handle_xrefs(&mut rz, addr_str)?;
            }
        }
    }

    // 헥스 덤프 (Rizin 없이도 가능)
    if let Some(spec) = hexdump_spec {
        handle_hexdump(path, spec)?;
    }

    // 그래프 생성
    if generate_graph || generate_pdf {
        println!("\n  {}", "보고서 및 그래프 생성 중...".yellow());

        let graph_gen = GraphGenerator::mermaid();

        // 출력 경로 결정
        let output_path = output_dir
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));

        let binary_stem = Path::new(file_path)
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or("binary");

        // 1. 상세 분석 보고서 MD 저장
        let detailed_report = ReportGenerator::generate_report(&analysis);
        let report_path = output_path.join(format!("{}-REPORT.md", binary_stem));
        fs::write(&report_path, &detailed_report)
            .map_err(|e| format!("보고서 저장 실패: {}", e))?;
        println!(
            "    {} {} (상세 분석 보고서)",
            "📋".cyan(),
            report_path.display()
        );

        // 2. Mermaid 그래프 마크다운 저장
        let graph_report = graph_gen.full_report(&analysis);
        let md_path = output_path.join(format!("{}-graphs.md", binary_stem));
        fs::write(&md_path, &graph_report).map_err(|e| format!("그래프 저장 실패: {}", e))?;
        println!("    {} {} (Mermaid 그래프)", "📊".cyan(), md_path.display());

        // PDF 변환
        if generate_pdf {
            if PdfConverter::is_available() {
                // 각 그래프를 개별 PDF로 변환
                let graphs = [
                    ("1-overview", graph_gen.overview(&analysis)),
                    ("2-sections", graph_gen.section_map(&analysis)),
                    ("3-imports", graph_gen.import_graph(&analysis)),
                    ("4-functions", graph_gen.function_tree(&analysis)),
                    ("5-security", ReportGenerator::security_graph(&analysis)),
                    ("6-callgraph", ReportGenerator::call_graph(&analysis)),
                ];

                println!("\n  {}", "PDF 변환 중...".yellow());
                for (graph_name, mermaid) in &graphs {
                    let pdf_path = output_path.join(format!("{}-{}.pdf", binary_stem, graph_name));
                    match PdfConverter::convert_string(mermaid, &pdf_path) {
                        Ok(_) => println!("    {} {}", "📄".green(), pdf_path.display()),
                        Err(e) => println!("    {} {} 변환 실패: {}", "⚠".yellow(), graph_name, e),
                    }
                }

                // 보안 분석 요약 출력
                let sensitive = ReportGenerator::detect_sensitive_info(&analysis);
                if !sensitive.is_empty() {
                    println!("\n  {}", "🔐 보안 분석 요약:".yellow());
                    let critical = sensitive.iter().filter(|s| s.risk_level == 5).count();
                    let high = sensitive.iter().filter(|s| s.risk_level == 4).count();
                    let medium = sensitive.iter().filter(|s| s.risk_level == 3).count();
                    println!("    🔴 Critical: {} 개", critical);
                    println!("    🟠 High: {} 개", high);
                    println!("    🟡 Medium: {} 개", medium);
                    println!("    📊 Total: {} 개 민감 정보 발견", sensitive.len());
                } else {
                    println!("\n  {} 민감 정보 없음", "✅".green());
                }
            } else {
                println!("    {} mmdc 미설치. PDF 변환을 건너뜁니다.", "⚠".yellow());
                println!(
                    "    {} 설치: npm install -g @mermaid-js/mermaid-cli",
                    "→".dimmed()
                );
            }
        }
    }

    // 스펙 생성 여부
    if spec_name.is_some() || output_dir.is_some() {
        println!("\n  {}", "스펙 생성 중...".yellow());

        let output_path = output_dir
            .map(PathBuf::from)
            .unwrap_or_else(|| crate::gido_paths::specs_dir().join("legacy"));
        let spec_dir = output_spec_dir_path(&output_path, name)?;
        fs::create_dir_all(&spec_dir).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

        // FileAnalysis로 변환 후 스펙 생성
        let file_analysis = analyzer.to_file_analysis(&analysis);
        let mut generator = SpecGenerator::new().with_min_confidence(0.5);
        let spec = generator.generate(name, &[file_analysis]);

        let markdown = generator.to_markdown(&spec);
        let req_path = spec_dir.join("requirements.md");
        fs::write(&req_path, &markdown).map_err(|e| format!("파일 저장 실패: {}", e))?;

        // 바이너리 분석 메타데이터 추가 저장
        let binary_meta = format!(
            r#"{{
  "type": "binary",
  "format": "{}",
  "architecture": "{}",
  "is_64bit": {},
  "entry_point": "0x{:x}",
  "sections_count": {},
  "symbols_count": {},
  "imports_count": {},
  "exports_count": {},
  "functions_count": {},
  "strings_count": {}
}}"#,
            analysis.format,
            analysis.architecture,
            analysis.is_64bit,
            analysis.entry_point,
            analysis.sections.len(),
            analysis.symbols.len(),
            analysis.imports.len(),
            analysis.exports.len(),
            analysis.functions.len(),
            analysis.strings.len()
        );

        let binary_meta_path = spec_dir.join("binary-analysis.json");
        fs::write(&binary_meta_path, binary_meta)
            .map_err(|e| format!("메타데이터 저장 실패: {}", e))?;

        save_spec_metadata(&spec_dir, &spec)?;

        println!(
            "\n{}",
            "═══════════════════════════════════════════════".cyan()
        );
        println!("  {} 바이너리 분석 완료!", "✅".green());
        println!("  {} {}", "📄".cyan(), req_path.display());
        println!("  {} {}", "📊".cyan(), binary_meta_path.display());
        println!(
            "{}",
            "═══════════════════════════════════════════════".cyan()
        );

        println!("\n  {} 다음 단계:", "📋".cyan());
        println!("    1. gido reverse review {}   # 생성된 스펙 리뷰", name);
        println!("    2. gido reverse approve {}  # 스펙 승인", name);
    } else {
        println!(
            "\n{}",
            "═══════════════════════════════════════════════".cyan()
        );
        println!("  {} 바이너리 분석 완료!", "✅".green());
        println!(
            "{}",
            "═══════════════════════════════════════════════".cyan()
        );
        println!(
            "\n  {} 스펙 생성: gido reverse binary {} --name <spec-name>",
            "→".dimmed(),
            file_path
        );
    }

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 바이너리 분석".cyan());
    println!("  {}", "─".repeat(40));
    println!(
        "    Claude Code에서 /gido:reverse analyze {} 실행",
        file_path
    );
    println!("    → CLI가 추출한 심볼/임포트/문자열 데이터를 AI가 분석");
    println!("    → 함수 역할 추론, API 패턴 분석");
    println!("    → 보안 취약점 탐지 및 리팩토링 제안");

    Ok(())
}
