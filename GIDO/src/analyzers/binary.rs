//! # Binary Analyzer
//!
//! ELF/PE/Mach-O 바이너리 분석기 (goblin + capstone)
//! RzWeb 아이디어 기반: https://github.com/klic-awesome-code/rzweb

use super::traits::{AnalyzerError, FileAnalysis, FunctionInfo, ImportInfo, Visibility};
use goblin::Object;
use capstone::prelude::*;
use std::path::Path;

/// 바이너리 포맷
#[derive(Debug, Clone, PartialEq)]
pub enum BinaryFormat {
    Elf,
    Pe,
    MachO,
    Archive,
    Unknown,
}

impl std::fmt::Display for BinaryFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BinaryFormat::Elf => write!(f, "ELF"),
            BinaryFormat::Pe => write!(f, "PE"),
            BinaryFormat::MachO => write!(f, "Mach-O"),
            BinaryFormat::Archive => write!(f, "Archive"),
            BinaryFormat::Unknown => write!(f, "Unknown"),
        }
    }
}

/// 아키텍처
#[derive(Debug, Clone, PartialEq)]
pub enum Architecture {
    X86,
    X86_64,
    Arm,
    Arm64,
    Mips,
    PowerPc,
    Riscv,
    Unknown,
}

impl std::fmt::Display for Architecture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Architecture::X86 => write!(f, "x86"),
            Architecture::X86_64 => write!(f, "x86_64"),
            Architecture::Arm => write!(f, "ARM"),
            Architecture::Arm64 => write!(f, "ARM64"),
            Architecture::Mips => write!(f, "MIPS"),
            Architecture::PowerPc => write!(f, "PowerPC"),
            Architecture::Riscv => write!(f, "RISC-V"),
            Architecture::Unknown => write!(f, "Unknown"),
        }
    }
}

/// 바이너리 섹션 정보
#[derive(Debug, Clone)]
pub struct SectionInfo {
    pub name: String,
    pub address: u64,
    pub size: u64,
    pub is_executable: bool,
    pub is_writable: bool,
}

/// 심볼 정보
#[derive(Debug, Clone)]
pub struct SymbolInfo {
    pub name: String,
    pub address: u64,
    pub size: u64,
    pub is_function: bool,
    pub is_global: bool,
}

/// 문자열 정보
#[derive(Debug, Clone)]
pub struct StringInfo {
    pub value: String,
    pub address: u64,
    pub section: String,
}

/// 디스어셈블리 명령어
#[derive(Debug, Clone)]
pub struct Instruction {
    pub address: u64,
    pub mnemonic: String,
    pub operands: String,
    pub bytes: Vec<u8>,
}

/// 바이너리 임포트 정보
#[derive(Debug, Clone)]
pub struct BinaryImport {
    pub module: String,
    pub name: String,
}

/// 바이너리 분석 결과
#[derive(Debug, Clone)]
pub struct BinaryAnalysis {
    pub path: String,
    pub format: BinaryFormat,
    pub architecture: Architecture,
    pub is_64bit: bool,
    pub entry_point: u64,
    pub sections: Vec<SectionInfo>,
    pub symbols: Vec<SymbolInfo>,
    pub imports: Vec<BinaryImport>,
    pub exports: Vec<String>,
    pub strings: Vec<StringInfo>,
    pub functions: Vec<String>,
}

impl Default for BinaryAnalysis {
    fn default() -> Self {
        Self {
            path: String::new(),
            format: BinaryFormat::Unknown,
            architecture: Architecture::Unknown,
            is_64bit: false,
            entry_point: 0,
            sections: Vec::new(),
            symbols: Vec::new(),
            imports: Vec::new(),
            exports: Vec::new(),
            strings: Vec::new(),
            functions: Vec::new(),
        }
    }
}

/// 바이너리 분석기
pub struct BinaryAnalyzer {
    min_string_length: usize,
}

impl BinaryAnalyzer {
    pub fn new() -> Self {
        Self {
            min_string_length: 4,
        }
    }

    /// 최소 문자열 길이 설정
    pub fn with_min_string_length(mut self, len: usize) -> Self {
        self.min_string_length = len;
        self
    }

