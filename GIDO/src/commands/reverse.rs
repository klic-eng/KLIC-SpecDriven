//! Reverse Engineering - 레거시 코드 → 스펙 자동 추출
//!
//! 기존 코드베이스를 분석하여 EARS 형식의 requirements.md를 자동 생성합니다.

use clap::Subcommand;
use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::analyzers::{AnalyzerRegistry, FileAnalysis, BinaryAnalyzer, GraphGenerator, GraphvizConverter, PdfConverter, ReportGenerator, RizinAnalyzer};
use crate::reverse::{GeneratedSpec, SpecGenerator};

/// Reverse 액션
#[derive(Subcommand, Clone)]
pub enum ReverseAction {
    /// 코드 스캔 및 스펙 생성
    Scan {
        /// 스캔할 경로 (기본: src/)
        #[arg(default_value = "src")]
        path: String,

        /// 생성할 스펙 이름
        #[arg(short, long)]
        name: Option<String>,

        /// 출력 디렉토리 (기본: .specs/legacy/)
        #[arg(short, long)]
        output: Option<String>,

        /// 최소 신뢰도 (0.0-1.0, 기본: 0.5)
        #[arg(long, default_value = "0.5")]
        min_confidence: f64,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 바이너리 분석 (ELF/PE/Mach-O)
    Binary {
        /// 분석할 바이너리 파일
        file: String,

        /// 생성할 스펙 이름
        #[arg(short, long)]
        name: Option<String>,

        /// 출력 디렉토리 (기본: .specs/legacy/)
        #[arg(short, long)]
        output: Option<String>,

        /// 문자열 추출
        #[arg(long)]
        strings: bool,

        /// 임포트 함수 표시
        #[arg(long)]
        imports: bool,

        /// 익스포트 함수 표시
        #[arg(long)]
        exports: bool,

        /// 섹션 정보 표시
        #[arg(long)]
        sections: bool,

        /// 전체 정보 표시 (--strings --imports --exports --sections)
        #[arg(short, long)]
        all: bool,

        /// Mermaid 그래프 리포트 생성 (.md)
        #[arg(long)]
        graph: bool,

        /// PDF 리포트 생성 (mmdc/graphviz 필요)
        #[arg(long)]
        pdf: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,

        // === Phase 5.5 새 옵션 ===

        /// Rizin 사용 (고급 분석) - rizin 설치 필요
        #[arg(long)]
        rizin: bool,

        /// Rizin 미사용 강제 (goblin+capstone만)
        #[arg(long)]
        no_rizin: bool,

        /// 특정 함수 CFG 생성 (주소 또는 함수명)
        #[arg(long)]
        cfg: Option<String>,

        /// 디스어셈블리 (주소, 예: 0x1000)
        #[arg(long)]
        disasm: Option<String>,

        /// 헥스 덤프 (주소:길이, 예: 0x1000:64)
        #[arg(long)]
        hexdump: Option<String>,

        /// 크로스 레퍼런스 조회 (주소)
        #[arg(long)]
        xrefs: Option<String>,

        /// 출력 형식 (dot, mermaid, json)
        #[arg(long, default_value = "mermaid")]
        format: String,
    },
    /// 생성된 스펙 리뷰
    Review {
        /// 리뷰할 스펙 이름 (없으면 전체)
        name: Option<String>,
    },
    /// 스펙 승인
    Approve {
        /// 승인할 스펙 이름
        name: String,
    },
    /// Draft 스펙 최종 확정
    Finalize {
        /// 확정할 스펙 이름 (없으면 승인된 전체)
        name: Option<String>,
    },
    /// 지원 언어 목록
    Languages,
}

/// Reverse 명령어 핸들러
pub fn handle_reverse(action: ReverseAction) -> Result<(), String> {
    match action {
        ReverseAction::Scan { path, name, output, min_confidence, verbose } => {
            handle_scan(&path, name.as_deref(), output.as_deref(), min_confidence, verbose)
        }
        ReverseAction::Binary { file, name, output, strings, imports, exports, sections, all, graph, pdf, verbose, rizin, no_rizin, cfg, disasm, hexdump, xrefs, format } => {
            handle_binary(
                &file, name.as_deref(), output.as_deref(),
                strings || all, imports || all, exports || all, sections || all,
                graph, pdf, verbose,
                rizin, no_rizin,
                cfg.as_deref(), disasm.as_deref(), hexdump.as_deref(), xrefs.as_deref(),
                &format
            )
        }
        ReverseAction::Review { name } => {
            handle_review(name.as_deref())
        }
        ReverseAction::Approve { name } => {
            handle_approve(&name)
        }
        ReverseAction::Finalize { name } => {
            handle_finalize(name.as_deref())
        }
        ReverseAction::Languages => {
            handle_languages()
        }
    }
}

// ============================================================================
// 코드 스캔 및 스펙 생성
// ============================================================================

fn handle_scan(
    scan_path: &str,
    spec_name: Option<&str>,
    output_dir: Option<&str>,
    min_confidence: f64,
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

    let mut generator = SpecGenerator::new().with_min_confidence(min_confidence);
    let spec = generator.generate(name, &analyses);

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

// ============================================================================
// 바이너리 분석
// ============================================================================

fn handle_binary(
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
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🔬 Binary Analysis (ELF/PE/Mach-O)".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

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
    let analysis = analyzer.analyze(path)
        .map_err(|e| format!("바이너리 분석 실패: {}", e))?;

    // 기본 정보 출력
    println!("\n  {}", "바이너리 정보:".yellow());
    println!("    포맷: {}", analysis.format);
    println!("    아키텍처: {} ({}bit)", analysis.architecture, if analysis.is_64bit { 64 } else { 32 });
    println!("    엔트리 포인트: 0x{:x}", analysis.entry_point);

    // 섹션 정보
    if show_sections {
        println!("\n  {}", "섹션 정보:".yellow());
        println!("    {:<20} {:>12} {:>12} {:>5} {:>5}", "이름", "주소", "크기", "실행", "쓰기");
        println!("    {}", "─".repeat(60));
        for section in &analysis.sections {
            println!("    {:<20} 0x{:>10x} {:>10} KB   {}   {}",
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
            println!("    {} ... 외 {} 개 (--verbose로 전체 보기)", "".dimmed(), analysis.imports.len() - 20);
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
            println!("    {} ... 외 {} 개", "".dimmed(), analysis.exports.len() - 20);
        }
    }

    // 문자열 정보
    if show_strings && !analysis.strings.is_empty() {
        println!("\n  {}", "추출된 문자열:".yellow());
        let interesting_strings: Vec<_> = analysis.strings.iter()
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
            println!("    {} 전체 {} 개 중 {} 개 표시", "".dimmed(),
                analysis.strings.len(), interesting_strings.len());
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
            println!("    {} ... 외 {} 개", "".dimmed(), analysis.functions.len() - 30);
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
        println!("\n  {} Rizin이 설치되지 않았습니다. goblin+capstone으로 진행합니다.", "⚠".yellow());
        println!("    {} 설치: apt install rizin / brew install rizin", "→".dimmed());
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
        let output_path = output_dir.map(PathBuf::from)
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
        println!("    {} {} (상세 분석 보고서)", "📋".cyan(), report_path.display());

        // 2. Mermaid 그래프 마크다운 저장
        let graph_report = graph_gen.full_report(&analysis);
        let md_path = output_path.join(format!("{}-graphs.md", binary_stem));
        fs::write(&md_path, &graph_report)
            .map_err(|e| format!("그래프 저장 실패: {}", e))?;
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
                println!("    {} 설치: npm install -g @mermaid-js/mermaid-cli", "→".dimmed());
            }
        }
    }

    // 스펙 생성 여부
    if spec_name.is_some() || output_dir.is_some() {
        println!("\n  {}", "스펙 생성 중...".yellow());

        let output_path = output_dir.map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(".specs").join("legacy"));
        let spec_dir = output_path.join(name);
        fs::create_dir_all(&spec_dir)
            .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

        // FileAnalysis로 변환 후 스펙 생성
        let file_analysis = analyzer.to_file_analysis(&analysis);
        let mut generator = SpecGenerator::new().with_min_confidence(0.5);
        let spec = generator.generate(name, &[file_analysis]);

        let markdown = generator.to_markdown(&spec);
        let req_path = spec_dir.join("requirements.md");
        fs::write(&req_path, &markdown)
            .map_err(|e| format!("파일 저장 실패: {}", e))?;

        // 바이너리 분석 메타데이터 추가 저장
        let binary_meta = format!(r#"{{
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

        println!("\n{}", "═══════════════════════════════════════════════".cyan());
        println!("  {} 바이너리 분석 완료!", "✅".green());
        println!("  {} {}", "📄".cyan(), req_path.display());
        println!("  {} {}", "📊".cyan(), binary_meta_path.display());
        println!("{}", "═══════════════════════════════════════════════".cyan());

        println!("\n  {} 다음 단계:", "📋".cyan());
        println!("    1. gido reverse review {}   # 생성된 스펙 리뷰", name);
        println!("    2. gido reverse approve {}  # 스펙 승인", name);
    } else {
        println!("\n{}", "═══════════════════════════════════════════════".cyan());
        println!("  {} 바이너리 분석 완료!", "✅".green());
        println!("{}", "═══════════════════════════════════════════════".cyan());
        println!("\n  {} 스펙 생성: gido reverse binary {} --name <spec-name>", "→".dimmed(), file_path);
    }

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 바이너리 분석".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:reverse analyze {} 실행", file_path);
    println!("    → CLI가 추출한 심볼/임포트/문자열 데이터를 AI가 분석");
    println!("    → 함수 역할 추론, API 패턴 분석");
    println!("    → 보안 취약점 탐지 및 리팩토링 제안");

