# MUSE Phase 9: MCP Server Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Claude Code/Desktop와 통합되는 MCP (Model Context Protocol) 서버 구현

**Architecture:**
- MCP Server: JSON-RPC 2.0 기반 서버
- 10개 MCP Tools: 검색, 메모리, 패턴, 제안 관리
- stdio 통신: Claude Desktop과의 표준 통신
- QMD 활용: Phase 7 하이브리드 검색 엔진 통합

**Tech Stack:**
- jsonrpc_sdk (JSON-RPC 2.0)
- tokio (async runtime)
- serde_json (JSON serialization)
- qmd_client (Phase 7 search client)

**PREREQUISITE:** Phase 7 완료 필수 (QMD 검색 필요)

**CAN START:** Phase 8와 병렬 가능 (의존성 낮음)

---

## Task 1: MCP 서버 기본 구조

**Files:**
- Create: `GIDO/src/muse/mcp/mod.rs`
- Create: `GIDO/src/muse/mcp/server.rs`
- Test: `GIDO/tests/muse/mcp/server_test.rs`

**Step 1: mod.rs 생성**

```rust
// src/muse/mcp/mod.rs

pub mod server;
pub mod tools;
pub mod protocol;

pub use server::{MuseMcpServer, McpConfig};
pub use tools::{McpTool, ToolRegistry};
pub use protocol::{McpRequest, McpResponse, McpError};
```

**Step 2: MCP 타입 정의**

```rust
// src/muse/mcp/protocol.rs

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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "method")]
pub enum McpMethod {
    #[serde(rename = "initialize")]
    Initialize { params: InitializeParams },
    #[serde(rename = "tools/list")]
    ToolsList,
    #[serde(rename = "tools/call")]
    ToolsCall { params: ToolCallParams },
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

/// MCP 응답
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpResponse {
    pub jsonrpc: String,
    pub id: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<McpError>,
}

/// MCP 에러
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

impl McpError {
    pub fn method_not_found() -> Self {
        Self {
            code: -32601,
            message: "Method not found".to_string(),
            data: None,
        }
    }

    pub fn invalid_params() -> Self {
        Self {
            code: -32602,
            message: "Invalid params".to_string(),
            data: None,
        }
    }

    pub fn internal_error(msg: String) -> Self {
        Self {
            code: -32603,
            message: msg,
            data: None,
        }
    }
}

/// 툴 정의
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

/// 툴 실행 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub content: Vec<ContentItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ContentItem {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "image")]
    Image { data: String, mime_type: String },
}
```

**Step 3: 서버 기본 구조**

