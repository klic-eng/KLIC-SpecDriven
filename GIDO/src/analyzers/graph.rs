//! # Binary Graph Generator
//!
//! 바이너리 분석 결과를 Mermaid/DOT 그래프로 변환
//! RzWeb 스타일의 시각화 지원

use super::binary::BinaryAnalysis;
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

/// 그래프 출력 형식
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GraphFormat {
    Mermaid,
    Dot,
}

/// 그래프 종류
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GraphType {
    /// 섹션 레이아웃 (메모리 맵)
    SectionMap,
    /// 임포트 의존성 그래프
    ImportGraph,
    /// 함수 목록 트리
    FunctionTree,
    /// 전체 요약 그래프
    Overview,
}

/// 그래프 생성기
pub struct GraphGenerator {
    format: GraphFormat,
}

impl GraphGenerator {
    pub fn new(format: GraphFormat) -> Self {
        Self { format }
    }

    pub fn mermaid() -> Self {
        Self::new(GraphFormat::Mermaid)
    }

    pub fn dot() -> Self {
        Self::new(GraphFormat::Dot)
    }

    /// 섹션 맵 생성 (메모리 레이아웃)
    pub fn section_map(&self, analysis: &BinaryAnalysis) -> String {
        match self.format {
            GraphFormat::Mermaid => self.section_map_mermaid(analysis),
            GraphFormat::Dot => self.section_map_dot(analysis),
        }
    }

    fn section_map_mermaid(&self, analysis: &BinaryAnalysis) -> String {
        let mut mmd = String::from("---\n");
        mmd.push_str(&format!("title: {} Section Map\n", analysis.path));
        mmd.push_str("---\n");
        mmd.push_str("flowchart TB\n");
        mmd.push_str("    subgraph Memory[\"Memory Layout\"]\n");
        mmd.push_str("        direction TB\n");

        // 섹션을 주소 순으로 정렬
        let mut sections: Vec<_> = analysis
            .sections
            .iter()
            .filter(|s| !s.name.is_empty() && s.size > 0)
            .collect();
        sections.sort_by_key(|s| s.address);

        for (i, section) in sections.iter().enumerate() {
            let color = if section.is_executable {
                ":::exec"
            } else if section.is_writable {
                ":::write"
            } else {
                ":::read"
            };

            let size_str = if section.size >= 1024 * 1024 {
                format!("{:.1} MB", section.size as f64 / (1024.0 * 1024.0))
            } else if section.size >= 1024 {
                format!("{:.1} KB", section.size as f64 / 1024.0)
            } else {
                format!("{} B", section.size)
            };

            let safe_name = section.name.replace(".", "_").replace("-", "_");
            mmd.push_str(&format!(
                "        {}[\"{}<br/>0x{:x}<br/>{}\"]{}\n",
                safe_name, section.name, section.address, size_str, color
            ));

            // 연결선
            if i > 0 {
                let prev_name = sections[i - 1].name.replace(".", "_").replace("-", "_");
                mmd.push_str(&format!("        {} --> {}\n", prev_name, safe_name));
            }
        }

        mmd.push_str("    end\n\n");

        // 스타일 정의 (라이트/다크 모드 호환)
        mmd.push_str("    classDef exec fill:#dc3545,stroke:#333,stroke-width:2px,color:#fff\n");
        mmd.push_str("    classDef write fill:#28a745,stroke:#333,stroke-width:2px,color:#fff\n");
        mmd.push_str("    classDef read fill:#6c757d,stroke:#333,stroke-width:2px,color:#fff\n");

        mmd
    }

    fn section_map_dot(&self, analysis: &BinaryAnalysis) -> String {
        let mut dot = String::from("digraph SectionMap {\n");
        dot.push_str("    rankdir=TB;\n");
        dot.push_str("    node [shape=record, fontname=\"Courier\"];\n\n");

        let mut sections: Vec<_> = analysis
            .sections
            .iter()
            .filter(|s| !s.name.is_empty() && s.size > 0)
            .collect();
        sections.sort_by_key(|s| s.address);

        for section in &sections {
            let color = if section.is_executable {
                "red"
            } else if section.is_writable {
                "green"
            } else {
                "gray"
            };

            let safe_name = section.name.replace(".", "_").replace("-", "_");
            dot.push_str(&format!(
                "    {} [label=\"{}\\n0x{:x}\\n{} bytes\", fillcolor={}, style=filled];\n",
                safe_name, section.name, section.address, section.size, color
            ));
        }

        dot.push('\n');

        // 연결
        for i in 1..sections.len() {
            let prev = sections[i - 1].name.replace(".", "_").replace("-", "_");
            let curr = sections[i].name.replace(".", "_").replace("-", "_");
            dot.push_str(&format!("    {} -> {};\n", prev, curr));
        }

        dot.push_str("}\n");
        dot
    }

    /// 임포트 의존성 그래프
    pub fn import_graph(&self, analysis: &BinaryAnalysis) -> String {
        match self.format {
            GraphFormat::Mermaid => self.import_graph_mermaid(analysis),
            GraphFormat::Dot => self.import_graph_dot(analysis),
        }
    }