    Ok(())
}

// ============================================================================
// 스펙 리뷰
// ============================================================================

fn handle_review(spec_name: Option<&str>) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📝 Reverse Spec Review".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let legacy_dir = PathBuf::from(".specs").join("legacy");
    if !legacy_dir.exists() {
        return Err("생성된 스펙이 없습니다. 먼저 gido reverse scan을 실행하세요.".to_string());
    }

    if let Some(name) = spec_name {
        // 특정 스펙 리뷰
        let spec_dir = legacy_dir.join(name);
        if !spec_dir.exists() {
            return Err(format!("스펙이 존재하지 않습니다: {}", name));
        }
        review_single_spec(&spec_dir, name)?;
    } else {
        // 전체 스펙 리뷰
        let specs: Vec<_> = fs::read_dir(&legacy_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .collect();

        if specs.is_empty() {
            return Err("리뷰할 스펙이 없습니다.".to_string());
        }

        println!("\n  {:<20} {:>10} {:>10} {:>10}", "스펙", "요구사항", "신뢰도", "상태");
        println!("  {}", "─".repeat(55));

        for entry in specs {
            let spec_dir = entry.path();
            let name = spec_dir.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");

            if let Some((req_count, confidence, status)) = read_spec_summary(&spec_dir) {
                let status_icon = match status.as_str() {
                    "approved" => "✅",
                    "reviewed" => "📝",
                    _ => "📋",
                };
                println!("  {:<20} {:>10} {:>8}% {:>10}",
                    truncate_str(name, 20),
                    req_count,
                    (confidence * 100.0) as u32,
                    status_icon
                );
            }
        }

        println!("\n  {} 상세 리뷰: gido reverse review <spec-name>", "→".dimmed());

        // AI 지원 안내
        println!("\n  {}", "🤖 AI 지원 스펙 리뷰".cyan());
        println!("  {}", "─".repeat(40));
        println!("    Claude Code에서 /gido:reverse review 실행");
        println!("    → AI가 생성된 스펙의 완성도/일관성 검토");
        println!("    → 누락된 요구사항 제안, 중복 제거");
    }

    Ok(())
}