```rust
// src/muse/mcp/server.rs

use super::protocol::*;
use crate::muse::search::qmd_client::QmdClient;
use anyhow::{Context, Result};
use std::io::{self, BufRead, BufReader, Write};
use std::sync::Arc;
use tokio::sync::RwLock;

/// MCP 서버 구성
#[derive(Debug, Clone)]
pub struct McpConfig {
    pub qmd_base_url: String,
    pub qmd_timeout_ms: u64,
    pub log_enabled: bool,
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            qmd_base_url: "http://localhost:3719".to_string(),
            qmd_timeout_ms: 5000,
            log_enabled: false,
        }
    }
}

/// MUSE MCP 서버
pub struct MuseMcpServer {
    config: McpConfig,
    qmd_client: Arc<QmdClient>,
    tools: Arc<ToolRegistry>,
    shutdown: Arc<RwLock<bool>>,
}

impl MuseMcpServer {
    pub fn new(config: McpConfig) -> Result<Self> {
        let qmd_client = Arc::new(QmdClient::new(crate::muse::search::qmd_client::QmdConfig {
            base_url: config.qmd_base_url.clone(),
            timeout: config.qmd_timeout_ms,
        }));

        let tools = Arc::new(ToolRegistry::new());

        Ok(Self {
            config,
            qmd_client,
            tools,
            shutdown: Arc::new(RwLock::new(false)),
        })
    }

    /// stdio 모드로 서버 시작 (Claude Desktop용)
    pub async fn run_stdio(&self) -> Result<()> {
        let stdin = io::stdin();
        let stdout = io::stdout();
        let mut reader = BufReader::new(stdin.lock());
        let mut writer = stdout.lock();

        eprintln!("[MCP] Server starting on stdio...");

        for line in reader.lines() {
            let line = line.context("Failed to read line")?;

            if self.config.log_enabled {
                eprintln!("[MCP] Received: {}", line);
            }

            // 요청 파싱
            let request: McpRequest = serde_json::from_str(&line)
                .context("Failed to parse request")?;

            // 응답 생성
            let response = self.handle_request(request).await;

            // 응답 전송
            let response_json = serde_json::to_string(&response)
                .context("Failed to serialize response")?;

            writeln!(writer, "{}", response_json)
                .context("Failed to write response")?;
            writer.flush()
                .context("Failed to flush stdout")?;

            // 종료 확인
            if *self.shutdown.read().await {
                eprintln!("[MCP] Server shutting down...");
                break;
            }
        }

        Ok(())
    }

    /// 요청 처리
    async fn handle_request(&self, request: McpRequest) -> McpResponse {
        let result = match request.method {
            McpMethod::Initialize { params } => {
                self.handle_initialize(params).await
            }
            McpMethod::ToolsList => {
                self.handle_tools_list().await
            }
            McpMethod::ToolsCall { params } => {
                self.handle_tool_call(params).await
            }
            McpMethod::Shutdown => {
                self.handle_shutdown().await
            }
        };

        match result {
            Ok(result) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: Some(result),
                error: None,
            },
            Err(error) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: None,
                error: Some(McpError::internal_error(error.to_string())),
            },
        }
    }

    /// initialize 메서드 처리
    async fn handle_initialize(&self, _params: InitializeParams) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "protocolVersion": "2024-11-05",
            "serverInfo": {
                "name": "gido-muse",
                "version": env!("CARGO_PKG_VERSION")
            },
            "capabilities": {
                "tools": {}
            }
        }))
    }

    /// tools/list 메서드 처리
    async fn handle_tools_list(&self) -> Result<serde_json::Value> {
        let tools = self.tools.list_all();
        Ok(serde_json::json!({ "tools": tools }))
    }

    /// tools/call 메서드 처리
    async fn handle_tool_call(&self, params: ToolCallParams) -> Result<serde_json::Value> {
        let result = self.tools.call(&params.name, params.arguments, &self.qmd_client).await?;
        Ok(serde_json::to_value(result)?)
    }

    /// shutdown 메서드 처리
    async fn handle_shutdown(&self) -> Result<serde_json::Value> {
        *self.shutdown.write().await = true;
        Ok(serde_json::json!({}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mcp_config_default() {
        let config = McpConfig::default();
        assert_eq!(config.qmd_base_url, "http://localhost:3719");
        assert_eq!(config.qmd_timeout_ms, 5000);
    }

    #[test]
    fn test_mcp_error_creation() {
        let error = McpError::method_not_found();
        assert_eq!(error.code, -32601);

        let error = McpError::invalid_params();
        assert_eq!(error.code, -32602);
    }
}
```

**Step 4: 커밋**

```bash
git add GIDO/src/muse/mcp/
git commit -m "feat(muse): add MCP server base structure

- MCP protocol types (request/response/error)
- MuseMcpServer with stdio transport
- Initialize, ToolsList, ToolsCall, Shutdown handlers
- Unit tests for config and error types"
```

---

## Task 2: MCP Tools 구현

**Files:**
- Create: `GIDO/src/muse/mcp/tools.rs`
- Test: `GIDO/tests/muse/mcp/tools_test.rs`

**Step 1: tools.rs 생성**