    fn import_graph_mermaid(&self, analysis: &BinaryAnalysis) -> String {
        let mut mmd = String::from("---\n");
        mmd.push_str(&format!("title: {} Import Dependencies\n", analysis.path));
        mmd.push_str("---\n");
        mmd.push_str("flowchart LR\n");

        // 모듈별 그룹화
        let mut modules: HashMap<&str, Vec<&str>> = HashMap::new();
        for import in &analysis.imports {
            modules
                .entry(&import.module)
                .or_default()
                .push(&import.name);
        }

        // 바이너리 노드
        let binary_name = Path::new(&analysis.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("binary");
        mmd.push_str(&format!(
            "    BINARY((\"{}\\n{}\\n{}\")):::binary\n",
            binary_name, analysis.format, analysis.architecture
        ));

        // 모듈별 서브그래프
        for (module, funcs) in &modules {
            let safe_module = module.replace(".", "_").replace("-", "_").replace("/", "_");
            mmd.push_str(&format!("    subgraph {}[\"{}\"]\n", safe_module, module));

            // 함수 최대 10개만 표시
            let display_funcs: Vec<_> = funcs.iter().take(10).collect();
            for func in &display_funcs {
                let safe_func = format!(
                    "{}_{}",
                    safe_module,
                    func.replace("@", "_").replace(".", "_").replace("-", "_")
                );
                mmd.push_str(&format!("        {}[\"{}\"]\n", safe_func, func));
            }

            if funcs.len() > 10 {
                mmd.push_str(&format!(
                    "        {}_more[\"... +{} more\"]\n",
                    safe_module,
                    funcs.len() - 10
                ));
            }

            mmd.push_str("    end\n");

            // 바이너리에서 모듈로 연결
            mmd.push_str(&format!("    BINARY --> {}\n", safe_module));
        }

        mmd.push_str(
            "\n    classDef binary fill:#dc3545,stroke:#333,stroke-width:2px,color:#fff\n",
        );
        mmd
    }

    fn import_graph_dot(&self, analysis: &BinaryAnalysis) -> String {
        let mut dot = String::from("digraph ImportGraph {\n");
        dot.push_str("    rankdir=LR;\n");
        dot.push_str("    node [shape=box, fontname=\"Courier\"];\n\n");

        let binary_name = Path::new(&analysis.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("binary");

        dot.push_str(&format!(
            "    binary [label=\"{}\\n{}\\n{}\", shape=ellipse, fillcolor=red, style=filled];\n",
            binary_name, analysis.format, analysis.architecture
        ));

        let mut modules: HashMap<&str, Vec<&str>> = HashMap::new();
        for import in &analysis.imports {
            modules
                .entry(&import.module)
                .or_default()
                .push(&import.name);
        }

        for (module, funcs) in &modules {
            let safe_module = module.replace(".", "_").replace("-", "_").replace("/", "_");

            dot.push_str(&format!("    subgraph cluster_{} {{\n", safe_module));
            dot.push_str(&format!("        label=\"{}\";\n", module));

            for (i, func) in funcs.iter().take(10).enumerate() {
                dot.push_str(&format!(
                    "        {}_{} [label=\"{}\"];\n",
                    safe_module, i, func
                ));
            }

            dot.push_str("    }\n");
            dot.push_str(&format!(
                "    binary -> {}_{} [lhead=cluster_{}];\n",
                safe_module, 0, safe_module
            ));
        }

        dot.push_str("}\n");
        dot
    }

    /// 함수 트리
    pub fn function_tree(&self, analysis: &BinaryAnalysis) -> String {
        match self.format {
            GraphFormat::Mermaid => self.function_tree_mermaid(analysis),
            GraphFormat::Dot => self.function_tree_dot(analysis),
        }
    }

    fn function_tree_mermaid(&self, analysis: &BinaryAnalysis) -> String {
        let mut mmd = String::from("---\n");
        mmd.push_str(&format!("title: {} Functions\n", analysis.path));
        mmd.push_str("---\n");
        mmd.push_str("flowchart TD\n");

        // 함수를 접두사로 그룹화
        let mut groups: HashMap<String, Vec<&String>> = HashMap::new();
        for func in &analysis.functions {
            let prefix = func.split('_').next().unwrap_or("other").to_string();
            groups.entry(prefix).or_default().push(func);
        }

        let binary_name = Path::new(&analysis.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("binary");

        mmd.push_str(&format!(
            "    ROOT((\"{}\\n{} functions\")):::root\n",
            binary_name,
            analysis.functions.len()
        ));

        for (prefix, funcs) in groups.iter().take(15) {
            let safe_prefix = prefix.replace(".", "_").replace("-", "_");
            mmd.push_str(&format!(
                "    subgraph {}_group[\"{}* ({})\"]\n",
                safe_prefix,
                prefix,
                funcs.len()
            ));

            for (i, func) in funcs.iter().take(5).enumerate() {
                let safe_func = format!("{}_{}", safe_prefix, i);
                let short_name = if func.len() > 30 {
                    format!("{}...", &func[..27])
                } else {
                    func.to_string()
                };
                mmd.push_str(&format!("        {}[\"{}\"]\n", safe_func, short_name));
            }

            if funcs.len() > 5 {
                mmd.push_str(&format!(
                    "        {}_more[\"... +{}\"]\n",
                    safe_prefix,
                    funcs.len() - 5
                ));
            }

            mmd.push_str("    end\n");
            mmd.push_str(&format!("    ROOT --> {}_group\n", safe_prefix));
        }

        if groups.len() > 15 {
            mmd.push_str(&format!(
                "    MORE[\"... +{} groups\"]\n",
                groups.len() - 15
            ));
            mmd.push_str("    ROOT --> MORE\n");
        }

        mmd.push_str("\n    classDef root fill:#007bff,stroke:#333,stroke-width:2px,color:#fff\n");
        mmd
    }

    fn function_tree_dot(&self, analysis: &BinaryAnalysis) -> String {
        let mut dot = String::from("digraph FunctionTree {\n");
        dot.push_str("    rankdir=TD;\n");
        dot.push_str("    node [shape=box, fontname=\"Courier\"];\n\n");

        dot.push_str(&format!(
            "    root [label=\"{}\\n{} functions\", shape=ellipse, fillcolor=blue, style=filled, fontcolor=white];\n",
            analysis.path, analysis.functions.len()
        ));

        for (i, func) in analysis.functions.iter().take(50).enumerate() {
            dot.push_str(&format!("    func_{} [label=\"{}\"];\n", i, func));
            dot.push_str(&format!("    root -> func_{};\n", i));
        }

        dot.push_str("}\n");
        dot
    }

    /// 전체 개요 그래프
    pub fn overview(&self, analysis: &BinaryAnalysis) -> String {
        match self.format {
            GraphFormat::Mermaid => self.overview_mermaid(analysis),
            GraphFormat::Dot => self.overview_dot(analysis),
        }
    }

    fn overview_mermaid(&self, analysis: &BinaryAnalysis) -> String {
        let mut mmd = String::from("---\n");
        mmd.push_str(&format!("title: {} Binary Overview\n", analysis.path));
        mmd.push_str("---\n");
        mmd.push_str("flowchart TB\n\n");

        let binary_name = Path::new(&analysis.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("binary");

        // 메인 바이너리 정보
        mmd.push_str(&format!(
            "    BINARY{{\"🔬 {}\\n{}\\n{}\\n{}bit\"}}:::binary\n",
            binary_name,
            analysis.format,
            analysis.architecture,
            if analysis.is_64bit { 64 } else { 32 }
        ));

        // 섹션 요약
        let exec_sections: Vec<_> = analysis
            .sections
            .iter()
            .filter(|s| s.is_executable && s.size > 0)
            .collect();
        let data_sections: Vec<_> = analysis
            .sections
            .iter()
            .filter(|s| !s.is_executable && s.is_writable && s.size > 0)
            .collect();
        let ro_sections: Vec<_> = analysis
            .sections
            .iter()
            .filter(|s| !s.is_executable && !s.is_writable && s.size > 0)
            .collect();

        let total_exec: u64 = exec_sections.iter().map(|s| s.size).sum();
        let total_data: u64 = data_sections.iter().map(|s| s.size).sum();
        let total_ro: u64 = ro_sections.iter().map(|s| s.size).sum();

        mmd.push_str("    subgraph Sections[\"📦 Sections\"]\n");
        mmd.push_str(&format!(
            "        EXEC[\"🔴 Executable\\n{} sections\\n{}\"]:::exec\n",
            exec_sections.len(),
            format_size(total_exec)
        ));
        mmd.push_str(&format!(
            "        DATA[\"🟢 Writable\\n{} sections\\n{}\"]:::write\n",
            data_sections.len(),
            format_size(total_data)
        ));
        mmd.push_str(&format!(
            "        RODATA[\"⚪ Read-only\\n{} sections\\n{}\"]:::read\n",
            ro_sections.len(),
            format_size(total_ro)
        ));
        mmd.push_str("    end\n\n");

        // 심볼/함수 요약
        mmd.push_str("    subgraph Symbols[\"🔣 Symbols\"]\n");
        mmd.push_str(&format!(
            "        SYMS[\"Total: {}\"]\n",
            analysis.symbols.len()
        ));
        mmd.push_str(&format!(
            "        FUNCS[\"Functions: {}\"]\n",
            analysis.functions.len()
        ));
        mmd.push_str(&format!(
            "        IMPORTS[\"Imports: {}\"]\n",
            analysis.imports.len()
        ));
        mmd.push_str(&format!(
            "        EXPORTS[\"Exports: {}\"]\n",
            analysis.exports.len()
        ));
        mmd.push_str("    end\n\n");

        // 문자열 요약
        mmd.push_str("    subgraph Strings[\"📝 Strings\"]\n");
        mmd.push_str(&format!(
            "        STRS[\"Total: {}\"]\n",
            analysis.strings.len()
        ));
        mmd.push_str("    end\n\n");

        // 연결
        mmd.push_str("    BINARY --> Sections\n");
        mmd.push_str("    BINARY --> Symbols\n");
        mmd.push_str("    BINARY --> Strings\n");

        // 스타일 (라이트/다크 모드 호환)
        mmd.push_str(
            "\n    classDef binary fill:#6f42c1,stroke:#333,stroke-width:2px,color:#fff\n",
        );
        mmd.push_str("    classDef exec fill:#dc3545,stroke:#333,stroke-width:2px,color:#fff\n");
        mmd.push_str("    classDef write fill:#28a745,stroke:#333,stroke-width:2px,color:#fff\n");
        mmd.push_str("    classDef read fill:#6c757d,stroke:#333,stroke-width:2px,color:#fff\n");

        mmd
    }

    fn overview_dot(&self, analysis: &BinaryAnalysis) -> String {
        let mut dot = String::from("digraph Overview {\n");
        dot.push_str("    rankdir=TB;\n");
        dot.push_str("    node [shape=box, fontname=\"Arial\"];\n\n");

        dot.push_str(&format!(
            "    binary [label=\"{}\\n{}\\n{}\", shape=diamond, fillcolor=purple, style=filled, fontcolor=white];\n",
            analysis.path, analysis.format, analysis.architecture
        ));

        dot.push_str(&format!(
            "    sections [label=\"Sections: {}\"];\n",
            analysis.sections.len()
        ));
        dot.push_str(&format!(
            "    symbols [label=\"Symbols: {}\"];\n",
            analysis.symbols.len()
        ));
        dot.push_str(&format!(
            "    functions [label=\"Functions: {}\"];\n",
            analysis.functions.len()
        ));
        dot.push_str(&format!(
            "    imports [label=\"Imports: {}\"];\n",
            analysis.imports.len()
        ));
        dot.push_str(&format!(
            "    strings [label=\"Strings: {}\"];\n",
            analysis.strings.len()
        ));

        dot.push_str("    binary -> sections;\n");
        dot.push_str("    binary -> symbols;\n");
        dot.push_str("    binary -> functions;\n");
        dot.push_str("    binary -> imports;\n");
        dot.push_str("    binary -> strings;\n");

        dot.push_str("}\n");
        dot
    }

    /// 모든 그래프를 하나의 문서로 결합
    pub fn full_report(&self, analysis: &BinaryAnalysis) -> String {
        let mut report = String::new();

        match self.format {
            GraphFormat::Mermaid => {
                report.push_str("# Binary Analysis Report\n\n");
                report.push_str(&format!("**File:** {}\n\n", analysis.path));
                report.push_str(&format!(
                    "**Format:** {} | **Arch:** {} | **Bits:** {}\n\n",
                    analysis.format,
                    analysis.architecture,
                    if analysis.is_64bit { 64 } else { 32 }
                ));

                report.push_str("## Overview\n\n```mermaid\n");
                report.push_str(&self.overview(analysis));
                report.push_str("```\n\n");

                report.push_str("## Section Map\n\n```mermaid\n");
                report.push_str(&self.section_map(analysis));
                report.push_str("```\n\n");

                report.push_str("## Import Dependencies\n\n```mermaid\n");
                report.push_str(&self.import_graph(analysis));
                report.push_str("```\n\n");

                report.push_str("## Function Tree\n\n```mermaid\n");
                report.push_str(&self.function_tree(analysis));
                report.push_str("```\n\n");
            }
            GraphFormat::Dot => {
                report.push_str(&self.overview(analysis));
            }
        }

        report
    }
}

/// 파일 크기 포맷
fn format_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{} B", bytes)
    }
}

/// PDF 변환기 (mmdc CLI 사용) - Mermaid 전용
pub struct PdfConverter;

/// Graphviz 변환기 (dot CLI 사용) - DOT 전용
pub struct GraphvizConverter;

impl PdfConverter {
    /// mmdc 경로 찾기
    fn find_mmdc() -> Option<String> {
        // 1. PATH에서 찾기
        if Command::new("mmdc")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some("mmdc".to_string());
        }

        // 2. 일반적인 npm global 경로들 확인
        let home = std::env::var("HOME").unwrap_or_default();
        let common_paths = [
            format!("{}/.npm-global/bin/mmdc", home),
            format!("{}/node_modules/.bin/mmdc", home),
            "/usr/local/bin/mmdc".to_string(),
            "/usr/bin/mmdc".to_string(),
            format!("{}/AppData/Roaming/npm/mmdc.cmd", home), // Windows
        ];

        for path in &common_paths {
            let p = Path::new(path);
            if p.exists() {
                return Some(path.clone());
            }
        }

        // 3. nvm 경로 검색 (디렉토리 순회)
        let nvm_path = Path::new(&home).join(".nvm/versions/node");
        if nvm_path.exists() {
            if let Ok(entries) = std::fs::read_dir(&nvm_path) {
                for entry in entries.flatten() {
                    let mmdc = entry.path().join("bin/mmdc");
                    if mmdc.exists() {
                        return Some(mmdc.to_string_lossy().to_string());
                    }
                }
            }
        }

        None
    }

    /// mmdc (mermaid-cli) 설치 여부 확인
    pub fn is_available() -> bool {
        Self::find_mmdc().is_some()
    }

    /// Mermaid 파일을 PDF로 변환
    pub fn convert(input: &Path, output: &Path) -> Result<(), String> {
        let mmdc_path = Self::find_mmdc().ok_or_else(|| {
            "mmdc (mermaid-cli) not found. Install with: npm install -g @mermaid-js/mermaid-cli"
                .to_string()
        })?;

        let status = Command::new(&mmdc_path)
            .args([
                "-i",
                input.to_str().unwrap_or(""),
                "-o",
                output.to_str().unwrap_or(""),
                "-b",
                "white",
                "-t",
                "default",
            ])
            .status()
            .map_err(|e| format!("Failed to run mmdc: {}", e))?;

        if status.success() {
            Ok(())
        } else {
            Err("mmdc conversion failed".to_string())
        }
    }

    /// Mermaid 문자열을 직접 PDF로 변환
    pub fn convert_string(mermaid: &str, output: &Path) -> Result<(), String> {
        // 임시 파일 생성
        let temp_dir = std::env::temp_dir();
        let temp_file = temp_dir.join("gido_mermaid_temp.mmd");

        std::fs::write(&temp_file, mermaid)
            .map_err(|e| format!("Failed to write temp file: {}", e))?;

        let result = Self::convert(&temp_file, output);

        // 정리
        let _ = std::fs::remove_file(&temp_file);

        result
    }
}

impl GraphvizConverter {
    /// dot 명령어 경로 찾기
    fn find_dot() -> Option<String> {
        // 1. PATH에서 찾기
        if Command::new("dot")
            .arg("-V")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some("dot".to_string());
        }

