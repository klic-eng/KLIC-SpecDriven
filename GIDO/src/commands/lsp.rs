//! LSP Integration - Language Server Protocol 지원
//!
//! VS Code, Neovim 등 에디터에서 GIDO 스펙 파일을 실시간으로 검증합니다.

use clap::Subcommand;
use colored::Colorize;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_lsp::jsonrpc::Result as LspResult;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer, LspService, Server};

const REQUIREMENT_NUMBER_PATTERN: &str = r"^(\d+)\.(\d+)";

fn compile_lsp_regex(pattern: &str) -> Result<regex::Regex, regex::Error> {
    regex::Regex::new(pattern)
}

/// LSP 액션
#[derive(Subcommand, Clone)]
pub enum LspAction {
    /// LSP 서버 시작 (stdio)
    Start {
        /// 디버그 모드
        #[arg(long)]
        debug: bool,
    },
    /// LSP 상태 확인 및 설정 안내
    Status,
    /// VS Code 설정 생성
    Setup {
        /// 에디터 (vscode, neovim)
        #[arg(default_value = "vscode")]
        editor: String,
    },
}

/// GIDO LSP 백엔드
#[derive(Debug)]
struct GidoLsp {
    client: Client,
    documents: Arc<RwLock<HashMap<Url, String>>>,
    debug: bool,
}

impl GidoLsp {
    fn new(client: Client, debug: bool) -> Self {
        Self {
            client,
            documents: Arc::new(RwLock::new(HashMap::new())),
            debug,
        }
    }

    /// EARS 형식 검증
    async fn validate_document(&self, _uri: &Url, text: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();

        let Ok(req_re) = compile_lsp_regex(REQUIREMENT_NUMBER_PATTERN) else {
            return diagnostics;
        };

        for (line_num, line) in text.lines().enumerate() {
            // EARS 키워드 검사
            if line.contains("SHALL")
                || line.contains("MUST")
                || line.contains("SHOULD")
                || line.contains("MAY")
            {
                // 올바른 형식 확인: WHEN ... THE SYSTEM SHALL/MUST/SHOULD/MAY ...
                if !line.contains("WHEN") && !line.contains("THE SYSTEM") {
                    // 경고: EARS 형식 불완전
                    if line.contains("SHALL") || line.contains("MUST") {
                        diagnostics.push(Diagnostic {
                            range: Range {
                                start: Position {
                                    line: line_num as u32,
                                    character: 0,
                                },
                                end: Position {
                                    line: line_num as u32,
                                    character: line.len() as u32,
                                },
                            },
                            severity: Some(DiagnosticSeverity::WARNING),
                            code: Some(NumberOrString::String("EARS-001".to_string())),
                            source: Some("gido".to_string()),
                            message: "EARS 형식 권장: WHEN [조건] THE SYSTEM SHALL/MUST [동작]"
                                .to_string(),
                            ..Default::default()
                        });
                    }
                }
            }

            // 요구사항 번호 형식 검사 (1.1, 2.3 등)
            if req_re.is_match(line.trim()) {
                // 요구사항에 SHALL/MUST/SHOULD/MAY가 없으면 경고
                if !line.contains("SHALL")
                    && !line.contains("MUST")
                    && !line.contains("SHOULD")
                    && !line.contains("MAY")
                {
                    diagnostics.push(Diagnostic {
                        range: Range {
                            start: Position {
                                line: line_num as u32,
                                character: 0,
                            },
                            end: Position {
                                line: line_num as u32,
                                character: line.len() as u32,
                            },
                        },
                        severity: Some(DiagnosticSeverity::HINT),
                        code: Some(NumberOrString::String("RFC2119-001".to_string())),
                        source: Some("gido".to_string()),
                        message: "RFC 2119 키워드 권장: SHALL, MUST, SHOULD, MAY".to_string(),
                        ..Default::default()
                    });
                }
            }

            // 빈 WHEN 절 검사
            if line.contains("WHEN") && line.trim().ends_with("WHEN") {
                diagnostics.push(Diagnostic {
                    range: Range {
                        start: Position {
                            line: line_num as u32,
                            character: 0,
                        },
                        end: Position {
                            line: line_num as u32,
                            character: line.len() as u32,
                        },
                    },
                    severity: Some(DiagnosticSeverity::ERROR),
                    code: Some(NumberOrString::String("EARS-002".to_string())),
                    source: Some("gido".to_string()),
                    message: "WHEN 절에 조건이 필요합니다".to_string(),
                    ..Default::default()
                });
            }
        }

        diagnostics
    }