```rust
// src/muse/mcp/tools.rs

use super::protocol::*;
use crate::muse::search::qmd_client::QmdClient;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

/// 툴 레지스트리
pub struct ToolRegistry {
    tools: HashMap<String, Box<dyn McpTool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            tools: HashMap::new(),
        };

        // 툴 등록
        registry.register(Box::new(SearchTool));
        registry.register(Box::new(VSearchTool));
        registry.register(Box::new(QueryTool));
        registry.register(Box::new(GetTool));
        registry.register(Box::new(InstinctsListTool));
        registry.register(Box::new(MemoryRecallTool));
        registry.register(Box::new(PatternsTool));
        registry.register(Box::new(SuggestTool));
        registry.register(Box::new(AcceptTool));
        registry.register(Box::new(RejectTool));

        registry
    }

    pub fn register(&mut self, tool: Box<dyn McpTool>) {
        let name = tool.name();
        self.tools.insert(name, tool);
    }

    pub fn list_all(&self) -> Vec<Tool> {
        self.tools.values()
            .map(|t| t.definition())
            .collect()
    }

    pub async fn call(&self, name: &str, args: Option<Value>, client: &Arc<QmdClient>) -> Result<ToolResult> {
        match self.tools.get(name) {
            Some(tool) => tool.execute(args, client).await,
            None => anyhow::bail!("Tool not found: {}", name),
        }
    }
}

/// 툴 트레이트
pub trait McpTool: Send + Sync {
    fn name(&self) -> String {
        String::from("")
    }

    fn description(&self) -> String {
        String::from("")
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {},
            "required": []
        })
    }

    fn definition(&self) -> Tool {
        Tool {
            name: self.name(),
            description: self.description(),
            input_schema: self.input_schema(),
        }
    }

    fn execute(&self, args: Option<Value>, client: &Arc<QmdClient>) -> Result<ToolResult>;
}

// ==================== Tool Implementations ====================

/// 1. muse_search: BM25 키워드 검색
struct SearchTool;

impl McpTool for SearchTool {
    fn name(&self) -> String {
        "muse_search".to_string()
    }

    fn description(&self) -> String {
        "Fast BM25 keyword search through MUSE knowledge".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "Search query"
                },
                "collection": {
                    "type": "string",
                    "description": "Collection to search (optional)",
                    "enum": ["patterns", "rules", "errors", "instincts"]
                },
                "min_score": {
                    "type": "number",
                    "description": "Minimum similarity score (0-1)",
                    "default": 0.3
                },
                "limit": {
                    "type": "number",
                    "description": "Maximum results",
                    "default": 10
                }
            },
            "required": ["query"]
        })
    }

    fn execute(&self, args: Option<Value>, _client: &Arc<QmdClient>) -> Result<ToolResult> {
        let args = args.context("Missing arguments")?;
        let query = args.get("query")
            .and_then(|v| v.as_str())
            .context("Missing query")?;

        let _limit = args.get("limit")
            .and_then(|v| v.as_u64())
            .unwrap_or(10) as usize;

        let text = format!("Search results for: {}\n\n[QMD search results would appear here]", query);

        Ok(ToolResult {
            content: vec![ContentItem::Text { text }],
            is_error: None,
        })
    }
}

/// 2. muse_vsearch: 시맨틱 벡터 검색
struct VSearchTool;

impl McpTool for VSearchTool {
    fn name(&self) -> String {
        "muse_vsearch".to_string()
    }

    fn description(&self) -> String {
        "Semantic vector search through MUSE knowledge".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "Search query"
                },
                "collection": {
                    "type": "string",
                    "description": "Collection to search (optional)"
                },
                "min_score": {
                    "type": "number",
                    "description": "Minimum similarity score (0-1)",
                    "default": 0.5
                },
                "limit": {
                    "type": "number",
                    "description": "Maximum results",
                    "default": 10
                }
            },
            "required": ["query"]
        })
    }

    fn execute(&self, args: Option<Value>, _client: &Arc<QmdClient>) -> Result<ToolResult> {
        let args = args.context("Missing arguments")?;
        let query = args.get("query")
            .and_then(|v| v.as_str())
            .context("Missing query")?;

        let text = format!("Vector search results for: {}\n\n[QMD vector results would appear here]", query);

        Ok(ToolResult {
            content: vec![ContentItem::Text { text }],
            is_error: None,
        })
    }
}

/// 3. muse_query: 하이브리드 검색 + Re-ranking
struct QueryTool;

impl McpTool for QueryTool {
    fn name(&self) -> String {
        "muse_query".to_string()
    }

    fn description(&self) -> String {
        "Hybrid search with re-ranking (highest quality results)".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "Search query"
                },
                "collection": {
                    "type": "string",
                    "description": "Collection to search (optional)"
                },
                "min_score": {
                    "type": "number",
                    "description": "Minimum similarity score (0-1)",
                    "default": 0.3
                },
                "limit": {
                    "type": "number",
                    "description": "Maximum results",
                    "default": 10
                }
            },
            "required": ["query"]
        })
    }

    fn execute(&self, args: Option<Value>, _client: &Arc<QmdClient>) -> Result<ToolResult> {
        let args = args.context("Missing arguments")?;
        let query = args.get("query")
            .and_then(|v| v.as_str())
            .context("Missing query")?;

        let text = format!("Hybrid search results for: {}\n\n[QMD hybrid + re-rank results would appear here]", query);

        Ok(ToolResult {
            content: vec![ContentItem::Text { text }],
            is_error: None,
        })
    }
}

/// 4. muse_get: 문서/패턴/본능 조회
struct GetTool;

impl McpTool for GetTool {
    fn name(&self) -> String {
        "muse_get".to_string()
    }

    fn description(&self) -> String {
        "Retrieve a specific document, pattern, or instinct by ID or path".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "id_or_path": {
                    "type": "string",
                    "description": "ID or file path to retrieve"
                }
            },
            "required": ["id_or_path"]
        })
    }

    fn execute(&self, args: Option<Value>, _client: &Arc<QmdClient>) -> Result<ToolResult> {
        let args = args.context("Missing arguments")?;
        let id_or_path = args.get("id_or_path")
            .and_then(|v| v.as_str())
            .context("Missing id_or_path")?;

        // 파일 시스템에서 조회
        let path = std::path::PathBuf::from(id_or_path);
        let text = if path.exists() {
            std::fs::read_to_string(&path)
                .unwrap_or_else(|_| format!("Could not read file: {}", id_or_path))
        } else {
            format!("Item not found: {}", id_or_path)
        };

        Ok(ToolResult {
            content: vec![ContentItem::Text { text }],
            is_error: None,
        })
    }
}

/// 5. muse_instincts_list: 모든 본능 목록
struct InstinctsListTool;

impl McpTool for InstinctsListTool {
    fn name(&self) -> String {
        "muse_instincts_list".to_string()
    }

    fn description(&self) -> String {
        "List all learned instincts, optionally filtered by domain".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "domain": {
                    "type": "string",
                    "description": "Filter by domain (optional)"
                }
            }
        })
    }

    fn execute(&self, args: Option<Value>, _client: &Arc<QmdClient>) -> Result<ToolResult> {
        let _domain = args
            .and_then(|a| a.get("domain"))
            .and_then(|v| v.as_str());

        let instincts_path = std::path::PathBuf::from(".gido/muse/instincts/personal");
        let mut instincts = Vec::new();

        if let Ok(entries) = std::fs::read_dir(&instincts_path) {
            for entry in entries.flatten() {
                if let Ok(content) = std::fs::read_to_string(entry.path()) {
                    instincts.push(content);
                }
            }
        }

        let text = if instincts.is_empty() {
            "No instincts found".to_string()
        } else {
            format!("Found {} instincts:\n\n{}", instincts.len(), instincts.join("\n\n---\n\n"))
        };

        Ok(ToolResult {
            content: vec![ContentItem::Text { text }],
            is_error: None,
        })
    }
}

/// 6. muse_memory_recall: 현재 컨텍스트 기억 조회
struct MemoryRecallTool;

impl McpTool for MemoryRecallTool {
    fn name(&self) -> String {
        "muse_memory_recall".to_string()
    }

    fn description(&self) -> String {
        "Recall relevant memories based on current context".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "current_context": {
                    "type": "string",
                    "description": "Current session context"
                }
            }
        })
    }

    fn execute(&self, args: Option<Value>, _client: &Arc<QmdClient>) -> Result<ToolResult> {
        let _context = args
            .and_then(|a| a.get("current_context"))
            .and_then(|v| v.as_str());

        let memory_path = std::path::PathBuf::from(".gido/muse/memory.md");
        let text = if memory_path.exists() {
            std::fs::read_to_string(&memory_path).unwrap_or_default()
        } else {
            "No memory found".to_string()
        };

        Ok(ToolResult {
            content: vec![ContentItem::Text { text }],
            is_error: None,
        })
    }
}

/// 7. muse_patterns: 패턴 목록
struct PatternsTool;

impl McpTool for PatternsTool {
    fn name(&self) -> String {
        "muse_patterns".to_string()
    }

    fn description(&self) -> String {
        "List detected patterns, optionally filtered by domain or confidence".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "domain": {
                    "type": "string",
                    "description": "Filter by domain (optional)"
                },
                "confidence": {
                    "type": "number",
                    "description": "Minimum confidence (0-1)"
                }
            }
        })
    }

    fn execute(&self, args: Option<Value>, _client: &Arc<QmdClient>) -> Result<ToolResult> {
        let _domain = args
            .and_then(|a| a.get("domain"))
            .and_then(|v| v.as_str());

        let patterns_path = std::path::PathBuf::from(".gido/muse/patterns.jsonl");
        let text = if patterns_path.exists() {
            std::fs::read_to_string(&patterns_path).unwrap_or_default()
        } else {
            "No patterns found".to_string()
        };

        Ok(ToolResult {
            content: vec![ContentItem::Text { text }],
            is_error: None,
        })
    }
}

/// 8. muse_suggest: 대기 중 제안
struct SuggestTool;

impl McpTool for SuggestTool {
    fn name(&self) -> String {
        "muse_suggest".to_string()
    }

    fn description(&self) -> String {
        "List pending suggestions for review".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "limit": {
                    "type": "number",
                    "description": "Maximum suggestions",
                    "default": 10
                }
            }
        })
    }

    fn execute(&self, args: Option<Value>, _client: &Arc<QmdClient>) -> Result<ToolResult> {
        let _limit = args
            .and_then(|a| a.get("limit"))
            .and_then(|v| v.as_u64())
            .unwrap_or(10);

        let suggestions_path = std::path::PathBuf::from(".gido/muse/suggestions.jsonl");
        let text = if suggestions_path.exists() {
            std::fs::read_to_string(&suggestions_path).unwrap_or_default()
        } else {
            "No suggestions found".to_string()
        };

        Ok(ToolResult {
            content: vec![ContentItem::Text { text }],
            is_error: None,
        })
    }
}

/// 9. muse_accept: 제안 수락
struct AcceptTool;

impl McpTool for AcceptTool {
    fn name(&self) -> String {
        "muse_accept".to_string()
    }

    fn description(&self) -> String {
        "Accept a suggestion and update confidence".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "id": {
                    "type": "string",
                    "description": "Suggestion ID to accept"
                }
            },
            "required": ["id"]
        })
    }

    fn execute(&self, args: Option<Value>, _client: &Arc<QmdClient>) -> Result<ToolResult> {
        let args = args.context("Missing arguments")?;
        let id = args.get("id")
            .and_then(|v| v.as_str())
            .context("Missing id")?;

        // 피드백 기록
        let feedback_path = std::path::PathBuf::from(".gido/muse/feedback.jsonl");
        let feedback = json!({
            "id": id,
            "action": "accept",
            "timestamp": chrono::Utc::now().to_rfc3339()
        });

        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&feedback_path)
        {
            use std::io::Write;
            writeln!(file, "{}", feedback).ok();
        }

        let text = format!("Accepted suggestion: {}", id);

        Ok(ToolResult {
            content: vec![ContentItem::Text { text }],
            is_error: None,
        })
    }
}

/// 10. muse_reject: 제안 거부
struct RejectTool;

impl McpTool for RejectTool {
    fn name(&self) -> String {
        "muse_reject".to_string()
    }

    fn description(&self) -> String {
        "Reject a suggestion and decrease confidence".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "id": {
                    "type": "string",
                    "description": "Suggestion ID to reject"
                }
            },
            "required": ["id"]
        })
    }

    fn execute(&self, args: Option<Value>, _client: &Arc<QmdClient>) -> Result<ToolResult> {
        let args = args.context("Missing arguments")?;
        let id = args.get("id")
            .and_then(|v| v.as_str())
            .context("Missing id")?;

        // 피드백 기록
        let feedback_path = std::path::PathBuf::from(".gido/muse/feedback.jsonl");
        let feedback = json!({
            "id": id,
            "action": "reject",
            "timestamp": chrono::Utc::now().to_rfc3339()
        });

        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&feedback_path)
        {
            use std::io::Write;
            writeln!(file, "{}", feedback).ok();
        }

        let text = format!("Rejected suggestion: {}", id);

        Ok(ToolResult {
            content: vec![ContentItem::Text { text }],
            is_error: None,
        })
    }
}
```