fn review_single_spec(spec_dir: &Path, name: &str) -> Result<(), String> {
    let req_path = spec_dir.join("requirements.md");
    if !req_path.exists() {
        return Err(format!("requirements.md가 없습니다: {}", name));
    }

    let content = fs::read_to_string(&req_path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // 프론트매터 파싱
    let mut confidence = 0.0;
    let mut status = "draft".to_string();
    let mut req_count = 0;

    for line in content.lines() {
        if line.starts_with("confidence:") {
            if let Some(val) = line.split(':').nth(1) {
                confidence = val.trim().trim_end_matches('%').parse().unwrap_or(0.0);
                if confidence > 1.0 { confidence /= 100.0; }
            }
        } else if line.starts_with("status:") {
            if let Some(val) = line.split(':').nth(1) {
                status = val.trim().to_string();
            }
        } else if line.starts_with("**REQ-") {
            req_count += 1;
        }
    }

    println!("\n  {} {}", "📜".cyan(), name.bold());
    println!("    상태: {}", format_status(&status));
    println!("    요구사항: {} 건", req_count);
    println!("    신뢰도: {:.1}%", confidence * 100.0);

    // 요구사항 목록 표시
    println!("\n  {}", "요구사항 목록:".yellow());

    let mut in_requirements = false;
    for line in content.lines() {
        if line.contains("## Functional Requirements") {
            in_requirements = true;
            continue;
        }
        if in_requirements && line.starts_with("## ") {
            break;
        }
        if in_requirements && line.starts_with("**REQ-") {
            // **REQ-001** [MUST] _(confidence: 80%)_
            println!("    {}", line);
        }
    }

    // 상태에 따른 안내
    println!("\n  {} 다음 단계:", "📋".cyan());
    match status.as_str() {
        "draft" => {
            println!("    1. requirements.md 파일을 직접 편집하여 수정");
            println!("    2. gido reverse approve {} # 승인", name);
        }
        "reviewed" => {
            println!("    gido reverse approve {} # 승인", name);
        }
        "approved" => {
            println!("    gido reverse finalize {} # 최종 확정 (일반 스펙으로 이동)", name);
        }
        _ => {}
    }

    Ok(())
}

// ============================================================================
// 스펙 승인
// ============================================================================

fn handle_approve(name: &str) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       ✅ Spec Approval".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let spec_dir = PathBuf::from(".specs").join("legacy").join(name);
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", name));
    }

    let req_path = spec_dir.join("requirements.md");
    let content = fs::read_to_string(&req_path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // 상태 업데이트
    let updated = content.replace("status: draft", "status: approved")
        .replace("status: reviewed", "status: approved");

    fs::write(&req_path, updated)
        .map_err(|e| format!("파일 저장 실패: {}", e))?;

    // 메타데이터 업데이트
    update_spec_status(&spec_dir, "approved")?;

    println!("\n  {} 스펙 승인 완료: {}", "✅".green(), name);
    println!("\n  {} 다음 단계:", "📋".cyan());
    println!("    gido reverse finalize {} # 일반 스펙으로 이동", name);

    Ok(())
}

