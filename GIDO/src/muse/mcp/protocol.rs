//! MCP Protocol Types
//!
//! Model Context Protocol (MCP) JSON-RPC 2.0 타입 정의

use serde::{Deserialize, Serialize};
use anyhow::Result;

/// MCP 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpRequest {
    pub jsonrpc: String,
    pub id: Option<serde_json::Value>,
    #[serde(flatten)]
    pub method: McpMethod,
}

impl McpRequest {
    /// 새 요청 생성
    pub fn new(method: McpMethod, id: Option<serde_json::Value>) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            method,
        }
    }
}

/// MCP 메서드
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "method")]
pub enum McpMethod {
    #[serde(rename = "initialize")]
    Initialize { params: InitializeParams },

    #[serde(rename = "notifications/initialized")]
    NotificationsInitialized,

    #[serde(rename = "tools/list")]
    ToolsList,

    #[serde(rename = "tools/call")]
    ToolsCall { params: ToolCallParams },

    #[serde(rename = "resources/list")]
    ResourcesList,

    #[serde(rename = "resources/read")]
    ResourcesRead { params: ResourceReadParams },

    #[serde(rename = "prompts/list")]
    PromptsList,

    #[serde(rename = "shutdown")]
    Shutdown,
}

/// 초기화 파라미터
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitializeParams {
    pub protocol_version: String,
    pub capabilities: ClientCapabilities,
    pub client_info: ClientInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientCapabilities {
    pub experimental: Option<serde_json::Value>,
    pub sampling: Option<serde_json::Value>,
}

impl Default for ClientCapabilities {
    fn default() -> Self {
        Self {
            experimental: None,
            sampling: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientInfo {
    pub name: String,
    pub version: String,
}

/// 툴 호출 파라미터
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallParams {
    pub name: String,
    pub arguments: Option<serde_json::Value>,
}

/// 리소스 읽기 파라미터
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceReadParams {
    pub uri: String,
}

/// MCP 응답
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpResponse {
    Result(McpResultResponse),
    Error(McpErrorResponse),
}

/// MCP 성공 응답
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpResultResponse {
    pub jsonrpc: String,
    pub id: Option<serde_json::Value>,
    pub result: serde_json::Value,
}

impl McpResultResponse {
    /// 새 결과 응답 생성
    pub fn new(id: Option<serde_json::Value>, result: serde_json::Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result,
        }
    }
}

/// MCP 에러 응답
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpErrorResponse {
    pub jsonrpc: String,
    pub id: Option<serde_json::Value>,
    pub error: McpError,
}

impl McpErrorResponse {
    /// 새 에러 응답 생성
    pub fn new(id: Option<serde_json::Value>, error: McpError) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            error,
        }
    }

    /// 에러 코드로 에러 응답 생성
    pub fn from_code(id: Option<serde_json::Value>, code: i32, message: &str) -> Self {
        Self::new(id, McpError {
            code,
            message: message.to_string(),
            data: None,
        })
    }
}

/// MCP 에러
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpError {
    pub code: i32,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

/// MCP 에러 코드
pub mod error_codes {
    pub const PARSE_ERROR: i32 = -32700;
    pub const INVALID_REQUEST: i32 = -32600;
    pub const METHOD_NOT_FOUND: i32 = -32601;
    pub const INVALID_PARAMS: i32 = -32602;
    pub const INTERNAL_ERROR: i32 = -32603;
}

/// 서버 정보
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfo {
    pub name: String,
    pub version: String,
    pub protocol_version: String,
}

impl Default for ServerInfo {
    fn default() -> Self {
        Self {
            name: "gido-muse".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            protocol_version: "2024-11-05".to_string(),
        }
    }
}

/// 서버 능력
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerCapabilities {
    pub tools: Option<ToolsCapability>,
    pub resources: Option<ResourcesCapability>,
    pub prompts: Option<PromptsCapability>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsCapability {
    pub list_changed: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourcesCapability {
    pub subscribe: Option<bool>,
    pub list_changed: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptsCapability {
    pub list_changed: Option<bool>,
}

/// 툴 정의
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mcp_request_creation() {
        let method = McpMethod::Initialize {
            params: InitializeParams {
                protocol_version: "2024-11-05".to_string(),
                capabilities: ClientCapabilities::default(),
                client_info: ClientInfo {
                    name: "claude-desktop".to_string(),
                    version: "1.0.0".to_string(),
                },
            },
        };

        let request = McpRequest::new(method, Some(serde_json::json!("test-id")));
        assert_eq!(request.jsonrpc, "2.0");
    }

    #[test]
    fn test_mcp_response_result() {
        let response = McpResultResponse::new(
            Some(serde_json::json!("test-id")),
            serde_json::json!({"status": "ok"})
        );
        assert_eq!(response.jsonrpc, "2.0");
    }

    #[test]
    fn test_mcp_response_error() {
        let error = McpErrorResponse::from_code(
            Some(serde_json::json!("test-id")),
            error_codes::METHOD_NOT_FOUND,
            "Method not found"
        );
        assert_eq!(error.error.code, error_codes::METHOD_NOT_FOUND);
    }

    #[test]
    fn test_server_info_default() {
        let info = ServerInfo::default();
        assert_eq!(info.name, "gido-muse");
        assert_eq!(info.protocol_version, "2024-11-05");
    }
}