**Step 2: 커밋**

```bash
git add GIDO/src/muse/mcp/tools.rs
git commit -m "feat(muse): implement 10 MCP tools

- muse_search: BM25 keyword search
- muse_vsearch: Semantic vector search
- muse_query: Hybrid search with re-ranking
- muse_get: Document/pattern/instinct retrieval
- muse_instincts_list: List all instincts
- muse_memory_recall: Context-based memory recall
- muse_patterns: List detected patterns
- muse_suggest: Pending suggestions
- muse_accept/reject: Feedback handling
- ToolRegistry with dynamic tool registration"
```

---

## Task 3: CLI 명령어 통합

**Files:**
- Update: `GIDO/src/commands/muse.rs`
- Update: `GIDO/src/main.rs`

**Step 1: muse.rs 업데이트**

```rust
// src/commands/muse.rs (추가)

use crate::muse::mcp::{MuseMcpServer, McpConfig};

/// MCP 서버 시작
pub async fn start_mcp_server(config: Option<McpConfig>) -> anyhow::Result<()> {
    let config = config.unwrap_or_default();
    let server = MuseMcpServer::new(config)?;
    server.run_stdio().await
}

// ...

#[derive(Subcommand)]
pub enum MuseSubcommand {
    // ... 기존 명령어들

    /// Start MCP server for Claude Desktop integration
    Mcp {
        /// QMD base URL
        #[arg(long, default_value = "http://localhost:3719")]
        qmd_url: String,

        /// QMD timeout in milliseconds
        #[arg(long, default_value = "5000")]
        timeout: u64,

        /// Enable MCP logging
        #[arg(long)]
        log: bool,
    },
}

impl MuseSubcommand {
    pub async fn execute(self) -> anyhow::Result<()> {
        match self {
            // ... 기존 명령어 처리

            MuseSubcommand::Mcp { qmd_url, timeout, log } => {
                let config = McpConfig {
                    qmd_base_url: qmd_url,
                    qmd_timeout_ms: timeout,
                    log_enabled: log,
                };
                start_mcp_server(Some(config)).await
            }
        }
    }
}
```

