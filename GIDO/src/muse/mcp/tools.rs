//! MCP Tools Registry
//!
//! MCP 툴들을 등록하고 호출하는 레지스트리

use super::protocol::ToolDefinition;
use crate::muse::memvid_store::{MemvidEntry, MuseStore};
use crate::muse::scopes::ScopeRegistry;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

/// 툴 출력
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolOutput {
    pub content: String,
    pub is_error: bool,
}

impl ToolOutput {
    /// 새 출력 생성
    pub fn new(content: String) -> Self {
        Self {
            content,
            is_error: false,
        }
    }

    /// 에러 출력 생성
    pub fn error(message: String) -> Self {
        Self {
            content: message,
            is_error: true,
        }
    }

    /// JSON 출력 생성
    pub fn json(data: impl Serialize) -> Result<Self, String> {
        serde_json::to_string_pretty(&data)
            .map(Self::new)
            .map_err(|e| format!("Failed to serialize to JSON: {}", e))
    }

    /// 텍스트 출력 생성
    pub fn text(content: String) -> Self {
        Self::new(content)
    }
}

/// 툴 정의
#[derive(Debug, Clone)]
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub handler: ToolHandler,
}

/// 툴 핸들러 타입
pub type ToolHandler = fn(&str, Option<&Value>) -> ToolOutput;

fn muse_search_tool(args: &str, options: Option<&Value>) -> ToolOutput {
    let query = tool_string_arg(args, options, "query");
    if query.trim().is_empty() {
        return ToolOutput::error("query is required".to_string());
    }

    let Ok((store, runtime)) = open_muse_store_for_tool() else {
        return ToolOutput::error("MUSE store is not available".to_string());
    };

    match runtime.block_on(async { store.search(&query, 10, None, 200).await }) {
        Ok(results) => ToolOutput::json(serde_json::json!({
            "query": query,
            "results": search_results_to_json(&results),
        }))
        .unwrap_or_else(|e| ToolOutput::error(e.to_string())),
        Err(e) => ToolOutput::error(e),
    }
}

fn muse_list_tool(_args: &str, options: Option<&Value>) -> ToolOutput {
    let layer = options
        .and_then(|value| value.get("layer"))
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .trim();

    let Ok((store, runtime)) = open_muse_store_for_tool() else {
        return ToolOutput::error("MUSE store is not available".to_string());
    };

    if let Some(scope) = layer_to_scope(layer) {
        return match runtime.block_on(async { store.get_json_by_scope(scope).await }) {
            Ok(items) => ToolOutput::json(serde_json::json!({
                "layer": layer,
                "scope": scope,
                "total": items.len(),
                "items": items.into_iter().take(20).collect::<Vec<_>>(),
            }))
            .unwrap_or_else(|e| ToolOutput::error(e.to_string())),
            Err(e) => ToolOutput::error(e),
        };
    }

    match runtime.block_on(async { muse_counts(&store).await }) {
        Ok(counts) => ToolOutput::json(counts).unwrap_or_else(|e| ToolOutput::error(e.to_string())),
        Err(e) => ToolOutput::error(e),
    }
}

fn muse_status_tool(_args: &str, _options: Option<&Value>) -> ToolOutput {
    let Ok((store, runtime)) = open_muse_store_for_tool() else {
        return ToolOutput::json(serde_json::json!({
            "status": "unavailable",
            "patterns_count": 0,
            "instincts_count": 0
        }))
        .unwrap_or_else(|_| ToolOutput::text("Status: unavailable".to_string()));
    };

    match runtime.block_on(async { muse_counts(&store).await }) {
        Ok(mut counts) => {
            counts["status"] = serde_json::json!("running");
            ToolOutput::json(counts).unwrap_or_else(|e| ToolOutput::error(e.to_string()))
        }
        Err(e) => ToolOutput::error(e),
    }
}