// ============================================================================
// 스펙 최종 확정
// ============================================================================

fn handle_finalize(spec_name: Option<&str>) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🎯 Spec Finalization".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let legacy_dir = PathBuf::from(".specs").join("legacy");
    let target_dir = PathBuf::from(".specs");

    if let Some(name) = spec_name {
        finalize_single_spec(&legacy_dir, &target_dir, name)?;
    } else {
        // 승인된 모든 스펙 확정
        let specs: Vec<_> = fs::read_dir(&legacy_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .collect();

        let mut finalized = 0;
        for entry in specs {
            let spec_dir = entry.path();
            let name = spec_dir.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");

            if let Some((_, _, status)) = read_spec_summary(&spec_dir) {
                if status == "approved" {
                    match finalize_single_spec(&legacy_dir, &target_dir, name) {
                        Ok(_) => finalized += 1,
                        Err(e) => println!("  {} {} - {}", "⚠".yellow(), name, e),
                    }
                }
            }
        }

        if finalized == 0 {
            return Err("확정할 승인된 스펙이 없습니다. 먼저 gido reverse approve를 실행하세요.".to_string());
        }

        println!("\n  {} {} 개 스펙 확정 완료", "✅".green(), finalized);
    }

    Ok(())
}

fn finalize_single_spec(legacy_dir: &Path, target_dir: &Path, name: &str) -> Result<(), String> {
    let source_dir = legacy_dir.join(name);
    let dest_dir = target_dir.join(name);

    if !source_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", name));
    }

    // 상태 확인
    if let Some((_, _, status)) = read_spec_summary(&source_dir) {
        if status != "approved" {
            return Err(format!("승인되지 않은 스펙입니다. 먼저 gido reverse approve {}를 실행하세요.", name));
        }
    }

    // 이동
    if dest_dir.exists() {
        // 백업
        let backup_dir = target_dir.join(format!("{}.backup", name));
        fs::rename(&dest_dir, &backup_dir)
            .map_err(|e| format!("백업 실패: {}", e))?;
        println!("  {} 기존 스펙 백업: {}", "📦".cyan(), backup_dir.display());
    }

    fs::rename(&source_dir, &dest_dir)
        .map_err(|e| format!("이동 실패: {}", e))?;

    // 상태 최종 업데이트
    let req_path = dest_dir.join("requirements.md");
    if let Ok(content) = fs::read_to_string(&req_path) {
        let updated = content
            .replace("status: approved", "status: finalized")
            .replace("source: auto-reverse", "source: reverse-finalized");
        let _ = fs::write(&req_path, updated);
    }

    println!("  {} 스펙 확정: {} → {}", "✅".green(), name, dest_dir.display());

    Ok(())
}