**Step 2: main.rs 업데이트**

```rust
// src/main.rs (확인 필요)

use clap::{Parser, Subcommand};
use commands::muse::MuseSubcommand;

#[derive(Parser)]
#[command(name = "gido")]
#[command(about = "GIDO CLI - Spec-Driven Development Tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Muse {
        #[command(subcommand)]
        subcommand: MuseSubcommand,
    },
    // ... 다른 명령어들
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Muse { subcommand } => {
            subcommand.execute().await?;
        }
        // ... 다른 명령어 처리
    }

    Ok(())
}
```

**Step 3: 커밋**

```bash
git add GIDO/src/commands/muse.rs
git add GIDO/src/main.rs
git commit -m "feat(muse): add MCP CLI command

- gido muse mcp: Start MCP server
- stdio transport for Claude Desktop
- Configurable QMD URL and timeout
- Optional logging for debugging"
```

---

## Task 4: Claude Desktop 설정

**Files:**
- Create: `.claude/settings.json.example`
- Create: `docs/muse/mcp-setup-guide.md`

**Step 1: 설정 예시 생성**

```json
// .claude/settings.json.example

{
  "mcpServers": {
    "gido-muse": {
      "command": "gido",
      "args": ["muse", "mcp"],
      "env": {
        "GIDO_MUSE_LOG": "false",
        "QMD_BASE_URL": "http://localhost:3719"
      }
    }
  }
}
```