    /// 자동완성 항목 생성
    fn get_completions(&self, text: &str, position: Position) -> Vec<CompletionItem> {
        let mut items = Vec::new();

        // 현재 라인 가져오기
        let lines: Vec<&str> = text.lines().collect();
        let current_line = lines.get(position.line as usize).unwrap_or(&"");

        // EARS 키워드 자동완성
        if current_line.trim().is_empty() || current_line.ends_with(" ") {
            // 요구사항 템플릿
            items.push(CompletionItem {
                label: "WHEN ... THE SYSTEM SHALL".to_string(),
                kind: Some(CompletionItemKind::SNIPPET),
                insert_text: Some("WHEN ${1:조건} THE SYSTEM SHALL ${2:동작}".to_string()),
                insert_text_format: Some(InsertTextFormat::SNIPPET),
                detail: Some("EARS Ubiquitous 패턴".to_string()),
                documentation: Some(Documentation::String(
                    "기본 요구사항 형식. 항상 적용되는 동작을 정의합니다.".to_string(),
                )),
                ..Default::default()
            });

            items.push(CompletionItem {
                label: "WHEN ... THE SYSTEM MUST".to_string(),
                kind: Some(CompletionItemKind::SNIPPET),
                insert_text: Some("WHEN ${1:조건} THE SYSTEM MUST ${2:동작}".to_string()),
                insert_text_format: Some(InsertTextFormat::SNIPPET),
                detail: Some("EARS + RFC 2119 필수 요구사항".to_string()),
                documentation: Some(Documentation::String(
                    "절대 필수 요구사항. 예외 없이 반드시 구현해야 합니다.".to_string(),
                )),
                ..Default::default()
            });

            items.push(CompletionItem {
                label: "IF ... THEN THE SYSTEM SHALL".to_string(),
                kind: Some(CompletionItemKind::SNIPPET),
                insert_text: Some("IF ${1:조건} THEN THE SYSTEM SHALL ${2:동작}".to_string()),
                insert_text_format: Some(InsertTextFormat::SNIPPET),
                detail: Some("EARS State-Driven 패턴".to_string()),
                documentation: Some(Documentation::String(
                    "상태 기반 요구사항. 특정 상태일 때의 동작을 정의합니다.".to_string(),
                )),
                ..Default::default()
            });

            items.push(CompletionItem {
                label: "WHERE ... THE SYSTEM MAY".to_string(),
                kind: Some(CompletionItemKind::SNIPPET),
                insert_text: Some("WHERE ${1:조건} THE SYSTEM MAY ${2:동작}".to_string()),
                insert_text_format: Some(InsertTextFormat::SNIPPET),
                detail: Some("EARS Optional 패턴".to_string()),
                documentation: Some(Documentation::String(
                    "선택적 요구사항. 구현이 선택 사항인 기능을 정의합니다.".to_string(),
                )),
                ..Default::default()
            });
        }

        // RFC 2119 키워드 자동완성
        if current_line.contains("SYSTEM") && !current_line.contains("SHALL") {
            for keyword in &["SHALL", "MUST", "SHOULD", "MAY"] {
                items.push(CompletionItem {
                    label: keyword.to_string(),
                    kind: Some(CompletionItemKind::KEYWORD),
                    detail: Some(format!("RFC 2119 {}", keyword)),
                    documentation: Some(Documentation::String(match *keyword {
                        "SHALL" | "MUST" => "절대 필수 - 예외 없이 반드시 구현".to_string(),
                        "SHOULD" => "강력 권장 - 정당한 사유가 있으면 예외 가능".to_string(),
                        "MAY" => "선택 사항 - 구현 여부 자유".to_string(),
                        _ => "".to_string(),
                    })),
                    ..Default::default()
                });
            }
        }

        items
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for GidoLsp {
    async fn initialize(&self, _: InitializeParams) -> LspResult<InitializeResult> {
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                completion_provider: Some(CompletionOptions {
                    trigger_characters: Some(vec![" ".to_string(), "\n".to_string()]),
                    ..Default::default()
                }),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                diagnostic_provider: Some(DiagnosticServerCapabilities::Options(
                    DiagnosticOptions::default(),
                )),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: "gido-lsp".to_string(),
                version: Some(env!("CARGO_PKG_VERSION").to_string()),
            }),
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        if self.debug {
            self.client
                .log_message(MessageType::INFO, "GIDO LSP initialized")
                .await;
        }
    }