// ============================================================================
// 지원 언어 목록
// ============================================================================

fn handle_languages() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🔧 Supported Languages".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let registry = AnalyzerRegistry::new();

    println!("\n  {} {}", "📝".cyan(), "소스 코드 분석".yellow());
    println!("  {:<15} {:>10} {:>20}", "언어", "정확도", "분석기");
    println!("  {}", "─".repeat(50));

    // 지원 언어 (모두 활성화됨)
    println!("  {:<15} {:>8}% {:>20}", "Rust", "100", "syn (native AST)");
    println!("  {:<15} {:>8}% {:>20}", "Python", "95", "tree-sitter");
    println!("  {:<15} {:>8}% {:>20}", "TypeScript", "95", "tree-sitter");
    println!("  {:<15} {:>8}% {:>20}", "JavaScript", "95", "tree-sitter");
    println!("  {:<15} {:>8}% {:>20}", "Go", "95", "tree-sitter");
    println!("  {:<15} {:>8}% {:>20}", "Java", "95", "tree-sitter");

    let mut exts: Vec<_> = registry.supported_extensions();
    exts.sort();
    println!("\n  {} 지원 확장자: {}", "✅".green(), exts.join(", "));

    // 바이너리 분석
    println!("\n  {} {}", "🔬".cyan(), "바이너리 분석".yellow());
    println!("  {:<15} {:>10} {:>20}", "포맷", "정확도", "분석기");
    println!("  {}", "─".repeat(50));
    println!("  {:<15} {:>8}% {:>20}", "ELF", "70", "goblin");
    println!("  {:<15} {:>8}% {:>20}", "PE/PE+", "70", "goblin");
    println!("  {:<15} {:>8}% {:>20}", "Mach-O", "70", "goblin");

    println!("\n  {} 디스어셈블리: x86, x86_64, ARM, ARM64 (capstone)", "✅".green());

    // 사용법
    println!("\n  {} 사용법:", "📋".cyan());
    println!("    gido reverse scan <path>              # 소스 코드 → 스펙");
    println!("    gido reverse binary <file> --all      # 바이너리 → 분석");

    Ok(())
}