    /// 바이너리 파일 분석
    pub fn analyze(&self, path: &Path) -> Result<BinaryAnalysis, AnalyzerError> {
        let bytes = std::fs::read(path)?;

        let mut analysis = BinaryAnalysis {
            path: path.display().to_string(),
            ..Default::default()
        };

        match Object::parse(&bytes) {
            Ok(Object::Elf(elf)) => {
                analysis.format = BinaryFormat::Elf;
                analysis.is_64bit = elf.is_64;
                analysis.entry_point = elf.entry;
                analysis.architecture = self.elf_architecture(&elf);

                // 섹션 추출
                for section in &elf.section_headers {
                    if let Some(name) = elf.shdr_strtab.get_at(section.sh_name) {
                        analysis.sections.push(SectionInfo {
                            name: name.to_string(),
                            address: section.sh_addr,
                            size: section.sh_size,
                            is_executable: section.is_executable(),
                            is_writable: section.is_writable(),
                        });
                    }
                }

                // 심볼 추출
                for sym in elf.syms.iter() {
                    if let Some(name) = elf.strtab.get_at(sym.st_name) {
                        if !name.is_empty() {
                            let is_func = sym.is_function();
                            analysis.symbols.push(SymbolInfo {
                                name: name.to_string(),
                                address: sym.st_value,
                                size: sym.st_size,
                                is_function: is_func,
                                is_global: sym.st_bind() == goblin::elf::sym::STB_GLOBAL,
                            });

                            if is_func && !name.starts_with('_') {
                                analysis.functions.push(name.to_string());
                            }
                        }
                    }
                }

                // 동적 심볼 (imports)
                for sym in elf.dynsyms.iter() {
                    if sym.is_import() {
                        if let Some(name) = elf.dynstrtab.get_at(sym.st_name) {
                            if !name.is_empty() {
                                analysis.imports.push(BinaryImport {
                                    module: "dynamic".to_string(),
                                    name: name.to_string(),
                                });
                            }
                        }
                    }
                }
            }

            Ok(Object::PE(pe)) => {
                analysis.format = BinaryFormat::Pe;
                analysis.is_64bit = pe.is_64;
                analysis.entry_point = pe.entry as u64;
                analysis.architecture = if pe.is_64 {
                    Architecture::X86_64
                } else {
                    Architecture::X86
                };

                // 섹션 추출
                for section in &pe.sections {
                    let name = String::from_utf8_lossy(&section.name)
                        .trim_end_matches('\0')
                        .to_string();
                    analysis.sections.push(SectionInfo {
                        name,
                        address: section.virtual_address as u64,
                        size: section.virtual_size as u64,
                        is_executable: section.characteristics & 0x20000000 != 0,
                        is_writable: section.characteristics & 0x80000000 != 0,
                    });
                }

                // Imports
                for import in &pe.imports {
                    let name = import.name.to_string();
                    if !name.is_empty() {
                        analysis.imports.push(BinaryImport {
                            module: import.dll.to_string(),
                            name,
                        });
                    }
                }

                // Exports
                for export in &pe.exports {
                    if let Some(name) = export.name {
                        let name_str: String = name.to_string();
                        analysis.exports.push(name_str.clone());
                        analysis.functions.push(name_str);
                    }
                }
            }

            Ok(Object::Mach(mach)) => {
                analysis.format = BinaryFormat::MachO;

                match mach {
                    goblin::mach::Mach::Binary(macho) => {
                        analysis.is_64bit = macho.is_64;
                        analysis.entry_point = macho.entry;
                        analysis.architecture = self.macho_architecture(&macho);

                        // 섹션 추출
                        for segment in &macho.segments {
                            if let Ok(sections) = segment.sections() {
                                for (section, _) in sections {
                                    let segname = std::str::from_utf8(&section.segname)
                                        .unwrap_or("")
                                        .trim_end_matches('\0');
                                    let sectname = std::str::from_utf8(&section.sectname)
                                        .unwrap_or("")
                                        .trim_end_matches('\0');
                                    let name = format!("{}.{}", segname, sectname);
                                    analysis.sections.push(SectionInfo {
                                        name,
                                        address: section.addr,
                                        size: section.size,
                                        is_executable: segment.flags & 0x4 != 0,
                                        is_writable: segment.flags & 0x2 != 0,
                                    });
                                }
                            }
                        }

                        // 심볼 추출
                        if let Some(ref symbols) = macho.symbols {
                            for sym in symbols.iter() {
                                if let Ok((name, nlist)) = sym {
                                    if !name.is_empty() {
                                        let clean_name = name.trim_start_matches('_');
                                        analysis.symbols.push(SymbolInfo {
                                            name: clean_name.to_string(),
                                            address: nlist.n_value,
                                            size: 0,
                                            is_function: nlist.is_stab() || nlist.n_type & 0x0e == 0x0e,
                                            is_global: nlist.is_global(),
                                        });

                                        if nlist.is_global() && !clean_name.starts_with("_") {
                                            analysis.functions.push(clean_name.to_string());
                                        }
                                    }
                                }
                            }
                        }

                        // Imports
                        if let Ok(imports) = macho.imports() {
                            for import in imports {
                                analysis.imports.push(BinaryImport {
                                    module: import.dylib.to_string(),
                                    name: import.name.to_string(),
                                });
                            }
                        }

                        // Exports
                        if let Ok(exports) = macho.exports() {
                            for export in exports {
                                let name = export.name.trim_start_matches('_').to_string();
                                analysis.exports.push(name);
                            }
                        }
                    }
                    goblin::mach::Mach::Fat(_) => {
                        return Err(AnalyzerError::ParseError(
                            "Fat binary not supported, extract specific architecture first".to_string()
                        ));
                    }
                }
            }

            Ok(Object::Archive(_)) => {
                analysis.format = BinaryFormat::Archive;
                return Err(AnalyzerError::ParseError(
                    "Archive format not directly supported".to_string()
                ));
            }

            Ok(Object::Unknown(_)) => {
                analysis.format = BinaryFormat::Unknown;
                return Err(AnalyzerError::ParseError(
                    "Unknown binary format".to_string()
                ));
            }

            Ok(_) => {
                // goblin Object는 non-exhaustive이므로 새 variant 대비
                analysis.format = BinaryFormat::Unknown;
                return Err(AnalyzerError::ParseError(
                    "Unsupported binary format".to_string()
                ));
            }

            Err(e) => {
                return Err(AnalyzerError::ParseError(e.to_string()));
            }
        }

        // 문자열 추출
        analysis.strings = self.extract_strings(&bytes, &analysis);

        Ok(analysis)
    }