    async fn shutdown(&self) -> LspResult<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let uri = params.text_document.uri.clone();
        let text = params.text_document.text.clone();

        // 문서 저장
        self.documents
            .write()
            .await
            .insert(uri.clone(), text.clone());

        // 진단 실행
        let diagnostics = self.validate_document(&uri, &text).await;
        self.client
            .publish_diagnostics(uri, diagnostics, None)
            .await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.uri.clone();

        if let Some(change) = params.content_changes.into_iter().next() {
            let text = change.text;

            // 문서 업데이트
            self.documents
                .write()
                .await
                .insert(uri.clone(), text.clone());

            // 진단 실행
            let diagnostics = self.validate_document(&uri, &text).await;
            self.client
                .publish_diagnostics(uri, diagnostics, None)
                .await;
        }
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        self.documents
            .write()
            .await
            .remove(&params.text_document.uri);
    }

    async fn completion(&self, params: CompletionParams) -> LspResult<Option<CompletionResponse>> {
        let uri = &params.text_document_position.text_document.uri;
        let position = params.text_document_position.position;

        let documents = self.documents.read().await;
        if let Some(text) = documents.get(uri) {
            let items = self.get_completions(text, position);
            return Ok(Some(CompletionResponse::Array(items)));
        }

        Ok(None)
    }

    async fn hover(&self, params: HoverParams) -> LspResult<Option<Hover>> {
        let uri = &params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;

        let documents = self.documents.read().await;
        if let Some(text) = documents.get(uri) {
            let lines: Vec<&str> = text.lines().collect();
            if let Some(line) = lines.get(position.line as usize) {
                // RFC 2119 키워드 호버
                for keyword in &["SHALL", "MUST", "SHOULD", "MAY"] {
                    if line.contains(keyword) {
                        let description = match *keyword {
                            "SHALL" | "MUST" => {
                                "**절대 필수 (MUST/SHALL)**\n\n\
                                이 키워드가 포함된 요구사항은 예외 없이 반드시 구현되어야 합니다.\n\n\
                                - 테스트 커버리지 100% 필수\n\
                                - 구현 누락 시 PR 거부"
                            }
                            "SHOULD" => {
                                "**강력 권장 (SHOULD)**\n\n\
                                정당한 사유가 있는 경우에만 예외가 허용됩니다.\n\n\
                                - 예외 시 문서화 필수\n\
                                - 리뷰어 승인 필요"
                            }
                            "MAY" => {
                                "**선택 사항 (MAY)**\n\n\
                                구현 여부는 개발자의 판단에 따릅니다.\n\n\
                                - Nice-to-have 기능\n\
                                - 추후 구현 가능"
                            }
                            _ => ""
                        };

                        return Ok(Some(Hover {
                            contents: HoverContents::Markup(MarkupContent {
                                kind: MarkupKind::Markdown,
                                value: description.to_string(),
                            }),
                            range: None,
                        }));
                    }
                }

                // EARS 패턴 호버
                if line.contains("WHEN") {
                    return Ok(Some(Hover {
                        contents: HoverContents::Markup(MarkupContent {
                            kind: MarkupKind::Markdown,
                            value: "**EARS Event-Driven Pattern**\n\n\
                                `WHEN [이벤트] THE SYSTEM SHALL [동작]`\n\n\
                                이벤트가 발생했을 때의 시스템 동작을 정의합니다."
                                .to_string(),
                        }),
                        range: None,
                    }));
                }
            }
        }

        Ok(None)
    }
}

