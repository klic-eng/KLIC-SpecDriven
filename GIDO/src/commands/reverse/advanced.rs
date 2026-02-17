//! Phase 5.5: 고급 분석 헬퍼 함수

use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::analyzers::binary::BinaryAnalysis;
use crate::analyzers::{GraphvizConverter, RizinAnalyzer};

/// CFG 생성 핸들러
pub fn handle_cfg_generation(
    rz: &mut RizinAnalyzer,
    target: &str,
    output_format: &str,
    output_dir: Option<&str>,
    analysis: &BinaryAnalysis,
) -> Result<(), String> {
    println!("\n  {} CFG 생성: {}", "📊".cyan(), target);

    // 주소 파싱 (0x로 시작하면 주소, 아니면 함수명)
    let addr = if target.starts_with("0x") || target.starts_with("0X") {
        u64::from_str_radix(&target[2..], 16).map_err(|_| format!("잘못된 주소: {}", target))?
    } else {
        // 함수명으로 주소 찾기
        analysis
            .symbols
            .iter()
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
            let output_path = output_dir
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));

            let func_name = cfg
                .function_name
                .replace("::", "_")
                .replace("<", "_")
                .replace(">", "_");

            match output_format {
                "dot" => {
                    let dot = RizinAnalyzer::cfg_to_dot(&cfg);
                    let dot_path = output_path.join(format!("{}-cfg.dot", func_name));
                    fs::write(&dot_path, &dot).map_err(|e| format!("DOT 저장 실패: {}", e))?;
                    println!("    {} {} (DOT)", "📄".green(), dot_path.display());

                    // PDF/SVG 변환
                    if GraphvizConverter::is_available() {
                        let pdf_path = output_path.join(format!("{}-cfg.pdf", func_name));
                        if let Ok(()) = GraphvizConverter::convert_string_to_pdf(&dot, &pdf_path) {
                            println!("    {} {} (PDF)", "📄".green(), pdf_path.display());
                        }
                    }
                }
                _ => {
                    let mmd = RizinAnalyzer::cfg_to_mermaid(&cfg);
                    let mmd_path = output_path.join(format!("{}-cfg.md", func_name));

                    let report = format!(
                        "# Control Flow Graph: {}\n\n```mermaid\n{}\n```\n",
                        cfg.function_name, mmd
                    );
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
pub fn handle_disassembly(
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
            let display_count = if verbose {
                instructions.len()
            } else {
                30.min(instructions.len())
            };

            println!("    {:<12} {:<8} {:<10} 피연산자", "주소", "크기", "명령어");
            println!("    {}", "─".repeat(60));

            for instr in instructions.iter().take(display_count) {
                println!(
                    "    0x{:08x}   {:>3}     {:<10} {}",
                    instr.address, instr.size, instr.mnemonic, instr.operands
                );
            }

            if instructions.len() > display_count {
                println!(
                    "    {} ... {} 개 더 (--verbose로 전체 보기)",
                    "".dimmed(),
                    instructions.len() - display_count
                );
            }
        }
        Err(e) => {
            println!("    {} 디스어셈블리 실패: {}", "⚠".yellow(), e);
        }
    }

    Ok(())
}

/// 크로스 레퍼런스 핸들러
pub fn handle_xrefs(rz: &mut RizinAnalyzer, addr_str: &str) -> Result<(), String> {
    println!("\n  {} 크로스 레퍼런스: {}", "🔗".cyan(), addr_str);

    let addr = parse_address(addr_str)?;

    match rz.get_xrefs(addr) {
        Ok(xrefs) => {
            if xrefs.is_empty() {
                println!("    크로스 레퍼런스 없음");
            } else {
                println!("    {:<12} {:<12} Type", "From", "To");
                println!("    {}", "─".repeat(40));

                for xref in &xrefs {
                    let type_str = match xref.xref_type {
                        crate::analyzers::rizin::XRefType::Call => "CALL",
                        crate::analyzers::rizin::XRefType::Jump => "JMP",
                        crate::analyzers::rizin::XRefType::Data => "DATA",
                        crate::analyzers::rizin::XRefType::Code => "CODE",
                    };
                    println!(
                        "    0x{:08x}   0x{:08x}   {}",
                        xref.from_addr, xref.to_addr, type_str
                    );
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
pub fn handle_hexdump(path: &Path, spec: &str) -> Result<(), String> {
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
    let bytes = fs::read(path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    if offset >= bytes.len() {
        return Err(format!(
            "오프셋이 파일 크기를 초과합니다: {} >= {}",
            offset,
            bytes.len()
        ));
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
            if j == 7 {
                hex_str.push(' ');
            }
        }
        // 패딩
        while hex_str.len() < 52 {
            hex_str.push(' ');
        }

        // ASCII 부분
        let ascii: String = chunk
            .iter()
            .map(|&b| {
                if (0x20..0x7f).contains(&b) {
                    b as char
                } else {
                    '.'
                }
            })
            .collect();

        println!("    0x{:08x}  {} │ {}", addr, hex_str, ascii);
    }

    println!(
        "\n    {} 바이트 출력 (오프셋 0x{:x} ~ 0x{:x})",
        end - offset,
        offset,
        end - 1
    );

    Ok(())
}

/// 주소 문자열 파싱
pub fn parse_address(s: &str) -> Result<u64, String> {
    let s = s.trim();
    if s.starts_with("0x") || s.starts_with("0X") {
        u64::from_str_radix(&s[2..], 16).map_err(|_| format!("잘못된 16진수 주소: {}", s))
    } else {
        s.parse::<u64>().map_err(|_| format!("잘못된 주소: {}", s))
    }
}