// ============================================================================
// 유틸리티
// ============================================================================

/// 제외할 경로 확인
fn is_excluded(path: &Path) -> bool {
    let excluded = [
        "node_modules", ".git", "target", "dist", "build",
        "__pycache__", ".pytest_cache", ".mypy_cache",
        "vendor", ".cargo", ".rustup",
    ];

    path.components().any(|c| {
        if let std::path::Component::Normal(name) = c {
            if let Some(name_str) = name.to_str() {
                return excluded.contains(&name_str);
            }
        }
        false
    })
}

/// 스펙 메타데이터 저장
fn save_spec_metadata(spec_dir: &Path, spec: &GeneratedSpec) -> Result<(), String> {
    let meta = format!(r#"{{
  "name": "{}",
  "status": "{}",
  "confidence": {},
  "requirements_count": {},
  "generated_at": "{}",
  "analyzed_files": {}
}}"#,
        spec.name,
        spec.status.as_str(),
        spec.overall_confidence,
        spec.requirements.len(),
        spec.generated_at,
        spec.analyzed_files.len()
    );

    let meta_path = spec_dir.join("metadata.json");
    fs::write(meta_path, meta)
        .map_err(|e| format!("메타데이터 저장 실패: {}", e))
}

/// 스펙 상태 업데이트
fn update_spec_status(spec_dir: &Path, status: &str) -> Result<(), String> {
    let meta_path = spec_dir.join("metadata.json");
    if let Ok(content) = fs::read_to_string(&meta_path) {
        // 간단한 문자열 치환 (JSON 파서 없이)
        let updated = content
            .replace("\"status\": \"draft\"", &format!("\"status\": \"{}\"", status))
            .replace("\"status\": \"reviewed\"", &format!("\"status\": \"{}\"", status));
        fs::write(&meta_path, updated)
            .map_err(|e| format!("메타데이터 업데이트 실패: {}", e))?;
    }
    Ok(())
}

/// 스펙 요약 읽기
fn read_spec_summary(spec_dir: &Path) -> Option<(usize, f64, String)> {
    let meta_path = spec_dir.join("metadata.json");
    if let Ok(content) = fs::read_to_string(&meta_path) {
        // 간단한 파싱
        let mut req_count = 0;
        let mut confidence = 0.0;
        let mut status = String::from("draft");

        for line in content.lines() {
            if line.contains("\"requirements_count\"") {
                if let Some(val) = line.split(':').nth(1) {
                    req_count = val.trim().trim_matches(',').parse().unwrap_or(0);
                }
            } else if line.contains("\"confidence\"") {
                if let Some(val) = line.split(':').nth(1) {
                    confidence = val.trim().trim_matches(',').parse().unwrap_or(0.0);
                }
            } else if line.contains("\"status\"") {
                if let Some(val) = line.split(':').nth(1) {
                    status = val.trim().trim_matches(&['"', ',', ' '][..]).to_string();
                }
            }
        }

        return Some((req_count, confidence, status));
    }
    None
}

/// 상태 포맷
fn format_status(status: &str) -> colored::ColoredString {
    match status {
        "draft" => "📋 Draft".yellow(),
        "reviewed" => "📝 Reviewed".cyan(),
        "approved" => "✅ Approved".green(),
        "finalized" => "🎯 Finalized".green().bold(),
        _ => status.normal(),
    }
}

/// 문자열 자르기
fn truncate_str(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len.saturating_sub(3)])
    }
}

// ============================================================================
// Phase 5.5: 고급 분석 헬퍼 함수
// ============================================================================