/// LSP 명령어 핸들러
pub fn handle_lsp(action: LspAction) -> Result<(), String> {
    match action {
        LspAction::Start { debug } => handle_lsp_start(debug),
        LspAction::Status => handle_lsp_status(),
        LspAction::Setup { editor } => handle_lsp_setup(&editor),
    }
}

/// LSP 서버 시작
fn handle_lsp_start(debug: bool) -> Result<(), String> {
    // tokio 런타임 생성
    let rt = tokio::runtime::Runtime::new().map_err(|e| format!("런타임 생성 실패: {}", e))?;

    rt.block_on(async {
        let stdin = tokio::io::stdin();
        let stdout = tokio::io::stdout();

        let (service, socket) = LspService::new(|client| GidoLsp::new(client, debug));
        Server::new(stdin, stdout, socket).serve(service).await;
    });

    Ok(())
}

/// LSP 상태 확인
fn handle_lsp_status() -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📝 GIDO LSP Status".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    println!("\n  {} GIDO LSP 서버 정보:", "ℹ".cyan());
    println!("    버전: {}", env!("CARGO_PKG_VERSION"));
    println!("    프로토콜: Language Server Protocol 3.17");

    println!("\n  {} 지원 기능:", "✨".cyan());
    println!("    - EARS 형식 실시간 검증");
    println!("    - RFC 2119 키워드 자동완성");
    println!("    - 요구사항 패턴 스니펫");
    println!("    - 키워드 호버 설명");

    println!("\n  {} 에디터 설정:", "🔧".cyan());
    println!("    gido lsp setup vscode   # VS Code 설정 생성");
    println!("    gido lsp setup neovim   # Neovim 설정 생성");

    println!("\n  {} 서버 시작:", "🚀".cyan());
    println!("    gido lsp start          # stdio 모드");
    println!("    gido lsp start --debug  # 디버그 모드");

    Ok(())
}

/// 에디터 설정 생성
fn handle_lsp_setup(editor: &str) -> Result<(), String> {
    match editor {
        "vscode" => {
            let config = r#"{
    "gido.enable": true,
    "gido.lsp.path": "gido",
    "gido.lsp.args": ["lsp", "start"],
    "[markdown]": {
        "editor.quickSuggestions": {
            "other": true,
            "comments": false,
            "strings": false
        }
    }
}"#;
            println!("\n  {} VS Code 설정 (.vscode/settings.json):", "📄".cyan());
            println!("{}", config);

            println!("\n  {} VS Code 확장 설치 (추후 지원):", "ℹ".yellow());
            println!("    ext install gido-vscode");
        }
        "neovim" => {
            let config = r#"-- ~/.config/nvim/lua/lsp/gido.lua
local lspconfig = require('lspconfig')
local configs = require('lspconfig.configs')

if not configs.gido then
    configs.gido = {
        default_config = {
            cmd = { 'gido', 'lsp', 'start' },
            filetypes = { 'markdown' },
            root_dir = function(fname)
                return lspconfig.util.find_git_ancestor(fname)
                    or lspconfig.util.path.dirname(fname)
            end,
            settings = {},
        },
    }
end

lspconfig.gido.setup({
    on_attach = function(client, bufnr)
        -- 키 바인딩
        vim.keymap.set('n', 'K', vim.lsp.buf.hover, { buffer = bufnr })
        vim.keymap.set('n', 'gd', vim.lsp.buf.definition, { buffer = bufnr })
    end,
})"#;
            println!("\n  {} Neovim 설정:", "📄".cyan());
            println!("{}", config);
        }
        _ => {
            return Err(format!("지원하지 않는 에디터: {}", editor));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lsp_status() {
        // 단순 호출 테스트
        assert!(handle_lsp_status().is_ok());
    }

    #[test]
    fn compile_lsp_regex_reports_invalid_patterns() {
        let err = compile_lsp_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }
}