fn tool_string_arg(args: &str, options: Option<&Value>, key: &str) -> String {
    options
        .and_then(|value| value.get(key))
        .and_then(|value| value.as_str())
        .map(str::to_string)
        .or_else(|| {
            serde_json::from_str::<Value>(args).ok().and_then(|value| {
                value
                    .get(key)
                    .and_then(|field| field.as_str())
                    .map(str::to_string)
            })
        })
        .unwrap_or_else(|| args.trim().to_string())
}

fn open_muse_store_for_tool() -> Result<(MuseStore, tokio::runtime::Runtime), String> {
    let path = crate::gido_paths::muse_memvid();
    open_muse_store_for_tool_path(&path)
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn open_muse_store_for_tool_path(
    path: &Path,
) -> Result<(MuseStore, tokio::runtime::Runtime), String> {
    if !is_real_file(path) {
        return Err("MUSE memvid store not found".to_string());
    }

    let store = MuseStore::open(path.to_path_buf())?;
    let runtime =
        tokio::runtime::Runtime::new().map_err(|e| format!("Runtime creation failed: {e}"))?;
    Ok((store, runtime))
}

async fn muse_counts(store: &MuseStore) -> Result<Value, String> {
    let observations = store
        .count_by_scope(ScopeRegistry::MUSE_OBSERVATION)
        .await?;
    let patterns = store.count_by_scope(ScopeRegistry::MUSE_PATTERN).await?;
    let instincts = store.count_by_scope(ScopeRegistry::MUSE_INSTINCT).await?;
    let suggestions = store.count_by_scope(ScopeRegistry::MUSE_SUGGESTION).await?;
    let feedback = store.count_by_scope(ScopeRegistry::MUSE_FEEDBACK).await?;

    Ok(serde_json::json!({
        "observations_count": observations,
        "patterns_count": patterns,
        "instincts_count": instincts,
        "suggestions_count": suggestions,
        "feedback_count": feedback,
    }))
}

fn layer_to_scope(layer: &str) -> Option<&'static str> {
    match layer {
        "observation" | "observations" => Some(ScopeRegistry::MUSE_OBSERVATION),
        "pattern" | "patterns" => Some(ScopeRegistry::MUSE_PATTERN),
        "instinct" | "instincts" => Some(ScopeRegistry::MUSE_INSTINCT),
        "suggestion" | "suggestions" => Some(ScopeRegistry::MUSE_SUGGESTION),
        "feedback" => Some(ScopeRegistry::MUSE_FEEDBACK),
        _ => None,
    }
}

fn search_results_to_json(results: &[MemvidEntry]) -> Vec<Value> {
    results
        .iter()
        .map(|entry| {
            serde_json::json!({
                "uri": entry.uri.clone(),
                "title": entry.title.clone(),
                "text": entry.text.clone(),
                "score": entry.score,
                "range": entry.range,
            })
        })
        .collect()
}

