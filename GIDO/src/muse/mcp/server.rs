//! MCP Server
//!
//! JSON-RPC 2.0 기반 MCP 서버 구현

use super::protocol::*;
use super::tools::ToolRegistry;
use std::io::{self, BufRead, BufReader, Write, BufWriter};
use std::sync::Arc;
use tokio::sync::Mutex;

/// MCP 서버 설정
#[derive(Debug, Clone)]
pub struct McpConfig {
    pub server_info: ServerInfo,
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            server_info: ServerInfo::default(),
        }
    }
}

/// MCP 서버
pub struct MuseMcpServer {
    config: McpConfig,
    tool_registry: Arc<Mutex<ToolRegistry>>,
    initialized: Arc<Mutex<bool>>,
}

impl MuseMcpServer {
    /// 새 서버 생성
    pub fn new(config: McpConfig) -> Self {
        Self {
            config,
            tool_registry: Arc::new(Mutex::new(ToolRegistry::new())),
            initialized: Arc::new(Mutex::new(false)),
        }
    }

    /// stdio에서 실행
    pub async fn run_stdio(&self) -> Result<(), Box<dyn std::error::Error>> {
        let stdin = io::stdin();
        let stdout = io::stdout();
        let reader = BufReader::new(stdin.lock());
        let mut writer = BufWriter::new(stdout.lock());

        // 줄 단위로 읽기
        for line in reader.lines() {
            let line = line?;

            // JSON 파싱
            let request: McpRequest = serde_json::from_str(&line)
                .map_err(|e| format!("Failed to parse MCP request: {}", e))?;

            // 요청 처리
            let response = self.handle_request(request).await;

            // 응답 작성
            let response_json = match response {
                McpResponse::Result(r) => serde_json::to_string(&r),
                McpResponse::Error(e) => serde_json::to_string(&e),
            };

            writeln!(writer, "{}", response_json.map_err(|e| format!("Failed to serialize response: {}", e))?)?;
            writer.flush()?;
        }

        Ok(())
    }

    /// 요청 처리
    async fn handle_request(&self, request: McpRequest) -> McpResponse {
        match request.method {
            McpMethod::Initialize { params } => {
                self.handle_initialize(params).await
            }

            McpMethod::ToolsList => {
                self.handle_tools_list().await
            }

            McpMethod::ToolsCall { params } => {
                self.handle_tools_call(params).await
            }

            McpMethod::ResourcesList => {
                self.handle_resources_list().await
            }

            McpMethod::ResourcesRead { params } => {
                self.handle_resources_read(params).await
            }

            McpMethod::PromptsList => {
                self.handle_prompts_list().await
            }

            McpMethod::Shutdown => {
                self.handle_shutdown().await
            }

            McpMethod::NotificationsInitialized => {
                // 알림 처리 (로그만)
                log::trace!("Received initialized notification");
                McpResponse::Result(McpResultResponse::new(request.id, serde_json::json!({})))
            }

            _ => {
                McpResponse::Error(McpErrorResponse::from_code(
                    request.id,
                    error_codes::METHOD_NOT_FOUND,
                    "Method not found"
                ))
            }
        }
    }

    /// initialize 처리
    async fn handle_initialize(&self, params: InitializeParams) -> McpResponse {
        *self.initialized.lock().await = true;

        let capabilities = ServerCapabilities {
            tools: Some(ToolsCapability {
                list_changed: Some(false),
            }),
            resources: Some(ResourcesCapability {
                subscribe: Some(false),
                list_changed: Some(false),
            }),
            prompts: Some(PromptsCapability {
                list_changed: Some(false),
            }),
        };

        let result = serde_json::json!({
            "protocolVersion": self.config.server_info.protocol_version,
            "capabilities": capabilities,
            "serverInfo": {
                "name": self.config.server_info.name,
                "version": self.config.server_info.version
            }
        });

        McpResponse::Result(McpResultResponse::new(None, result))
    }

    /// tools/list 처리
    async fn handle_tools_list(&self) -> McpResponse {
        let registry = self.tool_registry.lock().await;
        let tools = registry.list_tools();

        let result = serde_json::json!({
            "tools": tools
        });

        McpResponse::Result(McpResultResponse::new(None, result))
    }

    /// tools/call 처리
    async fn handle_tools_call(&self, params: ToolCallParams) -> McpResponse {
        let registry = self.tool_registry.lock().await;

        match registry.call_tool(&params.name, params.arguments.as_ref()).await {
            Ok(output) => {
                let result = serde_json::json!({
                    "content": output.content,
                    "isError": output.is_error
                });

                McpResponse::Result(McpResultResponse::new(None, result))
            }
            Err(e) => {
                McpResponse::Error(McpErrorResponse::from_code(
                    None,
                    error_codes::INTERNAL_ERROR,
                    &format!("Tool execution failed: {}", e)
                ))
            }
        }
    }

    /// resources/list 처리
    async fn handle_resources_list(&self) -> McpResponse {
        // 리소스는 현재 지원하지 않음
        let result = serde_json::json!({
            "resources": []
        });

        McpResponse::Result(McpResultResponse::new(None, result))
    }

    /// resources/read 처리
    async fn handle_resources_read(&self, _params: ResourceReadParams) -> McpResponse {
        McpResponse::Error(McpErrorResponse::from_code(
            None,
            error_codes::METHOD_NOT_FOUND,
            "Resources not supported"
        ))
    }

    /// prompts/list 처리
    async fn handle_prompts_list(&self) -> McpResponse {
        // 프롬프트는 현재 지원하지 않음
        let result = serde_json::json!({
            "prompts": []
        });

        McpResponse::Result(McpResultResponse::new(None, result))
    }

    /// shutdown 처리
    async fn handle_shutdown(&self) -> McpResponse {
        let result = serde_json::json!({});
        McpResponse::Result(McpResultResponse::new(None, result))
    }

    /// 툴 레지스트리 접근
    pub fn tool_registry(&self) -> Arc<Mutex<ToolRegistry>> {
        self.tool_registry.clone()
    }
}

impl Default for MuseMcpServer {
    fn default() -> Self {
        Self::new(McpConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mcp_server_creation() {
        let server = MuseMcpServer::new(McpConfig::default());
        assert!(!*server.initialized.lock().await);
    }

    #[tokio::test]
    async fn test_handle_initialize() {
        let server = MuseMcpServer::new(McpConfig::default());

        let params = InitializeParams {
            protocol_version: "2024-11-05".to_string(),
            capabilities: ClientCapabilities::default(),
            client_info: ClientInfo {
                name: "test-client".to_string(),
                version: "1.0.0".to_string(),
            },
        };

        let response = server.handle_initialize(params).await;
        assert!(matches!(response, McpResponse::Result(_)));
    }

    #[tokio::test]
    async fn test_handle_tools_list() {
        let server = MuseMcpServer::new(McpConfig::default());
        let response = server.handle_tools_list().await;
        assert!(matches!(response, McpResponse::Result(_)));
    }

    #[tokio::test]
    async fn test_handle_shutdown() {
        let server = MuseMcpServer::new(McpConfig::default());
        let response = server.handle_shutdown().await;
        assert!(matches!(response, McpResponse::Result(_)));
    }
}