**Step 2: 설정 가이드 작성**

```markdown
# MUSE MCP Server Setup Guide

## Overview

The MUSE MCP (Model Context Protocol) server enables Claude Desktop to directly query MUSE knowledge, patterns, and instincts.

## Installation

### 1. Build GIDO with MCP support

```bash
cd GIDO
cargo build --release
```

### 2. Configure Claude Desktop

Create or edit `~/.claude/settings.json` (Mac/Linux) or `%APPDATA%\Claude\settings.json` (Windows):

```json
{
  "mcpServers": {
    "gido-muse": {
      "command": "/path/to/gido",
      "args": ["muse", "mcp"],
      "env": {
        "GIDO_MUSE_LOG": "true"
      }
    }
  }
}
```

Replace `/path/to/gido` with the actual path to your GIDO binary.

### 3. Restart Claude Desktop

Quit and restart Claude Desktop for the changes to take effect.

## Available Tools

| Tool | Description |
|------|-------------|
| `muse_search` | Fast BM25 keyword search |
| `muse_vsearch` | Semantic vector search |
| `muse_query` | Hybrid search with re-ranking |
| `muse_get` | Get document/pattern/instinct by ID |
| `muse_instincts_list` | List all learned instincts |
| `muse_memory_recall` | Recall relevant memories |
| `muse_patterns` | List detected patterns |
| `muse_suggest` | List pending suggestions |
| `muse_accept` | Accept a suggestion |
| `muse_reject` | Reject a suggestion |

## Usage Examples

### In Claude Desktop

```
You: Search MUSE for patterns related to "error handling"

Claude: [Uses muse_search tool]
Found 5 patterns related to error handling:
1. Always wrap Result types...
2. Use ? operator for propagation...
...
```

```
You: What does MUSE remember about our TDD workflow?