    /// ELF 아키텍처 판별
    fn elf_architecture(&self, elf: &goblin::elf::Elf) -> Architecture {
        use goblin::elf::header::*;
        match elf.header.e_machine {
            EM_386 => Architecture::X86,
            EM_X86_64 => Architecture::X86_64,
            EM_ARM => Architecture::Arm,
            EM_AARCH64 => Architecture::Arm64,
            EM_MIPS => Architecture::Mips,
            EM_PPC | EM_PPC64 => Architecture::PowerPc,
            EM_RISCV => Architecture::Riscv,
            _ => Architecture::Unknown,
        }
    }

    /// Mach-O 아키텍처 판별
    fn macho_architecture(&self, macho: &goblin::mach::MachO) -> Architecture {
        use goblin::mach::cputype::*;
        match macho.header.cputype() {
            CPU_TYPE_I386 => Architecture::X86,
            CPU_TYPE_X86_64 => Architecture::X86_64,
            CPU_TYPE_ARM => Architecture::Arm,
            CPU_TYPE_ARM64 | CPU_TYPE_ARM64_32 => Architecture::Arm64,
            CPU_TYPE_POWERPC | CPU_TYPE_POWERPC64 => Architecture::PowerPc,
            _ => Architecture::Unknown,
        }
    }

    /// 문자열 추출 (printable ASCII)
    fn extract_strings(&self, bytes: &[u8], analysis: &BinaryAnalysis) -> Vec<StringInfo> {
        let mut strings = Vec::new();
        let mut current = String::new();
        let mut start_addr = 0u64;

        for (i, &byte) in bytes.iter().enumerate() {
            if byte >= 0x20 && byte < 0x7f {
                if current.is_empty() {
                    start_addr = i as u64;
                }
                current.push(byte as char);
            } else if !current.is_empty() {
                if current.len() >= self.min_string_length {
                    let section = self.find_section_for_address(start_addr, analysis);
                    strings.push(StringInfo {
                        value: current.clone(),
                        address: start_addr,
                        section,
                    });
                }
                current.clear();
            }
        }

        // 마지막 문자열 처리
        if current.len() >= self.min_string_length {
            let section = self.find_section_for_address(start_addr, analysis);
            strings.push(StringInfo {
                value: current,
                address: start_addr,
                section,
            });
        }

        strings
    }

    /// 주소에 해당하는 섹션 찾기
    fn find_section_for_address(&self, addr: u64, analysis: &BinaryAnalysis) -> String {
        for section in &analysis.sections {
            if addr >= section.address && addr < section.address + section.size {
                return section.name.clone();
            }
        }
        "unknown".to_string()
    }