/// CFG 생성 핸들러
fn handle_cfg_generation(
    rz: &mut RizinAnalyzer,
    target: &str,
    output_format: &str,
    output_dir: Option<&str>,
    analysis: &crate::analyzers::binary::BinaryAnalysis,
) -> Result<(), String> {
    println!("\n  {} CFG 생성: {}", "📊".cyan(), target);

    // 주소 파싱 (0x로 시작하면 주소, 아니면 함수명)
    let addr = if target.starts_with("0x") || target.starts_with("0X") {
        u64::from_str_radix(&target[2..], 16)
            .map_err(|_| format!("잘못된 주소: {}", target))?
    } else {
        // 함수명으로 주소 찾기
        analysis.symbols.iter()
            .find(|s| s.name == target || s.name.ends_with(target))
            .map(|s| s.address)
            .ok_or_else(|| format!("함수를 찾을 수 없습니다: {}", target))?
    };

    match rz.get_cfg(addr) {
        Ok(cfg) => {
            println!("    함수: {} (0x{:x})", cfg.function_name, cfg.entry);
            println!("    블록: {} 개", cfg.blocks.len());
            println!("    엣지: {} 개", cfg.edges.len());

            // 출력 경로 결정
            let output_path = output_dir.map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));

            let func_name = cfg.function_name.replace("::", "_").replace("<", "_").replace(">", "_");

            match output_format {
                "dot" => {
                    let dot = RizinAnalyzer::cfg_to_dot(&cfg);
                    let dot_path = output_path.join(format!("{}-cfg.dot", func_name));
                    fs::write(&dot_path, &dot)
                        .map_err(|e| format!("DOT 저장 실패: {}", e))?;
                    println!("    {} {} (DOT)", "📄".green(), dot_path.display());

                    // PDF/SVG 변환
                    if GraphvizConverter::is_available() {
                        let pdf_path = output_path.join(format!("{}-cfg.pdf", func_name));
                        if let Ok(()) = GraphvizConverter::convert_string_to_pdf(&dot, &pdf_path) {
                            println!("    {} {} (PDF)", "📄".green(), pdf_path.display());
                        }
                    }
                }
                "mermaid" | _ => {
                    let mmd = RizinAnalyzer::cfg_to_mermaid(&cfg);
                    let mmd_path = output_path.join(format!("{}-cfg.md", func_name));

                    let report = format!("# Control Flow Graph: {}\n\n```mermaid\n{}\n```\n", cfg.function_name, mmd);
                    fs::write(&mmd_path, &report)
                        .map_err(|e| format!("Mermaid 저장 실패: {}", e))?;
                    println!("    {} {} (Mermaid)", "📄".green(), mmd_path.display());
                }
            }
        }
        Err(e) => {
            println!("    {} CFG 생성 실패: {}", "⚠".yellow(), e);
        }
    }

    Ok(())
}

/// 디스어셈블리 핸들러
fn handle_disassembly(
    rz: &mut RizinAnalyzer,
    addr_str: &str,
    verbose: bool,
) -> Result<(), String> {
    println!("\n  {} 디스어셈블리: {}", "🔍".cyan(), addr_str);

    // 주소:길이 형식 파싱
    let (addr_part, length) = if addr_str.contains(':') {
        let parts: Vec<&str> = addr_str.split(':').collect();
        let len: usize = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(20);
        (parts[0], Some(len))
    } else {
        (addr_str, None)
    };

    let addr = parse_address(addr_part)?;

    match rz.disassemble(addr, length) {
        Ok(instructions) => {
            let display_count = if verbose { instructions.len() } else { 30.min(instructions.len()) };

            println!("    {:<12} {:<8} {:<10} {}", "주소", "크기", "명령어", "피연산자");
            println!("    {}", "─".repeat(60));

            for instr in instructions.iter().take(display_count) {
                println!("    0x{:08x}   {:>3}     {:<10} {}",
                    instr.address, instr.size, instr.mnemonic, instr.operands);
            }

            if instructions.len() > display_count {
                println!("    {} ... {} 개 더 (--verbose로 전체 보기)", "".dimmed(), instructions.len() - display_count);
            }
        }
        Err(e) => {
            println!("    {} 디스어셈블리 실패: {}", "⚠".yellow(), e);
        }
    }

    Ok(())
}