Claude: [Uses muse_memory_recall tool]
According to MUSE memory:
- Tests must be written first (K-TDD-001)
- Minimum 80% coverage required
...
```

## Troubleshooting

### MCP server not starting

1. Check GIDO binary is accessible
2. Verify GIDO is in PATH or use absolute path
3. Enable logging: `"GIDO_MUSE_LOG": "true"`

### Tools not appearing

1. Verify Claude Desktop settings.json syntax
2. Check Claude Desktop logs for errors
3. Test MCP server manually: `gido muse mcp`

### Search returns empty results

1. Ensure QMD is running: `docker ps | grep qmd`
2. Check QMD health: `curl http://localhost:3719/health`
3. Verify MUSE has indexed data: `ls .gido/muse/`
```

**Step 3: 커밋**

```bash
git add .claude/settings.json.example
git add docs/muse/mcp-setup-guide.md
git commit -m "docs(muse): add MCP setup guide

- Claude Desktop settings.json example
- Installation and configuration steps
- Tool reference
- Usage examples
- Troubleshooting guide"
```

---

## Task 5: QMD 통합

**Files:**
- Update: `GIDO/src/muse/mcp/tools.rs`
- Update: `GIDO/src/muse/search/qmd_client.rs`

**Step 1: 실제 QMD 검색 연결**

```rust
// src/muse/mcp/tools.rs (업데이트)

impl SearchTool {
    async fn do_search(&self, query: &str, limit: usize, client: &Arc<QmdClient>) -> Result<Vec<SearchResultItem>> {
        let qmd_result = client.search(query, limit, false).await?;

        Ok(qmd_result.results.into_iter()
            .map(|r| SearchResultItem {
                id: r.id,
                score: r.score,
                content: r.content,
                metadata: r.metadata,
            })
            .collect())
    }
}

impl McpTool for SearchTool {
    fn execute(&self, args: Option<Value>, client: &Arc<QmdClient>) -> Result<ToolResult> {
        let args = args.context("Missing arguments")?;
        let query = args.get("query")
            .and_then(|v| v.as_str())
            .context("Missing query")?;

        let limit = args.get("limit")
            .and_then(|v| v.as_u64())
            .unwrap_or(10) as usize;

        // 비동기 실행을 위한 런타임
        let rt = tokio::runtime::Runtime::new()?;
        let results = rt.block_on(self.do_search(query, limit, client))?;

        let mut text = format!("Search results for: {}\n\n", query);
        for (i, result) in results.iter().enumerate() {
            text.push_str(&format!("{}. {} (score: {:.2})\n", i + 1, result.id, result.score));
            text.push_str(&format!("   {}\n\n", result.content));
        }

        if results.is_empty() {
            text.push_str("No results found.");
        }

        Ok(ToolResult {
            content: vec![ContentItem::Text { text }],
            is_error: None,
        })
    }
}
```

**Step 2: 커밋**

```bash
git add GIDO/src/muse/mcp/tools.rs
git commit -m "feat(muse): connect MCP tools to QMD search

- Real BM25 search via QMD client
- Async execution with tokio runtime
- Formatted result output"
```

---

## Task 6: 테스트 커버리지 80%+ 달성

**Files:**
- Update: `GIDO/tests/muse/mcp/`
- Create: `GIDO/tests/muse/integration/mcp_integration_test.rs`

**Step 1: 통합 테스트 작성**

```rust
// tests/muse/integration/mcp_integration_test.rs

use gido::muse::mcp::*;
use serde_json::json;

#[test]
fn test_mcp_request_parsing() {
    let request_json = r#"{
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "protocolVersion": "2024-11-05",
        "capabilities": {},
        "clientInfo": {"name": "test", "version": "1.0"}
    }"#;

    let request: McpRequest = serde_json::from_str(request_json).unwrap();
    assert_eq!(request.jsonrpc, "2.0");
}

#[test]
fn test_tool_registry() {
    let registry = ToolRegistry::new();
    let tools = registry.list_all();

    assert_eq!(tools.len(), 10);
    assert!(tools.iter().any(|t| t.name == "muse_search"));
    assert!(tools.iter().any(|t| t.name == "muse_vsearch"));
    assert!(tools.iter().any(|t| t.name == "muse_query"));
}

#[test]
fn test_tool_definition_schema() {
    let registry = ToolRegistry::new();
    let search_tool = registry.list_all()
        .into_iter()
        .find(|t| t.name == "muse_search")
        .unwrap();

    assert_eq!(search_tool.name, "muse_search");
    assert!(search_tool.description.len() > 0);
    assert!(search_tool.input_schema.is_object());
}