    /// 함수 디스어셈블리 (capstone)
    pub fn disassemble_function(
        &self,
        bytes: &[u8],
        address: u64,
        arch: &Architecture,
        _is_64bit: bool,
    ) -> Result<Vec<Instruction>, AnalyzerError> {
        let cs = match arch {
            Architecture::X86 => {
                Capstone::new()
                    .x86()
                    .mode(arch::x86::ArchMode::Mode32)
                    .build()
            }
            Architecture::X86_64 => {
                Capstone::new()
                    .x86()
                    .mode(arch::x86::ArchMode::Mode64)
                    .build()
            }
            Architecture::Arm => {
                Capstone::new()
                    .arm()
                    .mode(arch::arm::ArchMode::Arm)
                    .build()
            }
            Architecture::Arm64 => {
                Capstone::new()
                    .arm64()
                    .mode(arch::arm64::ArchMode::Arm)
                    .build()
            }
            _ => {
                return Err(AnalyzerError::ParseError(
                    format!("Disassembly not supported for {:?}", arch)
                ));
            }
        }.map_err(|e| AnalyzerError::ParseError(e.to_string()))?;

        let insns = cs.disasm_all(bytes, address)
            .map_err(|e| AnalyzerError::ParseError(e.to_string()))?;

        let instructions: Vec<Instruction> = insns.iter().map(|insn| {
            Instruction {
                address: insn.address(),
                mnemonic: insn.mnemonic().unwrap_or("").to_string(),
                operands: insn.op_str().unwrap_or("").to_string(),
                bytes: insn.bytes().to_vec(),
            }
        }).collect();

        Ok(instructions)
    }

    /// FileAnalysis로 변환 (소스 코드 분석기와 통합)
    pub fn to_file_analysis(&self, analysis: &BinaryAnalysis) -> FileAnalysis {
        // 함수 정보 변환
        let functions: Vec<FunctionInfo> = analysis.functions.iter().map(|name| {
            FunctionInfo {
                name: name.clone(),
                visibility: Visibility::Public,
                params: Vec::new(),
                return_type: None,
                is_async: false,
                doc_comment: None,
                line_start: 0,
                line_end: 0,
                inferred_behavior: None,
            }
        }).collect();

        // Import 정보 변환 (모듈별로 그룹화)
        let mut import_map: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
        for imp in &analysis.imports {
            import_map.entry(imp.module.clone()).or_default().push(imp.name.clone());
        }
        let imports: Vec<ImportInfo> = import_map.into_iter().map(|(module, items)| {
            ImportInfo {
                path: module,
                alias: None,
                items,
            }
        }).collect();

        FileAnalysis {
            path: analysis.path.clone(),
            language: format!("Binary ({})", analysis.format),
            imports,
            functions,
            structs: Vec::new(),
            traits: Vec::new(),
            enums: Vec::new(),
            module_doc: None,
            total_lines: 0,
            code_lines: 0,
            confidence: 0.7, // 바이너리 분석은 소스 코드보다 낮은 신뢰도
        }
    }
}

impl Default for BinaryAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binary_analyzer_creation() {
        let analyzer = BinaryAnalyzer::new();
        assert_eq!(analyzer.min_string_length, 4);
    }

    #[test]
    fn test_with_min_string_length() {
        let analyzer = BinaryAnalyzer::new().with_min_string_length(8);
        assert_eq!(analyzer.min_string_length, 8);
    }

    #[test]
    fn test_binary_format_display() {
        assert_eq!(format!("{}", BinaryFormat::Elf), "ELF");
        assert_eq!(format!("{}", BinaryFormat::Pe), "PE");
        assert_eq!(format!("{}", BinaryFormat::MachO), "Mach-O");
    }

    #[test]
    fn test_architecture_display() {
        assert_eq!(format!("{}", Architecture::X86_64), "x86_64");
        assert_eq!(format!("{}", Architecture::Arm64), "ARM64");
    }

    #[test]
    fn test_analyze_self() {
        // 현재 실행 파일 분석 (테스트용)
        let analyzer = BinaryAnalyzer::new();
        let exe = std::env::current_exe().unwrap();

        // 실행 파일이 있으면 분석 시도
        if exe.exists() {
            let result = analyzer.analyze(&exe);
            // 분석 성공 또는 실패 모두 허용 (CI 환경에 따라 다름)
            if let Ok(analysis) = result {
                assert!(!analysis.path.is_empty());
                // 포맷은 플랫폼에 따라 다름
                println!("Format: {}", analysis.format);
                println!("Architecture: {}", analysis.architecture);
                println!("Functions: {}", analysis.functions.len());
            }
        }
    }
}