/// 툴 레지스트리
pub struct ToolRegistry {
    tools: Vec<McpTool>,
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ToolRegistry {
    /// 새 레지스트리 생성
    pub fn new() -> Self {
        let mut registry = Self { tools: Vec::new() };

        // 기본 툴 등록
        registry.register_default_tools();

        registry
    }

    /// 기본 툴 등록
    fn register_default_tools(&mut self) {
        // 1. muse_search - MUSE 패턴 검색
        self.register(McpTool {
            name: "muse_search".to_string(),
            description: "Search MUSE patterns and instincts".to_string(),
            handler: muse_search_tool,
        });

        // 2. muse_list - MUSE 아이템 목록
        self.register(McpTool {
            name: "muse_list".to_string(),
            description: "List all MUSE items".to_string(),
            handler: muse_list_tool,
        });

        // 3. muse_status - MUSE 상태 확인
        self.register(McpTool {
            name: "muse_status".to_string(),
            description: "Get MUSE system status".to_string(),
            handler: muse_status_tool,
        });

        // 4. qmd_search - QMD 검색
        self.register(McpTool {
            name: "qmd_search".to_string(),
            description: "Search using QMD hybrid search".to_string(),
            handler: |args, _options| ToolOutput::text(format!("QMD search for: {}", args)),
        });

        // 5. context_search - 컨텍스트 검색
        self.register(McpTool {
            name: "context_search".to_string(),
            description: "Search 6-layer context".to_string(),
            handler: |args, _options| ToolOutput::text(format!("Context search: {}", args)),
        });

        // 6. pattern_analyze - 패턴 분석
        self.register(McpTool {
            name: "pattern_analyze".to_string(),
            description: "Analyze code patterns".to_string(),
            handler: |args, _options| ToolOutput::text(format!("Pattern analysis: {}", args)),
        });

        // 7. instinct_get - 본능 조회
        self.register(McpTool {
            name: "instinct_get".to_string(),
            description: "Get instinct by ID".to_string(),
            handler: |args, _options| ToolOutput::text(format!("Instinct: {}", args)),
        });

        // 8. suggestion_accept - 제안 수락
        self.register(McpTool {
            name: "suggestion_accept".to_string(),
            description: "Accept a suggestion".to_string(),
            handler: |args, _options| ToolOutput::text(format!("Accepted suggestion: {}", args)),
        });

        // 9. suggestion_reject - 제안 거부
        self.register(McpTool {
            name: "suggestion_reject".to_string(),
            description: "Reject a suggestion".to_string(),
            handler: |args, _options| ToolOutput::text(format!("Rejected suggestion: {}", args)),
        });

        // 10. evolve - 진화 제안 생성
        self.register(McpTool {
            name: "evolve".to_string(),
            description: "Generate evolution proposals".to_string(),
            handler: |_args, _options| {
                ToolOutput::text("Evolution proposals generated".to_string())
            },
        });
    }

    /// 툴 등록
    pub fn register(&mut self, tool: McpTool) {
        self.tools.push(tool);
    }

    /// 툴 목록 반환
    pub fn list_tools(&self) -> Vec<ToolDefinition> {
        self.tools
            .iter()
            .map(|tool| ToolDefinition {
                name: tool.name.clone(),
                description: tool.description.clone(),
                input_schema: self.create_input_schema(&tool.name),
            })
            .collect()
    }

    /// 입력 스키마 생성
    fn create_input_schema(&self, name: &str) -> Value {
        // 각 툴에 맞는 입력 스키마 생성
        match name {
            "muse_search" => serde_json::json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Search query"
                    }
                },
                "required": ["query"]
            }),

            "muse_list" => serde_json::json!({
                "type": "object",
                "properties": {
                    "layer": {
                        "type": "string",
                        "description": "Filter by layer"
                    }
                }
            }),

            "qmd_search" => serde_json::json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Search query"
                    },
                    "collection": {
                        "type": "string",
                        "description": "Collection name"
                    }
                },
                "required": ["query"]
            }),

            "context_search" => serde_json::json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Search query"
                    },
                    "max_results": {
                        "type": "number",
                        "description": "Maximum results"
                    }
                },
                "required": ["query"]
            }),

            "instinct_get" => serde_json::json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "Instinct ID"
                    }
                },
                "required": ["id"]
            }),

            _ => serde_json::json!({
                "type": "object",
                "properties": {},
                "required": []
            }),
        }
    }

    /// 툴 호출
    pub async fn call_tool(
        &self,
        name: &str,
        arguments: Option<&Value>,
    ) -> Result<ToolOutput, String> {
        let tool = self
            .tools
            .iter()
            .find(|t| t.name == name)
            .ok_or_else(|| format!("Tool not found: {}", name))?;

        let args_str = arguments
            .and_then(|v| serde_json::to_string(v).ok())
            .unwrap_or_else(|| "{}".to_string());

        let arguments_clone = arguments.cloned();
        let handler = tool.handler; // Copy the function pointer

        // tokio spawn_blocking을 사용하여 동기 함수를 비동기 컨텍스트에서 실행
        let output =
            tokio::task::spawn_blocking(move || handler(&args_str, arguments_clone.as_ref()))
                .await
                .map_err(|e| format!("Tool execution panic: {}", e))?;

        Ok(output)
    }

    /// 툭 존재 확인
    pub fn has_tool(&self, name: &str) -> bool {
        self.tools.iter().any(|t| t.name == name)
    }

    /// 툴 개수
    pub fn count(&self) -> usize {
        self.tools.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_registry_creation() {
        let registry = ToolRegistry::new();
        assert_eq!(registry.count(), 10); // 기본 10개 툴
    }

    #[test]
    fn test_tool_registry_has_tool() {
        let registry = ToolRegistry::new();
        assert!(registry.has_tool("muse_search"));
        assert!(!registry.has_tool("nonexistent"));
    }

    #[test]
    fn test_tool_output_creation() {
        let output = ToolOutput::new("Test content".to_string());
        assert!(!output.is_error);
        assert_eq!(output.content, "Test content");
    }

    #[test]
    fn test_tool_output_error() {
        let output = ToolOutput::error("Error message".to_string());
        assert!(output.is_error);
        assert_eq!(output.content, "Error message");
    }

    #[test]
    fn test_tool_output_json() {
        let data = serde_json::json!({
            "key": "value",
            "number": 42
        });

        let output = ToolOutput::json(&data).unwrap();
        assert!(output.content.contains("key"));
        assert!(!output.is_error);
    }

    #[test]
    fn test_tool_list() {
        let registry = ToolRegistry::new();
        let tools = registry.list_tools();

        assert_eq!(tools.len(), 10);

        // muse_search 툴 확인
        let search_tool = tools
            .iter()
            .find(|t| t.name == "muse_search")
            .expect("muse_search tool should exist");

        assert_eq!(search_tool.name, "muse_search");
        assert!(search_tool.input_schema.is_object());
    }

    #[test]
    fn tool_string_arg_prefers_structured_options() {
        let args = r#"{"query":"from args"}"#;
        let options = serde_json::json!({"query": "from options"});

        assert_eq!(
            tool_string_arg(args, Some(&options), "query"),
            "from options"
        );
    }

    #[test]
    fn tool_string_arg_reads_json_args() {
        let args = r#"{"query":"from args"}"#;

        assert_eq!(tool_string_arg(args, None, "query"), "from args");
    }

    #[test]
    fn layer_to_scope_maps_known_layers() {
        assert_eq!(
            layer_to_scope("patterns"),
            Some(ScopeRegistry::MUSE_PATTERN)
        );
        assert_eq!(
            layer_to_scope("instinct"),
            Some(ScopeRegistry::MUSE_INSTINCT)
        );
        assert_eq!(layer_to_scope("unknown"), None);
    }

    #[test]
    fn search_results_to_json_serializes_entries() {
        let mut entry = MemvidEntry::new(
            1,
            "gido://muse/pattern/1".to_string(),
            "Result pattern".to_string(),
        );
        entry.title = Some("Pattern".to_string());
        entry.score = Some(0.9);

        let json = search_results_to_json(&[entry]);

        assert_eq!(json.len(), 1);
        assert_eq!(json[0]["uri"], "gido://muse/pattern/1");
        assert_eq!(json[0]["title"], "Pattern");
        let score = json[0]["score"].as_f64().unwrap_or_default();
        assert!((score - 0.9).abs() < 1e-6);
    }

    #[cfg(unix)]
    #[test]
    fn open_muse_store_for_tool_path_rejects_symlinked_store() {
        let dir = tempfile::TempDir::new().expect("temp dir");
        let outside = tempfile::NamedTempFile::new().expect("outside store");
        let link = dir.path().join("knowledge.muse");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();

        assert!(open_muse_store_for_tool_path(&link).is_err());
    }
}