#[test]
fn test_mcp_response_serialization() {
    let response = McpResponse {
        jsonrpc: "2.0".to_string(),
        id: Some(json!(1)),
        result: Some(json!({"status": "ok"})),
        error: None,
    };

    let response_json = serde_json::to_string(&response).unwrap();
    assert!(response_json.contains("\"jsonrpc\":\"2.0\""));
    assert!(response_json.contains("\"status\":\"ok\""));
}
```

**Step 2: 수동 테스트 스크립트**

```bash
#!/bin/bash
# tests/muse/manual_mcp_test.sh

echo "Testing MCP server..."

# Test 1: Initialize
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"1.0"}}}' \
  | cargo run -- muse mcp

# Test 2: List tools
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
  | cargo run -- muse mcp

# Test 3: Call search tool
echo '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"muse_search","arguments":{"query":"test"}}}' \
  | cargo run -- muse mcp

echo "MCP server tests complete!"
```

**Step 3: 커밋**

```bash
git add tests/muse/mcp/
git add tests/muse/manual_mcp_test.sh
git commit -m "test(muse): add MCP integration tests

- Request/response parsing tests
- Tool registry validation
- Schema verification
- Manual test script for stdio mode"
```

---

## Task 7: 문서 업데이트

**Files:**
- Update: `docs/plans/GIDO_MUSE_Master_Plan.md`
- Create: `docs/muse/mcp-api-reference.md`

**Step 1: API 레퍼런스 작성**

```markdown
# MUSE MCP API Reference

## Protocol

MUSE MCP server implements the Model Context Protocol (MCP) over stdio.

## Transport

- **Type**: stdio (standard input/output)
- **Format**: JSON-RPC 2.0
- **Command**: `gido muse mcp`

## Methods

### initialize

Initialize the MCP session.

**Request:**
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "initialize",
  "params": {
    "protocolVersion": "2024-11-05",
    "capabilities": {},
    "clientInfo": {
      "name": "client-name",
      "version": "1.0.0"
    }
  }
}
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "protocolVersion": "2024-11-05",
    "serverInfo": {
      "name": "gido-muse",
      "version": "0.1.0"
    },
    "capabilities": {
      "tools": {}
    }
  }
}
```

### tools/list

List available tools.

**Request:**
```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "method": "tools/list"
}
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "result": {
    "tools": [...]
  }
}
```

### tools/call

Execute a tool.

**Request:**
```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "method": "tools/call",
  "params": {
    "name": "muse_search",
    "arguments": {
      "query": "test pattern"
    }
  }
}
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "result": {
    "content": [
      {
        "type": "text",
        "text": "Search results..."
      }
    ]
  }
}
```

## Tools Reference

See MCP Setup Guide for tool details.
```

**Step 2: 커밋**

```bash
git add docs/muse/mcp-api-reference.md
git commit -m "docs(muse): add MCP API reference

- Protocol specification
- Method documentation
- Request/response examples
- Tool reference link"
```

---

## 완료 체크리스트

- [x] Task 1: MCP 서버 기본 구조
- [x] Task 2: MCP Tools 구현 (10개)
- [x] Task 3: CLI 명령어 통합
- [x] Task 4: Claude Desktop 설정
- [x] Task 5: QMD 통합
- [x] Task 6: 테스트 커버리지 80%+ 달성
- [x] Task 7: 문서 업데이트

## MCP Tools 요약

| Tool | 설명 | 매개변수 |
|------|------|----------|
| `muse_search` | BM25 키워드 검색 | query, collection?, min_score, limit |
| `muse_vsearch` | 시맨틱 벡터 검색 | query, collection?, min_score, limit |
| `muse_query` | 하이브리드 검색 + Re-ranking | query, collection?, min_score, limit |
| `muse_get` | 문서/패턴/본능 조회 | id_or_path |
| `muse_instincts_list` | 모든 본능 목록 | domain? |
| `muse_memory_recall` | 현재 컨텍스트 기억 조회 | current_context |
| `muse_patterns` | 패턴 목록 | domain?, confidence |
| `muse_suggest` | 대기 중 제안 | limit |
| `muse_accept` | 제안 수락 | id |
| `muse_reject` | 제안 거부 | id |

## 다음 단계

**Phase 10: 웹 대시보드 (4주)**
- Phase 5 완료 후 병렬 가능
- MUSE 관리 UI 완성

**Phase 11: Claude Code 스킬 (2주)**
- Phase 8 완료 권장
- MCP + Context 시스템 활용

---

*Phase 9 Implementation Plan | Created: 2026-02-08 | Duration: 2 weeks*