        // 2. 일반적인 설치 경로들 확인
        let common_paths = [
            "/usr/bin/dot",
            "/usr/local/bin/dot",
            "/opt/homebrew/bin/dot", // macOS Homebrew ARM
            "C:\\Program Files\\Graphviz\\bin\\dot.exe",
            "C:\\Program Files (x86)\\Graphviz\\bin\\dot.exe",
        ];

        for path in &common_paths {
            if Path::new(path).exists() {
                return Some(path.to_string());
            }
        }

        None
    }

    /// Graphviz (dot) 설치 여부 확인
    pub fn is_available() -> bool {
        Self::find_dot().is_some()
    }

    /// DOT 파일을 PDF로 변환
    pub fn to_pdf(input: &Path, output: &Path) -> Result<(), String> {
        Self::convert(input, output, "pdf")
    }

    /// DOT 파일을 SVG로 변환
    pub fn to_svg(input: &Path, output: &Path) -> Result<(), String> {
        Self::convert(input, output, "svg")
    }

    /// DOT 파일을 PNG로 변환
    pub fn to_png(input: &Path, output: &Path) -> Result<(), String> {
        Self::convert(input, output, "png")
    }

    /// DOT 파일 변환 (공통)
    fn convert(input: &Path, output: &Path, format: &str) -> Result<(), String> {
        let dot_path = Self::find_dot()
            .ok_or_else(|| "Graphviz (dot) not found. Install with: apt install graphviz / brew install graphviz".to_string())?;

        let status = Command::new(&dot_path)
            .args([
                &format!("-T{}", format),
                "-o",
                output.to_str().unwrap_or(""),
                input.to_str().unwrap_or(""),
            ])
            .status()
            .map_err(|e| format!("Failed to run dot: {}", e))?;

        if status.success() {
            Ok(())
        } else {
            Err("dot conversion failed".to_string())
        }
    }

    /// DOT 문자열을 직접 PDF로 변환
    pub fn convert_string_to_pdf(dot: &str, output: &Path) -> Result<(), String> {
        Self::convert_string(dot, output, "pdf")
    }

    /// DOT 문자열을 직접 SVG로 변환
    pub fn convert_string_to_svg(dot: &str, output: &Path) -> Result<(), String> {
        Self::convert_string(dot, output, "svg")
    }

    /// DOT 문자열을 직접 PNG로 변환
    pub fn convert_string_to_png(dot: &str, output: &Path) -> Result<(), String> {
        Self::convert_string(dot, output, "png")
    }

    /// DOT 문자열 변환 (공통)
    fn convert_string(dot: &str, output: &Path, format: &str) -> Result<(), String> {
        // 임시 파일 생성
        let temp_dir = std::env::temp_dir();
        let temp_file = temp_dir.join("gido_dot_temp.dot");

        std::fs::write(&temp_file, dot).map_err(|e| format!("Failed to write temp file: {}", e))?;

        let result = Self::convert(&temp_file, output, format);

        // 정리
        let _ = std::fs::remove_file(&temp_file);

        result
    }

