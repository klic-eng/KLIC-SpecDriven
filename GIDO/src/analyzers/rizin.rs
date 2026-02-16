//! # Rizin Analyzer
//!
//! Rizin 바이너리 분석 도구 통합 (외부 프로세스 호출)
//! RzWeb 스타일의 고급 분석 기능 제공
//!
//! 참고: https://github.com/IndAlok/rzweb

use std::collections::HashMap;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use super::traits::AnalyzerError;

/// Control Flow Graph의 Basic Block
#[derive(Debug, Clone)]
pub struct BasicBlock {
    pub address: u64,
    pub size: u64,
    pub instructions: Vec<RzInstruction>,
    pub jump_target: Option<u64>,
    pub fail_target: Option<u64>, // 조건부 점프의 false 경로
    pub block_type: BlockType,
}

/// 블록 타입
#[derive(Debug, Clone, PartialEq)]
pub enum BlockType {
    Normal,
    Call,
    Jump,
    ConditionalJump,
    Return,
    Unknown,
}

/// Rizin 디스어셈블리 명령어
#[derive(Debug, Clone)]
pub struct RzInstruction {
    pub address: u64,
    pub size: u32,
    pub mnemonic: String,
    pub operands: String,
    pub bytes: Vec<u8>,
    pub esil: Option<String>, // ESIL 표현
    pub comment: Option<String>,
}

/// Control Flow Graph
#[derive(Debug, Clone)]
pub struct ControlFlowGraph {
    pub function_name: String,
    pub entry: u64,
    pub blocks: HashMap<u64, BasicBlock>,
    pub edges: Vec<CfgEdge>,
}

/// CFG 엣지
#[derive(Debug, Clone)]
pub struct CfgEdge {
    pub from: u64,
    pub to: u64,
    pub edge_type: EdgeType,
}

/// 엣지 타입
#[derive(Debug, Clone, PartialEq)]
pub enum EdgeType {
    Normal,
    True,  // 조건부 점프의 true
    False, // 조건부 점프의 false
    Call,
}

/// Cross Reference
#[derive(Debug, Clone)]
pub struct XRef {
    pub from_addr: u64,
    pub to_addr: u64,
    pub xref_type: XRefType,
}

/// XRef 타입
#[derive(Debug, Clone, PartialEq)]
pub enum XRefType {
    Call,
    Jump,
    Data,
    Code,
}

/// Rizin 함수 정보
#[derive(Debug, Clone)]
pub struct RzFunction {
    pub name: String,
    pub address: u64,
    pub size: u64,
    pub nargs: u32,
    pub nlocals: u32,
    pub cc: String, // calling convention
    pub is_pure: bool,
}

/// Rizin 분석 결과
#[derive(Debug, Clone, Default)]
pub struct RizinAnalysis {
    pub functions: Vec<RzFunction>,
    pub strings: Vec<RzString>,
    pub imports: Vec<RzImport>,
    pub exports: Vec<RzExport>,
    pub sections: Vec<RzSection>,
    pub entry_points: Vec<u64>,
    pub arch: String,
    pub bits: u32,
    pub os: String,
    pub format: String,
}

/// Rizin 문자열
#[derive(Debug, Clone)]
pub struct RzString {
    pub address: u64,
    pub value: String,
    pub length: usize,
    pub section: String,
    pub string_type: String,
}

/// Rizin 임포트
#[derive(Debug, Clone)]
pub struct RzImport {
    pub name: String,
    pub address: u64,
    pub bind: String,
    pub lib_name: String,
}

/// Rizin 익스포트
#[derive(Debug, Clone)]
pub struct RzExport {
    pub name: String,
    pub address: u64,
    pub size: u64,
    pub bind: String,
}

/// Rizin 섹션
#[derive(Debug, Clone)]
pub struct RzSection {
    pub name: String,
    pub size: u64,
    pub vaddr: u64,
    pub paddr: u64,
    pub perm: String, // rwx
}

/// Rizin 분석기 (외부 프로세스 방식)
pub struct RizinAnalyzer {
    binary_path: Option<String>,
}

impl RizinAnalyzer {
    /// 새 분석기 생성
    pub fn new() -> Self {
        Self { binary_path: None }
    }