/// 크로스 레퍼런스 핸들러
fn handle_xrefs(rz: &mut RizinAnalyzer, addr_str: &str) -> Result<(), String> {
    println!("\n  {} 크로스 레퍼런스: {}", "🔗".cyan(), addr_str);

    let addr = parse_address(addr_str)?;

    match rz.get_xrefs(addr) {
        Ok(xrefs) => {
            if xrefs.is_empty() {
                println!("    크로스 레퍼런스 없음");
            } else {
                println!("    {:<12} {:<12} {}", "From", "To", "Type");
                println!("    {}", "─".repeat(40));

                for xref in &xrefs {
                    let type_str = match xref.xref_type {
                        crate::analyzers::rizin::XRefType::Call => "CALL",
                        crate::analyzers::rizin::XRefType::Jump => "JMP",
                        crate::analyzers::rizin::XRefType::Data => "DATA",
                        crate::analyzers::rizin::XRefType::Code => "CODE",
                    };
                    println!("    0x{:08x}   0x{:08x}   {}", xref.from_addr, xref.to_addr, type_str);
                }

                println!("\n    총 {} 개 참조", xrefs.len());
            }
        }
        Err(e) => {
            println!("    {} XRef 조회 실패: {}", "⚠".yellow(), e);
        }
    }

    Ok(())
}

/// 헥스 덤프 핸들러 (Rizin 없이)
fn handle_hexdump(path: &Path, spec: &str) -> Result<(), String> {
    println!("\n  {} 헥스 덤프: {}", "🔢".cyan(), spec);

    // 주소:길이 형식 파싱
    let (addr_part, length) = if spec.contains(':') {
        let parts: Vec<&str> = spec.split(':').collect();
        let len: usize = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(64);
        (parts[0], len)
    } else {
        (spec, 64)
    };

    let offset = parse_address(addr_part)? as usize;

    // 파일 읽기
    let bytes = fs::read(path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;

    if offset >= bytes.len() {
        return Err(format!("오프셋이 파일 크기를 초과합니다: {} >= {}", offset, bytes.len()));
    }

    let end = (offset + length).min(bytes.len());
    let data = &bytes[offset..end];

    // 16바이트 단위로 출력
    println!("    오프셋      0  1  2  3  4  5  6  7   8  9  A  B  C  D  E  F  │ ASCII");
    println!("    {}", "─".repeat(76));

    for (i, chunk) in data.chunks(16).enumerate() {
        let addr = offset + i * 16;

        // 헥스 부분
        let mut hex_str = String::new();
        for (j, byte) in chunk.iter().enumerate() {
            hex_str.push_str(&format!("{:02x} ", byte));
            if j == 7 { hex_str.push(' '); }
        }
        // 패딩
        while hex_str.len() < 52 {
            hex_str.push(' ');
        }

        // ASCII 부분
        let ascii: String = chunk.iter()
            .map(|&b| if b >= 0x20 && b < 0x7f { b as char } else { '.' })
            .collect();

        println!("    0x{:08x}  {} │ {}", addr, hex_str, ascii);
    }

    println!("\n    {} 바이트 출력 (오프셋 0x{:x} ~ 0x{:x})", end - offset, offset, end - 1);

    Ok(())
}

/// 주소 문자열 파싱
fn parse_address(s: &str) -> Result<u64, String> {
    let s = s.trim();
    if s.starts_with("0x") || s.starts_with("0X") {
        u64::from_str_radix(&s[2..], 16)
            .map_err(|_| format!("잘못된 16진수 주소: {}", s))
    } else {
        s.parse::<u64>()
            .map_err(|_| format!("잘못된 주소: {}", s))
    }
}