    /// 바이너리 분석 결과에서 DOT 그래프 생성
    pub fn binary_overview_dot(analysis: &BinaryAnalysis) -> String {
        let mut dot = String::from("digraph BinaryOverview {\n");
        dot.push_str("    rankdir=TB;\n");
        dot.push_str("    node [shape=box, fontname=\"Helvetica\", fontsize=10];\n");
        dot.push_str("    edge [fontname=\"Helvetica\", fontsize=8];\n\n");

        let binary_name = Path::new(&analysis.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("binary");

        // 메인 바이너리 노드
        dot.push_str(&format!(
            "    binary [label=\"{}\\n{}\\n{}\\n{}bit\", shape=diamond, fillcolor=\"#6f42c1\", style=filled, fontcolor=white];\n",
            binary_name, analysis.format, analysis.architecture,
            if analysis.is_64bit { 64 } else { 32 }
        ));

        // 섹션 클러스터
        dot.push_str("    subgraph cluster_sections {\n");
        dot.push_str("        label=\"Sections\";\n");
        dot.push_str("        style=rounded;\n");

        let exec_count = analysis.sections.iter().filter(|s| s.is_executable).count();
        let write_count = analysis
            .sections
            .iter()
            .filter(|s| s.is_writable && !s.is_executable)
            .count();
        let ro_count = analysis
            .sections
            .iter()
            .filter(|s| !s.is_writable && !s.is_executable)
            .count();

        dot.push_str(&format!("        exec [label=\"Executable\\n{}\", fillcolor=\"#dc3545\", style=filled, fontcolor=white];\n", exec_count));
        dot.push_str(&format!("        write [label=\"Writable\\n{}\", fillcolor=\"#28a745\", style=filled, fontcolor=white];\n", write_count));
        dot.push_str(&format!("        ro [label=\"Read-only\\n{}\", fillcolor=\"#6c757d\", style=filled, fontcolor=white];\n", ro_count));
        dot.push_str("    }\n\n");

        // 심볼 클러스터
        dot.push_str("    subgraph cluster_symbols {\n");
        dot.push_str("        label=\"Symbols\";\n");
        dot.push_str("        style=rounded;\n");
        dot.push_str(&format!(
            "        funcs [label=\"Functions\\n{}\"];\n",
            analysis.functions.len()
        ));
        dot.push_str(&format!(
            "        imports [label=\"Imports\\n{}\"];\n",
            analysis.imports.len()
        ));
        dot.push_str(&format!(
            "        exports [label=\"Exports\\n{}\"];\n",
            analysis.exports.len()
        ));
        dot.push_str("    }\n\n");

        // 문자열 노드
        dot.push_str(&format!(
            "    strings [label=\"Strings\\n{}\"];\n\n",
            analysis.strings.len()
        ));

        // 연결
        dot.push_str("    binary -> exec;\n");
        dot.push_str("    binary -> write;\n");
        dot.push_str("    binary -> ro;\n");
        dot.push_str("    binary -> funcs;\n");
        dot.push_str("    binary -> imports;\n");
        dot.push_str("    binary -> exports;\n");
        dot.push_str("    binary -> strings;\n");

        dot.push_str("}\n");
        dot
    }

    /// 섹션 맵 DOT 그래프
    pub fn section_map_dot(analysis: &BinaryAnalysis) -> String {
        let mut dot = String::from("digraph SectionMap {\n");
        dot.push_str("    rankdir=TB;\n");
        dot.push_str("    node [shape=record, fontname=\"Courier\", fontsize=9];\n\n");

        let mut sections: Vec<_> = analysis
            .sections
            .iter()
            .filter(|s| !s.name.is_empty() && s.size > 0)
            .collect();
        sections.sort_by_key(|s| s.address);

        for (i, section) in sections.iter().enumerate() {
            let color = if section.is_executable {
                "#dc3545"
            } else if section.is_writable {
                "#28a745"
            } else {
                "#6c757d"
            };

            let safe_name = section.name.replace(".", "_").replace("-", "_");
            dot.push_str(&format!(
                "    {} [label=\"{{ {} | 0x{:08x} | {} }}\", fillcolor=\"{}\", style=filled, fontcolor=white];\n",
                safe_name, section.name, section.address, format_size(section.size), color
            ));

            // 연결
            if i > 0 {
                let prev_name = sections[i - 1].name.replace(".", "_").replace("-", "_");
                dot.push_str(&format!("    {} -> {};\n", prev_name, safe_name));
            }
        }

        dot.push_str("}\n");
        dot
    }

    /// 임포트 그래프 DOT
    pub fn import_graph_dot(analysis: &BinaryAnalysis) -> String {
        let mut dot = String::from("digraph ImportGraph {\n");
        dot.push_str("    rankdir=LR;\n");
        dot.push_str("    node [shape=box, fontname=\"Helvetica\", fontsize=9];\n\n");

        let binary_name = Path::new(&analysis.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("binary");

        dot.push_str(&format!(
            "    binary [label=\"{}\", shape=ellipse, fillcolor=\"#dc3545\", style=filled, fontcolor=white];\n",
            binary_name
        ));

        // 모듈별 그룹화
        let mut modules: HashMap<&str, Vec<&str>> = HashMap::new();
        for import in &analysis.imports {
            modules
                .entry(&import.module)
                .or_default()
                .push(&import.name);
        }

        for (i, (module, funcs)) in modules.iter().enumerate() {
            let safe_module = module.replace(".", "_").replace("-", "_").replace("/", "_");

            dot.push_str(&format!("    subgraph cluster_{} {{\n", i));
            dot.push_str(&format!("        label=\"{}\";\n", module));
            dot.push_str("        style=rounded;\n");

            for (j, func) in funcs.iter().take(10).enumerate() {
                dot.push_str(&format!(
                    "        {}_{} [label=\"{}\"];\n",
                    safe_module, j, func
                ));
            }

            if funcs.len() > 10 {
                dot.push_str(&format!(
                    "        {}_more [label=\"... +{}\"];\n",
                    safe_module,
                    funcs.len() - 10
                ));
            }

            dot.push_str("    }\n");

            // 첫 번째 함수에 연결
            dot.push_str(&format!(
                "    binary -> {}_{} [lhead=cluster_{}];\n",
                safe_module, 0, i
            ));
        }

        dot.push_str("}\n");
        dot
    }
}

// ============================================================================
// Report Generator - 상세 분석 보고서 생성기
// ============================================================================

/// 민감 정보 유형
#[derive(Debug, Clone, PartialEq)]
pub enum SensitiveType {
    /// API 키 / 토큰
    ApiKey,
    /// 서버 주소 (URL/IP)
    ServerAddress,
    /// 암호화 관련
    Cryptographic,
    /// 라이센스 관련
    License,
    /// 자격 증명 (비밀번호, 계정)
    Credential,
    /// 디버그 정보
    Debug,
    /// 파일 경로
    FilePath,
    /// 에러 메시지
    ErrorMessage,
}

/// 발견된 민감 정보
#[derive(Debug, Clone)]
pub struct SensitiveInfo {
    pub info_type: SensitiveType,
    pub value: String,
    pub address: u64,
    pub risk_level: u8, // 1-5 (5 = 가장 위험)
    pub description: String,
}

/// 컴파일러/빌드 정보
#[derive(Debug, Clone)]
pub struct BuildInfo {
    pub compiler: Option<String>,
    pub version: Option<String>,
    pub build_type: Option<String>, // Release/Debug
    pub linked_libraries: Vec<String>,
    pub rust_version: Option<String>,
    pub target_triple: Option<String>,
}

/// 보고서 생성기
pub struct ReportGenerator;

impl ReportGenerator {
    /// 민감 정보 탐지
    pub fn detect_sensitive_info(analysis: &BinaryAnalysis) -> Vec<SensitiveInfo> {
        let mut findings = Vec::new();

        for string_info in &analysis.strings {
            let s = &string_info.value;
            let addr = string_info.address;

            // API 키 패턴
            if Self::is_api_key(s) {
                findings.push(SensitiveInfo {
                    info_type: SensitiveType::ApiKey,
                    value: Self::mask_sensitive(s),
                    address: addr,
                    risk_level: 5,
                    description: "하드코딩된 API 키 또는 토큰 발견".to_string(),
                });
            }

            // URL/IP 패턴
            if Self::is_server_address(s) {
                findings.push(SensitiveInfo {
                    info_type: SensitiveType::ServerAddress,
                    value: s.clone(),
                    address: addr,
                    risk_level: 3,
                    description: "서버 주소 (URL/IP) 발견".to_string(),
                });
            }

            // 암호화 관련 키워드
            if Self::is_crypto_related(s) {
                findings.push(SensitiveInfo {
                    info_type: SensitiveType::Cryptographic,
                    value: s.clone(),
                    address: addr,
                    risk_level: 4,
                    description: "암호화 관련 문자열 발견".to_string(),
                });
            }

            // 라이센스 관련
            if Self::is_license_related(s) {
                findings.push(SensitiveInfo {
                    info_type: SensitiveType::License,
                    value: s.clone(),
                    address: addr,
                    risk_level: 3,
                    description: "라이센스 검증 관련 문자열 발견".to_string(),
                });
            }

            // 자격 증명 패턴
            if Self::is_credential(s) {
                findings.push(SensitiveInfo {
                    info_type: SensitiveType::Credential,
                    value: Self::mask_sensitive(s),
                    address: addr,
                    risk_level: 5,
                    description: "자격 증명 관련 문자열 발견".to_string(),
                });
            }

            // 디버그 정보
            if Self::is_debug_info(s) {
                findings.push(SensitiveInfo {
                    info_type: SensitiveType::Debug,
                    value: s.clone(),
                    address: addr,
                    risk_level: 2,
                    description: "디버그 정보 발견".to_string(),
                });
            }

            // 파일 경로
            if Self::is_file_path(s) {
                findings.push(SensitiveInfo {
                    info_type: SensitiveType::FilePath,
                    value: s.clone(),
                    address: addr,
                    risk_level: 2,
                    description: "파일 시스템 경로 발견".to_string(),
                });
            }
        }

        // 위험도 순으로 정렬
        findings.sort_by_key(|finding| std::cmp::Reverse(finding.risk_level));
        findings
    }

    /// API 키 패턴 (실제 하드코딩된 값만 탐지)
    fn is_api_key(s: &str) -> bool {
        let lower = s.to_lowercase();

        // 1. 명확한 API 키 접두사 + 최소 길이 + alphanumeric 패턴
        // OpenAI: sk-proj-... (최소 40자), Stripe: sk_live_... (최소 30자)
        let key_patterns: &[(&str, usize)] = &[
            ("sk-proj-", 40),
            ("sk-", 40),
            ("pk-", 40), // OpenAI 형태
            ("sk_live_", 30),
            ("sk_test_", 30),
            ("pk_live_", 30),
            ("pk_test_", 30), // Stripe 형태
            ("ghp_", 36),
            ("gho_", 36),
            ("github_pat_", 40), // GitHub
            ("xoxb-", 50),
            ("xoxp-", 50), // Slack
        ];

        for (prefix, min_len) in key_patterns {
            if s.starts_with(prefix) && s.len() >= *min_len {
                // 접두사 이후 문자가 대부분 alphanumeric인지 확인
                let rest = &s[prefix.len()..];
                let alnum_count = rest.chars().filter(|c| c.is_ascii_alphanumeric()).count();
                if alnum_count as f64 / rest.len() as f64 > 0.8 {
                    return true;
                }
            }
        }

        // AWS 액세스 키 (AKIA로 시작, 20자)
        if s.starts_with("AKIA") && s.len() >= 20 && s.chars().all(|c| c.is_ascii_alphanumeric()) {
            return true;
        }

        // 2. 키=값 형태 (값이 실제로 존재해야 함)
        let key_value_patterns = [
            "api_key=",
            "apikey=",
            "api-key=",
            "secret_key=",
            "access_token=",
            "authorization: bearer ",
            "x-api-key:",
            "aws_access_key_id=",
            "aws_secret_access_key=",
        ];
        for pattern in key_value_patterns {
            if let Some(idx) = lower.find(pattern) {
                let value_start = idx + pattern.len();
                if value_start < s.len() {
                    let value: String = s[value_start..]
                        .chars()
                        .take_while(|c| !c.is_whitespace() && *c != '"' && *c != '\'')
                        .collect();
                    // 값이 8자 이상이어야 함
                    if value.len() >= 8 {
                        return true;
                    }
                }
            }
        }

        false
    }

    /// 서버 주소 (실제 외부 URL만)
    fn is_server_address(s: &str) -> bool {
        // URL 패턴 (localhost, 127.0.0.1 제외)
        if (s.starts_with("http://") || s.starts_with("https://"))
            && !s.contains("localhost")
            && !s.contains("127.0.0.1")
            && !s.contains("0.0.0.0")
        {
            // 실제 도메인이 있는 경우만
            if s.contains(".com")
                || s.contains(".io")
                || s.contains(".net")
                || s.contains(".org")
                || s.contains(".dev")
                || s.contains(".co")
            {
                return true;
            }
        }

        // 공인 IP 패턴 (사설 IP 제외)
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() == 4 {
            if let (Ok(a), Ok(b), Ok(_c), Ok(_d)) = (
                parts[0].parse::<u8>(),
                parts[1].parse::<u8>(),
                parts[2].parse::<u8>(),
                parts[3].parse::<u8>(),
            ) {
                // 사설 IP 제외: 10.x.x.x, 172.16-31.x.x, 192.168.x.x, 127.x.x.x
                if a != 10
                    && a != 127
                    && !(a == 172 && (16..=31).contains(&b))
                    && !(a == 192 && b == 168)
                {
                    return true;
                }
            }
        }

        false
    }

    /// 암호화 관련 (실제 키/인증서 값만)
    fn is_crypto_related(s: &str) -> bool {
        // 실제 키/인증서 시작 패턴
        if s.starts_with("-----BEGIN") || s.starts_with("-----END") {
            return true;
        }

        // 하드코딩된 키 형태 (키=값)
        let key_patterns = [
            "private_key=",
            "public_key=",
            "encryption_key=",
            "aes_key=",
            "rsa_key=",
            "secret=",
        ];
        let lower = s.to_lowercase();
        key_patterns.iter().any(|p| lower.contains(p))
    }

    /// 라이센스 관련 (실제 키 값만)
    fn is_license_related(s: &str) -> bool {
        let lower = s.to_lowercase();

        // 라이센스 키 형태 (XXXX-XXXX-XXXX 패턴)
        if s.chars().filter(|c| *c == '-').count() >= 3
            && s.len() >= 15
            && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return true;
        }

        // 키=값 형태
        let patterns = [
            "license_key=",
            "serial_number=",
            "product_key=",
            "activation_key=",
        ];
        patterns.iter().any(|p| lower.contains(p))
    }

    /// 자격증명 (실제 하드코딩된 값만)
    fn is_credential(s: &str) -> bool {
        let lower = s.to_lowercase();

        // 키=값 형태만 탐지 + 값이 유효한 문자열이어야 함
        let patterns = [
            "password=",
            "passwd=",
            "pwd=",
            "secret=",
            "username=",
            "user=",
            "credential=",
        ];

        for pattern in patterns {
            if let Some(idx) = lower.find(pattern) {
                let value_start = idx + pattern.len();
                if value_start < s.len() {
                    // 값이 printable ASCII 문자로 구성되어야 함
                    let value: String = s[value_start..]
                        .chars()
                        .take_while(|c| !c.is_whitespace() && *c != '"' && *c != '\'' && *c != '&')
                        .collect();
                    // 값이 4자 이상이고 대부분 printable이어야 함
                    if value.len() >= 4 {
                        let printable = value.chars().filter(|c| c.is_ascii_graphic()).count();
                        if printable as f64 / value.len() as f64 > 0.9 {
                            return true;
                        }
                    }
                }
            }
        }

        false
    }

    /// 디버그 정보 (빌드 경로, 소스 파일 경로)
    fn is_debug_info(s: &str) -> bool {
        // 소스 파일 빌드 경로 (개인 정보 노출 위험)
        if s.contains("/home/") && s.ends_with(".rs") {
            return true;
        }
        if s.contains("\\Users\\") && s.ends_with(".rs") {
            return true;
        }
        // 실제 TODO/FIXME는 탐지하지 않음 (일반적인 개발 패턴)
        false
    }

    /// 파일 경로 (빌드 시스템 외부 경로만)
    fn is_file_path(s: &str) -> bool {
        // 사용자 홈 디렉토리 경로 (개인정보 노출)
        if s.contains("/home/")
            && !s.contains("/.cargo/")
            && !s.contains("/.rustup/")
            && s.len() > 10
            && (s.ends_with(".rs") || s.ends_with(".toml") || s.ends_with(".json"))
        {
            return true;
        }
        // Windows 사용자 경로
        if s.contains("\\Users\\")
            && !s.contains("\\.cargo\\")
            && s.len() > 10
            && (s.ends_with(".rs") || s.ends_with(".toml") || s.ends_with(".json"))
        {
            return true;
        }
        false
    }

    fn mask_sensitive(s: &str) -> String {
        if s.len() <= 8 {
            "*".repeat(s.len())
        } else {
            format!("{}...{}", &s[..4], &s[s.len() - 4..])
        }
    }

    /// 빌드/컴파일러 정보 추출
    pub fn detect_build_info(analysis: &BinaryAnalysis) -> BuildInfo {
        let mut info = BuildInfo {
            compiler: None,
            version: None,
            build_type: None,
            linked_libraries: Vec::new(),
            rust_version: None,
            target_triple: None,
        };

        for s in &analysis.strings {
            let val = &s.value;

            // Rust 버전 탐지
            if val.contains("rustc ") || val.starts_with("rustc/") {
                info.compiler = Some("rustc".to_string());
                if let Some(idx) = val.find("rustc ") {
                    let ver: String = val[idx + 6..]
                        .chars()
                        .take_while(|c| *c != ' ' && *c != '\n')
                        .collect();
                    if !ver.is_empty() {
                        info.rust_version = Some(ver);
                    }
                }
            }

            // GCC 탐지
            if val.contains("GCC:") || val.contains("gcc ") {
                info.compiler = Some("GCC".to_string());
            }

            // Clang 탐지
            if val.contains("clang") || val.contains("LLVM") {
                info.compiler = Some("Clang/LLVM".to_string());
            }

            // MSVC 탐지
            if val.contains("Microsoft") && val.contains("C++") {
                info.compiler = Some("MSVC".to_string());
            }

            // 빌드 타입 탐지
            if val.contains("debug") || val.contains("Debug") || val.contains("DEBUG") {
                info.build_type = Some("Debug".to_string());
            }
            if val.contains("release") || val.contains("Release") || val.contains("RELEASE") {
                info.build_type = Some("Release".to_string());
            }

            // 타겟 트리플
            if val.contains("-linux-gnu")
                || val.contains("-windows-msvc")
                || val.contains("-apple-darwin")
            {
                info.target_triple = Some(val.clone());
            }
        }

        // 라이브러리 탐지 (임포트에서)
        let common_libs: HashMap<&str, &str> = [
            ("openssl", "OpenSSL"),
            ("libcrypto", "OpenSSL (crypto)"),
            ("libssl", "OpenSSL (ssl)"),
            ("libz", "zlib"),
            ("libpthread", "POSIX Threads"),
            ("libc", "C Standard Library"),
            ("libm", "Math Library"),
            ("libstdc++", "C++ Standard Library"),
            ("kernel32", "Windows Kernel"),
            ("ntdll", "Windows NT"),
            ("user32", "Windows User Interface"),
            ("ws2_32", "Windows Sockets"),
        ]
        .iter()
        .cloned()
        .collect();

        for import in &analysis.imports {
            let module_lower = import.module.to_lowercase();
            for (key, name) in &common_libs {
                if module_lower.contains(key)
                    && !info.linked_libraries.iter().any(|lib| lib == *name)
                {
                    info.linked_libraries.push((*name).to_string());
                }
            }
        }

        info
    }

    /// 함수 카테고리 분류
    pub fn categorize_functions(analysis: &BinaryAnalysis) -> HashMap<String, Vec<String>> {
        let mut categories: HashMap<String, Vec<String>> = HashMap::new();

        let category_patterns: Vec<(&str, Vec<&str>)> = vec![
            (
                "🔐 Security/Crypto",
                vec![
                    "crypt", "hash", "aes", "rsa", "ssl", "tls", "auth", "verify", "sign",
                ],
            ),
            (
                "📡 Network",
                vec![
                    "socket", "connect", "send", "recv", "http", "tcp", "udp", "dns",
                ],
            ),
            (
                "📁 File I/O",
                vec!["read", "write", "open", "close", "file", "path", "dir"],
            ),
            (
                "🧵 Threading",
                vec!["thread", "mutex", "lock", "sync", "atomic", "spawn"],
            ),
            (
                "💾 Memory",
                vec!["alloc", "malloc", "free", "heap", "stack", "buffer"],
            ),
            (
                "🔧 System",
                vec!["system", "exec", "fork", "process", "signal", "env"],
            ),
            (
                "📝 String/Text",
                vec!["str", "string", "parse", "format", "print", "log"],
            ),
            (
                "🧮 Math",
                vec!["math", "sqrt", "sin", "cos", "floor", "ceil", "random"],
            ),
            (
                "⚙️ Init/Main",
                vec!["main", "init", "start", "setup", "entry"],
            ),
            ("🧪 Test", vec!["test", "assert", "expect", "mock"]),
        ];

        for func in &analysis.functions {
            let func_lower = func.to_lowercase();
            let mut categorized = false;

            for (category, patterns) in &category_patterns {
                if patterns.iter().any(|p| func_lower.contains(p)) {
                    categories
                        .entry(category.to_string())
                        .or_default()
                        .push(func.clone());
                    categorized = true;
                    break;
                }
            }

            if !categorized {
                categories
                    .entry("📦 Other".to_string())
                    .or_default()
                    .push(func.clone());
            }
        }

        categories
    }

    /// 상세 분석 보고서 생성 (Markdown)
    pub fn generate_report(analysis: &BinaryAnalysis) -> String {
        let mut report = String::new();
        let binary_name = Path::new(&analysis.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("binary");

        // 헤더
        report.push_str(&format!("# 🔬 Binary Analysis Report: {}\n\n", binary_name));
        report.push_str(&format!("📅 Generated: {}\n\n", chrono_lite()));
        report.push_str("---\n\n");

        // 1. 기본 정보
        report.push_str("## 📋 기본 정보 (Basic Information)\n\n");
        report.push_str("| 항목 | 값 |\n|------|----|\n");
        report.push_str(&format!("| 파일 경로 | `{}` |\n", analysis.path));
        report.push_str(&format!("| 포맷 | {} |\n", analysis.format));
        report.push_str(&format!(
            "| 아키텍처 | {} ({}-bit) |\n",
            analysis.architecture,
            if analysis.is_64bit { 64 } else { 32 }
        ));
        report.push_str(&format!(
            "| 엔트리 포인트 | `0x{:x}` |\n",
            analysis.entry_point
        ));
        report.push('\n');

        // 요약 테이블
        report.push_str("### 📊 분석 요약\n\n");
        report.push_str("| 구분 | 수량 |\n|------|------|\n");
        report.push_str(&format!("| 섹션 | {} 개 |\n", analysis.sections.len()));
        report.push_str(&format!("| 심볼 | {} 개 |\n", analysis.symbols.len()));
        report.push_str(&format!("| 임포트 | {} 개 |\n", analysis.imports.len()));
        report.push_str(&format!("| 익스포트 | {} 개 |\n", analysis.exports.len()));
        report.push_str(&format!("| 함수 | {} 개 |\n", analysis.functions.len()));
        report.push_str(&format!("| 문자열 | {} 개 |\n", analysis.strings.len()));
        report.push_str("\n---\n\n");

        // 2. 개발 환경 분석
        let build_info = Self::detect_build_info(analysis);
        report.push_str("## 🛠️ 개발 환경 (Development Environment)\n\n");

        report.push_str("| 항목 | 정보 |\n|------|------|\n");
        report.push_str(&format!(
            "| 컴파일러 | {} |\n",
            build_info.compiler.as_deref().unwrap_or("Unknown")
        ));
        if let Some(ref rust_ver) = build_info.rust_version {
            report.push_str(&format!("| Rust 버전 | {} |\n", rust_ver));
        }
        if let Some(ref target) = build_info.target_triple {
            report.push_str(&format!("| 타겟 트리플 | {} |\n", target));
        }
        report.push_str(&format!(
            "| 빌드 타입 | {} |\n",
            build_info.build_type.as_deref().unwrap_or("Unknown")
        ));
        report.push('\n');

        if !build_info.linked_libraries.is_empty() {
            report.push_str("### 📚 링크된 라이브러리\n\n");
            for lib in &build_info.linked_libraries {
                report.push_str(&format!("- {}\n", lib));
            }
            report.push('\n');
        }
        report.push_str("---\n\n");

        // 3. 섹션 분석
        report.push_str("## 📦 섹션 분석 (Section Analysis)\n\n");
        report.push_str("| 섹션명 | 주소 | 크기 | 권한 |\n");
        report.push_str("|--------|------|------|------|\n");

        let mut sections: Vec<_> = analysis
            .sections
            .iter()
            .filter(|s| !s.name.is_empty() && s.size > 0)
            .collect();
        sections.sort_by_key(|s| s.address);

        for section in sections.iter().take(20) {
            let perms = format!(
                "{}{}",
                if section.is_executable { "X" } else { "-" },
                if section.is_writable { "W" } else { "R" }
            );
            report.push_str(&format!(
                "| {} | `0x{:08x}` | {} | {} |\n",
                section.name,
                section.address,
                format_size(section.size),
                perms
            ));
        }

        if sections.len() > 20 {
            report.push_str(&format!("\n*... {} 개 섹션 생략*\n", sections.len() - 20));
        }
        report.push_str("\n---\n\n");

        // 4. 보안 분석
        let sensitive = Self::detect_sensitive_info(analysis);
        report.push_str("## 🔐 보안 분석 (Security Analysis)\n\n");

        if sensitive.is_empty() {
            report.push_str("✅ 민감한 정보가 발견되지 않았습니다.\n\n");
        } else {
            report.push_str(&format!(
                "⚠️ **{}개의 민감 정보 발견**\n\n",
                sensitive.len()
            ));
            report.push_str("| 위험도 | 유형 | 주소 | 설명 |\n");
            report.push_str("|--------|------|------|------|\n");

            for info in sensitive.iter().take(30) {
                let risk_emoji = match info.risk_level {
                    5 => "🔴",
                    4 => "🟠",
                    3 => "🟡",
                    2 => "🟢",
                    _ => "⚪",
                };
                let type_str = match info.info_type {
                    SensitiveType::ApiKey => "API Key",
                    SensitiveType::ServerAddress => "Server",
                    SensitiveType::Cryptographic => "Crypto",
                    SensitiveType::License => "License",
                    SensitiveType::Credential => "Credential",
                    SensitiveType::Debug => "Debug",
                    SensitiveType::FilePath => "Path",
                    SensitiveType::ErrorMessage => "Error",
                };
                report.push_str(&format!(
                    "| {} {} | {} | `0x{:x}` | {} |\n",
                    risk_emoji, info.risk_level, type_str, info.address, info.description
                ));
            }

            if sensitive.len() > 30 {
                report.push_str(&format!("\n*... {} 개 항목 생략*\n", sensitive.len() - 30));
            }
        }
        report.push_str("\n---\n\n");

        // 5. 함수 분류
        let categories = Self::categorize_functions(analysis);
        report.push_str("## 🔧 함수 분류 (Function Categories)\n\n");

        let mut sorted_cats: Vec<_> = categories.iter().collect();
        sorted_cats.sort_by_key(|(_, items)| std::cmp::Reverse(items.len()));

        for (category, funcs) in sorted_cats.iter().take(10) {
            report.push_str(&format!("### {} ({} 개)\n\n", category, funcs.len()));

            for func in funcs.iter().take(10) {
                let short = if func.len() > 60 {
                    format!("{}...", &func[..57])
                } else {
                    func.clone()
                };
                report.push_str(&format!("- `{}`\n", short));
            }

            if funcs.len() > 10 {
                report.push_str(&format!("- *... {} 개 더*\n", funcs.len() - 10));
            }
            report.push('\n');
        }
        report.push_str("---\n\n");

        // 6. 임포트 분석
        report.push_str("## 📥 임포트 분석 (Import Analysis)\n\n");

        let mut modules: HashMap<&str, Vec<&str>> = HashMap::new();
        for import in &analysis.imports {
            modules
                .entry(&import.module)
                .or_default()
                .push(&import.name);
        }

        let mut sorted_modules: Vec<_> = modules.iter().collect();
        sorted_modules.sort_by_key(|(_, items)| std::cmp::Reverse(items.len()));

        for (module, funcs) in sorted_modules.iter().take(15) {
            report.push_str(&format!("### {} ({} 함수)\n\n", module, funcs.len()));
            for func in funcs.iter().take(10) {
                report.push_str(&format!("- `{}`\n", func));
            }
            if funcs.len() > 10 {
                report.push_str(&format!("- *... {} 개 더*\n", funcs.len() - 10));
            }
            report.push('\n');
        }

        if modules.len() > 15 {
            report.push_str(&format!("*... {} 개 모듈 생략*\n\n", modules.len() - 15));
        }
        report.push_str("---\n\n");

        // 7. 주요 문자열
        report.push_str("## 📝 주요 문자열 (Notable Strings)\n\n");

        // URL/서버
        let urls: Vec<_> = analysis
            .strings
            .iter()
            .filter(|s| Self::is_server_address(&s.value))
            .take(20)
            .collect();

        if !urls.is_empty() {
            report.push_str("### 🌐 URL/서버 주소\n\n");
            for s in &urls {
                report.push_str(&format!("- `{}` @ `0x{:x}`\n", s.value, s.address));
            }
            report.push('\n');
        }

        // 파일 경로
        let paths: Vec<_> = analysis
            .strings
            .iter()
            .filter(|s| Self::is_file_path(&s.value) && s.value.len() > 10)
            .take(20)
            .collect();

        if !paths.is_empty() {
            report.push_str("### 📁 파일 경로\n\n");
            for s in &paths {
                report.push_str(&format!("- `{}` @ `0x{:x}`\n", s.value, s.address));
            }
            report.push('\n');
        }

        report.push_str("---\n\n");

        // 8. 요약 테이블 (사용자 요청 형식)
        report.push_str("## 📊 요약 테이블\n\n");
        report.push_str("| 구분 | 주요 획득 정보 | 비고 |\n");
        report.push_str("|------|----------------|------|\n");
        report.push_str(&format!(
            "| 정적 정보 | 문자열({}), 임포트({}), 섹션({}) | 실행 없이 획득 |\n",
            analysis.strings.len(),
            analysis.imports.len(),
            analysis.sections.len()
        ));
        report.push_str(&format!(
            "| 민감 정보 | {} 개 발견 | 보안 점검 필요 |\n",
            sensitive.len()
        ));
        report.push_str(&format!(
            "| 빌드 환경 | {} | {} |\n",
            build_info.compiler.as_deref().unwrap_or("-"),
            build_info.build_type.as_deref().unwrap_or("-")
        ));
        report.push('\n');

        // 푸터
        report.push_str("---\n\n");
        report.push_str("*Generated by GIDO Binary Analyzer*\n");

        report
    }

    /// 보안 분석 전용 PDF용 Mermaid
    pub fn security_graph(analysis: &BinaryAnalysis) -> String {
        let sensitive = Self::detect_sensitive_info(analysis);
        let mut mmd = String::from("---\n");
        mmd.push_str("title: Security Analysis\n");
        mmd.push_str("---\n");
        mmd.push_str("flowchart TB\n\n");

        let binary_name = Path::new(&analysis.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("binary");

        mmd.push_str(&format!(
            "    BINARY{{\"🔬 {}\"}}:::binary\n\n",
            binary_name
        ));

        // 위험도별 그룹화
        let mut by_risk: HashMap<u8, Vec<&SensitiveInfo>> = HashMap::new();
        for info in &sensitive {
            by_risk.entry(info.risk_level).or_default().push(info);
        }

        let risk_labels = [
            (5, "CRITICAL", "critical"),
            (4, "HIGH", "high"),
            (3, "MEDIUM", "medium"),
            (2, "LOW", "low"),
        ];

        for (level, label, _class) in risk_labels {
            if let Some(items) = by_risk.get(&level) {
                let emoji = match level {
                    5 => "🔴",
                    4 => "🟠",
                    3 => "🟡",
                    _ => "🟢",
                };
                mmd.push_str(&format!(
                    "    subgraph R{}[\"{} {} ({})\"]\n",
                    level,
                    emoji,
                    label,
                    items.len()
                ));
                for (i, info) in items.iter().take(8).enumerate() {
                    let type_str = match info.info_type {
                        SensitiveType::ApiKey => "API Key",
                        SensitiveType::ServerAddress => "Server",
                        SensitiveType::Cryptographic => "Crypto",
                        SensitiveType::License => "License",
                        SensitiveType::Credential => "Cred",
                        SensitiveType::Debug => "Debug",
                        SensitiveType::FilePath => "Path",
                        SensitiveType::ErrorMessage => "Error",
                    };
                    // 노드 ID는 알파벳으로 시작해야 하고, 라벨은 대괄호로 감싸야 함
                    mmd.push_str(&format!("        SEC{}_{}", level, i));
                    mmd.push_str(&format!("[\"{}\"]\n", type_str));
                }
                if items.len() > 8 {
                    mmd.push_str(&format!(
                        "        SEC{}_more[\"... +{}\"]\n",
                        level,
                        items.len() - 8
                    ));
                }
                mmd.push_str("    end\n");
                mmd.push_str(&format!("    BINARY --> R{}\n", level));
            }
        }

        if sensitive.is_empty() {
            mmd.push_str("    SAFE((\"✅ No issues found\")):::safe\n");
            mmd.push_str("    BINARY --> SAFE\n");
        }

        mmd.push_str(
            "\n    classDef binary fill:#6f42c1,stroke:#333,stroke-width:2px,color:#fff\n",
        );
        mmd.push_str(
            "    classDef critical fill:#dc3545,stroke:#333,stroke-width:2px,color:#fff\n",
        );
        mmd.push_str("    classDef high fill:#fd7e14,stroke:#333,stroke-width:2px,color:#fff\n");
        mmd.push_str("    classDef medium fill:#ffc107,stroke:#333,stroke-width:2px,color:#000\n");
        mmd.push_str("    classDef low fill:#28a745,stroke:#333,stroke-width:2px,color:#fff\n");
        mmd.push_str("    classDef safe fill:#198754,stroke:#333,stroke-width:2px,color:#fff\n");

        mmd
    }

    /// 함수 호출 그래프 (추정)
    pub fn call_graph(analysis: &BinaryAnalysis) -> String {
        let categories = Self::categorize_functions(analysis);
        let mut mmd = String::from("---\n");
        mmd.push_str("title: Function Call Graph (Estimated)\n");
        mmd.push_str("---\n");
        mmd.push_str("flowchart LR\n\n");

        let binary_name = Path::new(&analysis.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("binary");

        mmd.push_str(&format!(
            "    ENTRY((\"🚀 {}\\nentry: 0x{:x}\")):::entry\n\n",
            binary_name, analysis.entry_point
        ));

        // 주요 카테고리만 표시
        let priority_cats = [
            "⚙️ Init/Main",
            "🔐 Security/Crypto",
            "📡 Network",
            "📁 File I/O",
        ];

        for (i, cat) in priority_cats.iter().enumerate() {
            if let Some(funcs) = categories.get(*cat) {
                let safe_cat = format!("CAT{}", i);
                mmd.push_str(&format!(
                    "    subgraph {}[\"{} ({})\"]\n",
                    safe_cat,
                    cat,
                    funcs.len()
                ));

                for (j, func) in funcs.iter().take(5).enumerate() {
                    // 함수명에서 특수문자 제거하고 안전한 라벨 생성
                    let safe_func: String = func
                        .chars()
                        .filter(|c| c.is_alphanumeric() || *c == '_')
                        .take(20)
                        .collect();
                    let label = if func.len() > 20 {
                        format!("{}...", &safe_func)
                    } else {
                        safe_func
                    };
                    // 노드 ID와 라벨을 대괄호로 구분
                    mmd.push_str(&format!("        FUNC{}_{}[\"{}\"]\n", i, j, label));
                }

                if funcs.len() > 5 {
                    mmd.push_str(&format!(
                        "        FUNC{}_more[\"... +{}\"]\n",
                        i,
                        funcs.len() - 5
                    ));
                }
                mmd.push_str("    end\n");
                mmd.push_str(&format!("    ENTRY --> {}\n", safe_cat));
            }
        }

        mmd.push_str("\n    classDef entry fill:#007bff,stroke:#333,stroke-width:2px,color:#fff\n");
        mmd
    }
}

/// 간단한 타임스탬프 (chrono 없이)
fn chrono_lite() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = duration.as_secs();
    // 간단한 날짜 계산 (대략적)
    let days = secs / 86400;
    let years = 1970 + days / 365;
    let remaining_days = days % 365;
    let month = remaining_days / 30 + 1;
    let day = remaining_days % 30 + 1;
    format!("{}-{:02}-{:02}", years, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graph_generator_creation() {
        let gen = GraphGenerator::mermaid();
        assert_eq!(gen.format, GraphFormat::Mermaid);

        let gen = GraphGenerator::dot();
        assert_eq!(gen.format, GraphFormat::Dot);
    }

    #[test]
    fn test_format_size() {
        assert_eq!(format_size(500), "500 B");
        assert_eq!(format_size(1024), "1.0 KB");
        assert_eq!(format_size(1024 * 1024), "1.0 MB");
    }

    #[test]
    fn test_overview_generation() {
        let analysis = BinaryAnalysis {
            path: "test.exe".to_string(),
            format: super::super::binary::BinaryFormat::Pe,
            architecture: super::super::binary::Architecture::X86_64,
            is_64bit: true,
            entry_point: 0x1000,
            sections: vec![],
            symbols: vec![],
            imports: vec![],
            exports: vec![],
            strings: vec![],
            functions: vec![],
        };

        let gen = GraphGenerator::mermaid();
        let output = gen.overview(&analysis);

        assert!(output.contains("test.exe"));
        assert!(output.contains("flowchart"));
    }

    #[test]
    fn test_sensitive_detection() {
        let analysis = BinaryAnalysis {
            path: "test".to_string(),
            format: super::super::binary::BinaryFormat::Elf,
            architecture: super::super::binary::Architecture::X86_64,
            is_64bit: true,
            entry_point: 0,
            sections: vec![],
            symbols: vec![],
            imports: vec![],
            exports: vec![],
            strings: vec![
                super::super::binary::StringInfo {
                    value: "https://api.example.com".to_string(),
                    address: 0x1000,
                    section: ".rodata".to_string(),
                },
                super::super::binary::StringInfo {
                    value: "sk-12345678901234567890123456789012".to_string(),
                    address: 0x2000,
                    section: ".rodata".to_string(),
                },
            ],
            functions: vec![],
        };

        let findings = ReportGenerator::detect_sensitive_info(&analysis);
        assert!(!findings.is_empty());
    }

    #[test]
    fn test_build_info_detection() {
        let analysis = BinaryAnalysis {
            path: "test".to_string(),
            format: super::super::binary::BinaryFormat::Elf,
            architecture: super::super::binary::Architecture::X86_64,
            is_64bit: true,
            entry_point: 0,
            sections: vec![],
            symbols: vec![],
            imports: vec![],
            exports: vec![],
            strings: vec![super::super::binary::StringInfo {
                value: "rustc 1.75.0".to_string(),
                address: 0x1000,
                section: ".rodata".to_string(),
            }],
            functions: vec![],
        };

        let build_info = ReportGenerator::detect_build_info(&analysis);
        assert_eq!(build_info.compiler, Some("rustc".to_string()));
    }
}