    /// Rizin 설치 여부 확인
    pub fn is_available() -> bool {
        Command::new("rizin")
            .arg("-v")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    /// 바이너리 열기
    pub fn open(&mut self, path: &Path) -> Result<(), AnalyzerError> {
        if !Self::is_available() {
            return Err(AnalyzerError::ParseError(
                "Rizin not installed. Install with: apt install rizin / brew install rizin"
                    .to_string(),
            ));
        }

        if !path.exists() {
            return Err(AnalyzerError::ParseError(format!(
                "File not found: {}",
                path.display()
            )));
        }

        self.binary_path = Some(path.to_string_lossy().to_string());
        Ok(())
    }

    /// Rizin 명령어 실행
    fn run_command(&self, commands: &str) -> Result<String, AnalyzerError> {
        let binary_path = self
            .binary_path
            .as_ref()
            .ok_or_else(|| AnalyzerError::ParseError("No binary opened".to_string()))?;

        let mut child = Command::new("rizin")
            .args(["-q0", binary_path])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| AnalyzerError::ParseError(format!("Failed to spawn rizin: {}", e)))?;

        // 명령어 전송
        if let Some(mut stdin) = child.stdin.take() {
            writeln!(stdin, "{}", commands).map_err(|e| {
                AnalyzerError::ParseError(format!("Failed to write to rizin: {}", e))
            })?;
            writeln!(stdin, "q")  // 종료
                .map_err(|e| AnalyzerError::ParseError(format!("Failed to quit rizin: {}", e)))?;
        }

        let output = child
            .wait_with_output()
            .map_err(|e| AnalyzerError::ParseError(format!("Failed to get output: {}", e)))?;

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    /// 전체 분석 실행 (aaa)
    pub fn analyze(&mut self) -> Result<RizinAnalysis, AnalyzerError> {
        let mut analysis = RizinAnalysis::default();

        // 전체 분석 + 정보 가져오기
        let output = self.run_command("aaa; ij")?;

        // JSON 파싱 시도
        if let Some(json_start) = output.find('{') {
            if let Ok(info) = serde_json::from_str::<serde_json::Value>(&output[json_start..]) {
                if let Some(bin) = info.get("bin") {
                    analysis.arch = bin
                        .get("arch")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    analysis.bits = bin.get("bits").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                    analysis.os = bin
                        .get("os")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                }
                if let Some(core) = info.get("core") {
                    analysis.format = core
                        .get("format")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                }
            }
        }

        // 함수 목록 (aflj)
        let funcs_output = self.run_command("aflj")?;
        if let Some(json_start) = funcs_output.find('[') {
            if let Ok(funcs) =
                serde_json::from_str::<Vec<serde_json::Value>>(&funcs_output[json_start..])
            {
                for func in funcs {
                    analysis.functions.push(RzFunction {
                        name: func
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        address: func.get("offset").and_then(|v| v.as_u64()).unwrap_or(0),
                        size: func.get("size").and_then(|v| v.as_u64()).unwrap_or(0),
                        nargs: func.get("nargs").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                        nlocals: func.get("nlocals").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                        cc: func
                            .get("cc")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        is_pure: func.get("pure").and_then(|v| v.as_bool()).unwrap_or(false),
                    });
                }
            }
        }

        Ok(analysis)
    }

    /// 함수의 CFG 가져오기 (agfj)
    pub fn get_cfg(&mut self, func_addr: u64) -> Result<ControlFlowGraph, AnalyzerError> {
        // 함수로 이동 후 CFG 가져오기
        let cmd = format!("s {}; agfj", func_addr);
        let cfg_output = self.run_command(&cmd)?;

        let mut cfg = ControlFlowGraph {
            function_name: String::new(),
            entry: func_addr,
            blocks: HashMap::new(),
            edges: Vec::new(),
        };

        // JSON 파싱
        if let Some(json_start) = cfg_output.find('[') {
            if let Ok(cfg_data) =
                serde_json::from_str::<Vec<serde_json::Value>>(&cfg_output[json_start..])
            {
                // 첫 번째 요소가 함수 정보
                if let Some(func_info) = cfg_data.first() {
                    cfg.function_name = func_info
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();

                    // 블록 파싱
                    if let Some(blocks) = func_info.get("blocks").and_then(|v| v.as_array()) {
                        for block in blocks {
                            let addr = block.get("offset").and_then(|v| v.as_u64()).unwrap_or(0);
                            let size = block.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
                            let jump = block.get("jump").and_then(|v| v.as_u64());
                            let fail = block.get("fail").and_then(|v| v.as_u64());

                            // 명령어 파싱
                            let mut instructions = Vec::new();
                            if let Some(ops) = block.get("ops").and_then(|v| v.as_array()) {
                                for op in ops {
                                    instructions.push(RzInstruction {
                                        address: op
                                            .get("offset")
                                            .and_then(|v| v.as_u64())
                                            .unwrap_or(0),
                                        size: op.get("size").and_then(|v| v.as_u64()).unwrap_or(0)
                                            as u32,
                                        mnemonic: op
                                            .get("mnemonic")
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("")
                                            .to_string(),
                                        operands: op
                                            .get("opcode")
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("")
                                            .to_string(),
                                        bytes: Vec::new(),
                                        esil: op
                                            .get("esil")
                                            .and_then(|v| v.as_str())
                                            .map(|s| s.to_string()),
                                        comment: op
                                            .get("comment")
                                            .and_then(|v| v.as_str())
                                            .map(|s| s.to_string()),
                                    });
                                }
                            }

                            // 블록 타입 결정
                            let block_type = if fail.is_some() {
                                BlockType::ConditionalJump
                            } else if jump.is_some() {
                                BlockType::Jump
                            } else {
                                BlockType::Normal
                            };

                            cfg.blocks.insert(
                                addr,
                                BasicBlock {
                                    address: addr,
                                    size,
                                    instructions,
                                    jump_target: jump,
                                    fail_target: fail,
                                    block_type,
                                },
                            );

                            // 엣지 추가
                            if let Some(j) = jump {
                                cfg.edges.push(CfgEdge {
                                    from: addr,
                                    to: j,
                                    edge_type: if fail.is_some() {
                                        EdgeType::True
                                    } else {
                                        EdgeType::Normal
                                    },
                                });
                            }
                            if let Some(f) = fail {
                                cfg.edges.push(CfgEdge {
                                    from: addr,
                                    to: f,
                                    edge_type: EdgeType::False,
                                });
                            }
                        }
                    }
                }
            }
        }

        if cfg.blocks.is_empty() {
            return Err(AnalyzerError::ParseError("CFG 파싱 실패".to_string()));
        }

        Ok(cfg)
    }

    /// 디스어셈블리 (pdfj/pdj)
    pub fn disassemble(
        &mut self,
        addr: u64,
        length: Option<usize>,
    ) -> Result<Vec<RzInstruction>, AnalyzerError> {
        let cmd = if let Some(len) = length {
            format!("s {}; pdj {}", addr, len)
        } else {
            format!("s {}; pdfj", addr) // 함수 전체
        };

        let disasm_output = self.run_command(&cmd)?;

        let mut instructions = Vec::new();

        // JSON 파싱
        if let Some(json_start) = disasm_output.find('[') {
            if let Ok(ops) =
                serde_json::from_str::<Vec<serde_json::Value>>(&disasm_output[json_start..])
            {
                for op in ops {
                    instructions.push(RzInstruction {
                        address: op.get("offset").and_then(|v| v.as_u64()).unwrap_or(0),
                        size: op.get("size").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                        mnemonic: op
                            .get("mnemonic")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        operands: op
                            .get("opcode")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        bytes: op
                            .get("bytes")
                            .and_then(|v| v.as_str())
                            .map(|s| hex_decode(s).unwrap_or_default())
                            .unwrap_or_default(),
                        esil: op
                            .get("esil")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        comment: op
                            .get("comment")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                    });
                }
            }
        }

        Ok(instructions)
    }

    /// Cross Reference 가져오기 (axfj)
    pub fn get_xrefs(&mut self, addr: u64) -> Result<Vec<XRef>, AnalyzerError> {
        let cmd = format!("s {}; axfj", addr);
        let xrefs_output = self.run_command(&cmd)?;

        let mut xrefs = Vec::new();

        // JSON 파싱
        if let Some(json_start) = xrefs_output.find('[') {
            if let Ok(xrefs_data) =
                serde_json::from_str::<Vec<serde_json::Value>>(&xrefs_output[json_start..])
            {
                for x in xrefs_data {
                    let xref_type = match x.get("type").and_then(|v| v.as_str()).unwrap_or("") {
                        "CALL" | "call" => XRefType::Call,
                        "JMP" | "jmp" => XRefType::Jump,
                        "DATA" | "data" => XRefType::Data,
                        _ => XRefType::Code,
                    };

                    xrefs.push(XRef {
                        from_addr: x.get("from").and_then(|v| v.as_u64()).unwrap_or(0),
                        to_addr: x.get("to").and_then(|v| v.as_u64()).unwrap_or(addr),
                        xref_type,
                    });
                }
            }
        }

        Ok(xrefs)
    }

    /// 헥스 덤프 (px)
    pub fn hexdump(&mut self, addr: u64, size: usize) -> Result<Vec<u8>, AnalyzerError> {
        let cmd = format!("p8 {} @ {}", size, addr);
        let hex_output = self.run_command(&cmd)?;

        hex_decode(hex_output.trim())
            .map_err(|e| AnalyzerError::ParseError(format!("Hex decode failed: {}", e)))
    }

    /// CFG를 DOT 포맷으로 변환
    pub fn cfg_to_dot(cfg: &ControlFlowGraph) -> String {
        let mut dot = format!("digraph \"{}\" {{\n", cfg.function_name);
        dot.push_str("    rankdir=TB;\n");
        dot.push_str("    node [shape=box, fontname=\"Courier\", fontsize=10];\n");
        dot.push_str("    edge [fontname=\"Courier\", fontsize=8];\n\n");

        // 노드 (블록)
        for (addr, block) in &cfg.blocks {
            let mut label = format!("0x{:x}\\n", addr);

            // 최대 10개 명령어만 표시
            for (i, instr) in block.instructions.iter().take(10).enumerate() {
                label.push_str(&format!(
                    "0x{:x}: {} {}\\l",
                    instr.address, instr.mnemonic, instr.operands
                ));
                if i == 9 && block.instructions.len() > 10 {
                    label.push_str(&format!("... +{} more\\l", block.instructions.len() - 10));
                }
            }

            let color = match block.block_type {
                BlockType::Return => "lightblue",
                BlockType::Call => "lightyellow",
                BlockType::ConditionalJump => "lightgreen",
                _ => "white",
            };

            dot.push_str(&format!(
                "    \"0x{:x}\" [label=\"{}\", fillcolor={}, style=filled];\n",
                addr, label, color
            ));
        }

        dot.push('\n');

        // 엣지
        for edge in &cfg.edges {
            let (color, label) = match edge.edge_type {
                EdgeType::True => ("green", "true"),
                EdgeType::False => ("red", "false"),
                EdgeType::Call => ("blue", "call"),
                EdgeType::Normal => ("black", ""),
            };

            if label.is_empty() {
                dot.push_str(&format!(
                    "    \"0x{:x}\" -> \"0x{:x}\" [color={}];\n",
                    edge.from, edge.to, color
                ));
            } else {
                dot.push_str(&format!(
                    "    \"0x{:x}\" -> \"0x{:x}\" [color={}, label=\"{}\"];\n",
                    edge.from, edge.to, color, label
                ));
            }
        }

        dot.push_str("}\n");
        dot
    }

    /// CFG를 Mermaid 포맷으로 변환
    pub fn cfg_to_mermaid(cfg: &ControlFlowGraph) -> String {
        let mut mmd = format!("---\ntitle: CFG - {}\n---\n", cfg.function_name);
        mmd.push_str("flowchart TB\n\n");

        // 노드 (블록)
        for (addr, block) in &cfg.blocks {
            let block_id = format!("B{:x}", addr);

            // 첫 줄과 마지막 줄만 표시
            let first_instr = block
                .instructions
                .first()
                .map(|i| format!("{} {}", i.mnemonic, i.operands))
                .unwrap_or_default();
            let last_instr = block
                .instructions
                .last()
                .map(|i| format!("{} {}", i.mnemonic, i.operands))
                .unwrap_or_default();

            let label = if block.instructions.len() <= 2 {
                format!("0x{:x}<br/>{}", addr, first_instr)
            } else {
                format!("0x{:x}<br/>{}...<br/>{}", addr, first_instr, last_instr)
            };

            let style = match block.block_type {
                BlockType::Return => ":::ret",
                BlockType::Call => ":::call",
                BlockType::ConditionalJump => ":::cond",
                _ => "",
            };

            mmd.push_str(&format!("    {}[\"{}\"]{}\n", block_id, label, style));
        }

        mmd.push('\n');

        // 엣지
        for edge in &cfg.edges {
            let from_id = format!("B{:x}", edge.from);
            let to_id = format!("B{:x}", edge.to);

            let arrow = match edge.edge_type {
                EdgeType::True => "-->|T|",
                EdgeType::False => "-.->|F|",
                EdgeType::Call => "==>",
                EdgeType::Normal => "-->",
            };

            mmd.push_str(&format!("    {} {} {}\n", from_id, arrow, to_id));
        }

        // 스타일
        mmd.push('\n');
        mmd.push_str("    classDef ret fill:#add8e6,stroke:#333\n");
        mmd.push_str("    classDef call fill:#ffffe0,stroke:#333\n");
        mmd.push_str("    classDef cond fill:#90ee90,stroke:#333\n");

        mmd
    }
}

impl Default for RizinAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

/// 16진수 문자열 디코딩
fn hex_decode(s: &str) -> Result<Vec<u8>, &'static str> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(Vec::new());
    }
    if !s.len().is_multiple_of(2) {
        return Err("Invalid hex length");
    }

    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| "Invalid hex character"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rizin_availability() {
        let available = RizinAnalyzer::is_available();
        println!("Rizin available: {}", available);
    }

    #[test]
    fn test_cfg_to_dot() {
        let mut blocks = HashMap::new();
        blocks.insert(
            0x1000,
            BasicBlock {
                address: 0x1000,
                size: 10,
                instructions: vec![RzInstruction {
                    address: 0x1000,
                    size: 5,
                    mnemonic: "push".to_string(),
                    operands: "rbp".to_string(),
                    bytes: vec![],
                    esil: None,
                    comment: None,
                }],
                jump_target: Some(0x1010),
                fail_target: None,
                block_type: BlockType::Normal,
            },
        );

        let cfg = ControlFlowGraph {
            function_name: "main".to_string(),
            entry: 0x1000,
            blocks,
            edges: vec![CfgEdge {
                from: 0x1000,
                to: 0x1010,
                edge_type: EdgeType::Normal,
            }],
        };

        let dot = RizinAnalyzer::cfg_to_dot(&cfg);
        assert!(dot.contains("digraph"));
        assert!(dot.contains("main"));
    }

    #[test]
    fn test_cfg_to_mermaid() {
        let mut blocks = HashMap::new();
        blocks.insert(
            0x1000,
            BasicBlock {
                address: 0x1000,
                size: 10,
                instructions: vec![RzInstruction {
                    address: 0x1000,
                    size: 5,
                    mnemonic: "push".to_string(),
                    operands: "rbp".to_string(),
                    bytes: vec![],
                    esil: None,
                    comment: None,
                }],
                jump_target: None,
                fail_target: None,
                block_type: BlockType::Normal,
            },
        );

        let cfg = ControlFlowGraph {
            function_name: "test_func".to_string(),
            entry: 0x1000,
            blocks,
            edges: vec![],
        };

        let mmd = RizinAnalyzer::cfg_to_mermaid(&cfg);
        assert!(mmd.contains("flowchart"));
        assert!(mmd.contains("test_func"));
    }

    #[test]
    fn test_hex_decode() {
        assert_eq!(hex_decode("48656c6c6f").unwrap(), b"Hello");
        assert_eq!(hex_decode("").unwrap(), Vec::<u8>::new());
        assert!(hex_decode("4").is_err());
    }
}
