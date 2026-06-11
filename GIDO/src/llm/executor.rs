//! LLM Executor Engine
//!
//! 핵심 실행 엔진으로 명령어 로딩, 컨텍스트 빌드, LLM 호출을 담당

use serde::{Deserialize, Serialize};
use std::path::{Component, PathBuf};

use super::command_loader::{CommandDefinition, CommandLoader};
use super::context_builder::{ContextBuilder, SpecContext};
use super::router::{infer_category, DelegationCategory};
use super::LlmClient;

use crate::compliance::pii_filter;

/// 실행 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecuteRequest {
    /// 명령어 이름 (plan, implement, review 등)
    pub command: String,
    /// 스펙 ID
    pub spec_id: String,
    /// 추가 사용자 입력 (선택)
    pub input: Option<String>,
    /// LLM 제공자 (auto, glm, anthropic, openai, gemini, custom)
    pub provider: Option<String>,
    /// Delegation category (auto-inferred if None)
    #[serde(default)]
    pub category: Option<DelegationCategory>,
}

/// 실행 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecuteResult {
    /// 성공 여부
    pub success: bool,
    /// LLM 응답
    pub response: String,
    /// 생성된 파일 목록
    pub files: Vec<FileEvent>,
    /// 오류 메시지
    pub error: Option<String>,
    /// 사용된 제공자
    pub provider: String,
}

/// 파일 생성/수정 이벤트
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEvent {
    /// 액션 (create, update)
    pub action: String,
    /// 파일 경로
    pub path: String,
    /// 파일 내용
    pub content: String,
}

/// SSE 이벤트 타입
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", content = "data")]
pub enum SseEvent {
    /// 상태 업데이트
    #[serde(rename = "status")]
    Status(String),
    /// LLM 응답 청크
    #[serde(rename = "chunk")]
    Chunk(String),
    /// 파일 생성 이벤트
    #[serde(rename = "file")]
    File(FileEvent),
    /// 오류
    #[serde(rename = "error")]
    Error(String),
    /// 완료
    #[serde(rename = "done")]
    Done(String),
}

impl SseEvent {
    /// SSE 형식 문자열로 변환
    pub fn to_sse_string(&self) -> String {
        match self {
            SseEvent::Status(s) => format!("event: status\ndata: {}\n\n", s),
            SseEvent::Chunk(s) => format!("event: chunk\ndata: {}\n\n", s),
            SseEvent::File(f) => {
                let data = serde_json::to_string(f).unwrap_or_default();
                format!("event: file\ndata: {}\n\n", data)
            }
            SseEvent::Error(s) => format!("event: error\ndata: {}\n\n", s),
            SseEvent::Done(s) => format!("event: done\ndata: {}\n\n", s),
        }
    }
}

/// LLM 실행 엔진
pub struct LlmExecutor {
    /// 명령어 로더
    command_loader: CommandLoader,
    /// 컨텍스트 빌더
    context_builder: ContextBuilder,
    /// 프로젝트 루트 경로 (향후 사용 예정)
    #[allow(dead_code)]
    project_root: PathBuf,
    /// Optional router for local-cloud LLM routing with caching
    router: Option<super::router::LlmRouter>,
}

impl Default for LlmExecutor {
    fn default() -> Self {
        let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self::new(root)
    }
}

impl LlmExecutor {
    /// 새 LlmExecutor 생성
    pub fn new<P: Into<PathBuf>>(project_root: P) -> Self {
        let root = project_root.into();
        let router = super::router::LlmRouter::from_env().ok();
        Self {
            command_loader: CommandLoader::new(
                crate::gido_paths::modules_dir().join("main/gido/commands"),
            ),
            context_builder: ContextBuilder::new(crate::gido_paths::specs_dir()),
            project_root: root,
            router,
        }
    }

    /// 명령어 실행 (동기)
    pub fn execute(&self, request: &ExecuteRequest) -> ExecuteResult {
        // 1. 명령어 로드
        let command = match self.command_loader.load(&request.command) {
            Ok(cmd) => cmd,
            Err(e) => {
                return ExecuteResult {
                    success: false,
                    response: String::new(),
                    files: vec![],
                    error: Some(format!("Failed to load command: {}", e)),
                    provider: "none".to_string(),
                }
            }
        };

        // 2. 스펙 컨텍스트 빌드
        let context = match self.context_builder.build(&request.spec_id) {
            Ok(ctx) => ctx,
            Err(e) => {
                return ExecuteResult {
                    success: false,
                    response: String::new(),
                    files: vec![],
                    error: Some(format!("Failed to build context: {}", e)),
                    provider: "none".to_string(),
                }
            }
        };

        // 3. 프롬프트 조합
        let prompt = self.build_prompt(&command, &context, request.input.as_deref());

        // 3.5. PII 필터 체크 (K-LAW 준수)
        let pii_result = pii_filter::check_pii(&prompt);
        if pii_result.has_pii {
            // 절대 금지 PII (ABSOLUTE)
            if pii_result.detected_items.iter().any(|p| {
                matches!(
                    p.pii_type,
                    pii_filter::PiiType::ResidentId
                        | pii_filter::PiiType::PassportNumber
                        | pii_filter::PiiType::DriverLicense
                        | pii_filter::PiiType::ForeignerId
                        | pii_filter::PiiType::BankAccount
                        | pii_filter::PiiType::CreditCard
                        | pii_filter::PiiType::CardCvv
                        | pii_filter::PiiType::Password
                        | pii_filter::PiiType::Otp
                )
            }) {
                return ExecuteResult {
                    success: false,
                    response: String::new(),
                    files: vec![],
                    error: Some(format!(
                        "🚨 K-LAW 위반: 절대 AI에 입력하면 안 되는 정보가 감지되었습니다.\n감지된 항목: {}\n\n주민번호, 계좌번호, 카드번호, 비밀번호 등은 절대 AI에 입력하지 마세요.",
                        pii_result.detected_items
                            .iter()
                            .map(|p| p.pii_type.beginner_explanation())
                            .collect::<Vec<_>>()
                            .join(", ")
                    )),
                    provider: "blocked".to_string(),
                };
            }
            // 경고 PII (CRITICAL/HIGH)
            if pii_result.detected_items.iter().any(|p| {
                matches!(
                    p.pii_type,
                    pii_filter::PiiType::MedicalInfo
                        | pii_filter::PiiType::HealthCheckup
                        | pii_filter::PiiType::FinancialData
                        | pii_filter::PiiType::SalaryInfo
                        | pii_filter::PiiType::HrInfo
                        | pii_filter::PiiType::TradeSecret
                )
            }) {
                return ExecuteResult {
                    success: false,
                    response: String::new(),
                    files: vec![],
                    error: Some(format!(
                        "⚠️ K-LAW 경고: 민감정보가 감지되었습니다.\n감지된 항목: {}\n\n가능하면 익명화 후 사용하세요.",
                        pii_result.detected_items
                            .iter()
                            .map(|p| p.pii_type.beginner_explanation())
                            .collect::<Vec<_>>()
                            .join(", ")
                    )),
                    provider: "blocked".to_string(),
                };
            }
        }

        // 4. LLM 호출 (router with category routing, fallback to LlmClient)
        let (response, provider) = if let Some(ref router) = self.router {
            let category = request
                .category
                .unwrap_or_else(|| infer_category(&request.command, prompt.len()));
            let provider = router.cloud_provider().to_string();
            match router.send_message_category(&prompt, category) {
                Ok(resp) => (resp, provider),
                Err(e) => {
                    return ExecuteResult {
                        success: false,
                        response: String::new(),
                        files: vec![],
                        error: Some(e.to_string()),
                        provider,
                    }
                }
            }
        } else {
            let client = match LlmClient::from_env() {
                Ok(c) => c,
                Err(e) => {
                    return ExecuteResult {
                        success: false,
                        response: String::new(),
                        files: vec![],
                        error: Some(e.to_string()),
                        provider: "none".to_string(),
                    }
                }
            };
            let provider = client.provider().to_string();
            match client.send_message(&prompt) {
                Ok(resp) => (resp, provider),
                Err(e) => {
                    return ExecuteResult {
                        success: false,
                        response: String::new(),
                        files: vec![],
                        error: Some(e.to_string()),
                        provider,
                    }
                }
            }
        };

        // 파일 이벤트 파싱
        let files = self.extract_files(&response);

        ExecuteResult {
            success: true,
            response,
            files,
            error: None,
            provider,
        }
    }

    /// SSE 이벤트 생성기 (동기 버전)
    pub fn execute_with_events(&self, request: &ExecuteRequest) -> Vec<SseEvent> {
        let mut events = Vec::new();

        // 상태: 명령어 로딩
        events.push(SseEvent::Status("loading_command".to_string()));

        let command = match self.command_loader.load(&request.command) {
            Ok(cmd) => cmd,
            Err(e) => {
                events.push(SseEvent::Error(format!("Failed to load command: {}", e)));
                events.push(SseEvent::Done("error".to_string()));
                return events;
            }
        };

        // 상태: 컨텍스트 빌딩
        events.push(SseEvent::Status("building_context".to_string()));

        let context = match self.context_builder.build(&request.spec_id) {
            Ok(ctx) => ctx,
            Err(e) => {
                events.push(SseEvent::Error(format!("Failed to build context: {}", e)));
                events.push(SseEvent::Done("error".to_string()));
                return events;
            }
        };

        // 상태: LLM 호출
        events.push(SseEvent::Status("calling_llm".to_string()));

        let prompt = self.build_prompt(&command, &context, request.input.as_deref());

        // PII 필터 체크 (K-LAW 준수)
        let pii_result = pii_filter::check_pii(&prompt);
        if pii_result.has_pii {
            // 절대 금지 PII (ABSOLUTE)
            if pii_result.detected_items.iter().any(|p| {
                matches!(
                    p.pii_type,
                    pii_filter::PiiType::ResidentId
                        | pii_filter::PiiType::PassportNumber
                        | pii_filter::PiiType::DriverLicense
                        | pii_filter::PiiType::ForeignerId
                        | pii_filter::PiiType::BankAccount
                        | pii_filter::PiiType::CreditCard
                        | pii_filter::PiiType::CardCvv
                        | pii_filter::PiiType::Password
                        | pii_filter::PiiType::Otp
                )
            }) {
                events.push(SseEvent::Error(format!(
                    "🚨 K-LAW 위반: 절대 AI에 입력하면 안 되는 정보가 감지됨 - {}",
                    pii_result
                        .detected_items
                        .iter()
                        .map(|p| p.pii_type.beginner_explanation())
                        .collect::<Vec<_>>()
                        .join(", ")
                )));
                events.push(SseEvent::Done("blocked".to_string()));
                return events;
            }
            // 경고 PII (CRITICAL/HIGH)
            if pii_result.detected_items.iter().any(|p| {
                matches!(
                    p.pii_type,
                    pii_filter::PiiType::MedicalInfo
                        | pii_filter::PiiType::HealthCheckup
                        | pii_filter::PiiType::FinancialData
                        | pii_filter::PiiType::SalaryInfo
                        | pii_filter::PiiType::HrInfo
                        | pii_filter::PiiType::TradeSecret
                )
            }) {
                events.push(SseEvent::Error(format!(
                    "⚠️ K-LAW 경고: 민감정보가 감지됨 - {}",
                    pii_result
                        .detected_items
                        .iter()
                        .map(|p| p.pii_type.beginner_explanation())
                        .collect::<Vec<_>>()
                        .join(", ")
                )));
                events.push(SseEvent::Done("blocked".to_string()));
                return events;
            }
        }

        let client = match LlmClient::from_env() {
            Ok(c) => c,
            Err(e) => {
                events.push(SseEvent::Error(e.to_string()));
                events.push(SseEvent::Done("error".to_string()));
                return events;
            }
        };

        // Use category-based routing for SSE path too
        let category = request
            .category
            .unwrap_or_else(|| infer_category(&request.command, prompt.len()));

        let send_result = if let Some(ref router) = self.router {
            router.send_message_category(&prompt, category)
        } else {
            client.send_message(&prompt)
        };

        match send_result {
            Ok(response) => {
                // 응답을 청크로 분할 (실제 스트리밍은 아님)
                for chunk in response.split("\n\n") {
                    if !chunk.is_empty() {
                        events.push(SseEvent::Chunk(chunk.to_string()));
                    }
                }

                // 파일 이벤트
                for file in self.extract_files(&response) {
                    events.push(SseEvent::File(file));
                }

                events.push(SseEvent::Done("success".to_string()));
            }
            Err(e) => {
                events.push(SseEvent::Error(e.to_string()));
                events.push(SseEvent::Done("error".to_string()));
            }
        }

        events
    }

    /// 프롬프트 조합
    fn build_prompt(
        &self,
        command: &CommandDefinition,
        context: &SpecContext,
        user_input: Option<&str>,
    ) -> String {
        let mut prompt = String::new();

        // 시스템 컨텍스트
        prompt.push_str("# GIDO Command Execution\n\n");
        prompt.push_str(&format!("## Command: {}\n\n", command.name));
        prompt.push_str(&command.content);
        prompt.push_str("\n\n---\n\n");

        // 스펙 컨텍스트
        prompt.push_str("# Spec Context\n\n");
        prompt.push_str(&context.to_prompt());

        // 사용자 입력
        if let Some(input) = user_input {
            prompt.push_str("\n\n---\n\n");
            prompt.push_str("# User Input\n\n");
            prompt.push_str(input);
        }

        prompt
    }

    /// 응답에서 파일 이벤트 추출
    fn extract_files(&self, response: &str) -> Vec<FileEvent> {
        let mut files = Vec::new();

        // ```file:path/to/file.md 또는 ```file:update:path/to/file.md 형식 파싱
        let mut in_file_block = false;
        let mut current_action = "create".to_string();
        let mut current_path = String::new();
        let mut current_content = String::new();

        for line in response.lines() {
            if let Some(stripped) = line.strip_prefix("```file:") {
                if let Some((action, path)) = parse_file_block_header(stripped) {
                    in_file_block = true;
                    current_action = action;
                    current_path = path;
                    current_content.clear();
                }
            } else if in_file_block && line.starts_with("```") {
                files.push(FileEvent {
                    action: current_action.clone(),
                    path: current_path.clone(),
                    content: current_content.clone(),
                });
                in_file_block = false;
            } else if in_file_block {
                if !current_content.is_empty() {
                    current_content.push('\n');
                }
                current_content.push_str(line);
            }
        }

        files
    }

    /// 사용 가능한 명령어 목록
    pub fn list_commands(&self) -> Vec<super::command_loader::CommandInfo> {
        self.command_loader.list_commands()
    }

    /// 사용 가능한 스펙 목록
    pub fn list_specs(&self) -> Vec<String> {
        self.context_builder.list_specs()
    }
}

fn parse_file_block_header(header: &str) -> Option<(String, String)> {
    let header = header.trim();
    if header.is_empty() {
        return None;
    }

    for action in ["create", "update"] {
        if let Some(path) = header.strip_prefix(&format!("{action}:")) {
            let path = path.trim();
            let path = normalize_file_event_path(path)?;
            return Some((action.to_string(), path));
        }
    }

    Some(("create".to_string(), normalize_file_event_path(header)?))
}

fn normalize_file_event_path(path: &str) -> Option<String> {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed.contains('\\') {
        return None;
    }

    let relative = PathBuf::from(trimmed);
    let mut has_normal_component = false;
    let safe = relative.components().all(|component| match component {
        Component::Normal(_) => {
            has_normal_component = true;
            true
        }
        Component::CurDir => true,
        _ => false,
    });

    if !safe || !has_normal_component {
        return None;
    }

    let parts: Vec<String> = relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy().to_string()),
            _ => None,
        })
        .collect();

    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sse_event_formatting() {
        let event = SseEvent::Status("loading".to_string());
        let sse = event.to_sse_string();
        assert!(sse.contains("event: status"));
        assert!(sse.contains("data: loading"));
    }

    #[test]
    fn test_file_event_formatting() {
        let event = SseEvent::File(FileEvent {
            action: "create".to_string(),
            path: "test.md".to_string(),
            content: "# Test".to_string(),
        });
        let sse = event.to_sse_string();
        assert!(sse.contains("event: file"));
        assert!(sse.contains("test.md"));
    }

    #[test]
    fn extract_files_parses_create_blocks() {
        let executor = LlmExecutor::default();
        let files = executor.extract_files(
            r#"Here is a file:

```file:src/example.rs
fn main() {}
```
"#,
        );

        assert_eq!(files.len(), 1);
        assert_eq!(files[0].action, "create");
        assert_eq!(files[0].path, "src/example.rs");
        assert_eq!(files[0].content, "fn main() {}");
    }

    #[test]
    fn extract_files_parses_update_blocks() {
        let executor = LlmExecutor::default();
        let files = executor.extract_files(
            r#"```file:update:src/lib.rs
pub fn answer() -> u8 {
    42
}
```"#,
        );

        assert_eq!(files.len(), 1);
        assert_eq!(files[0].action, "update");
        assert_eq!(files[0].path, "src/lib.rs");
        assert!(files[0].content.contains("42"));
    }

    #[test]
    fn parse_file_block_header_rejects_empty_paths() {
        assert!(parse_file_block_header("").is_none());
        assert!(parse_file_block_header("update:  ").is_none());
    }

    #[test]
    fn parse_file_block_header_rejects_escape_paths() {
        assert!(parse_file_block_header("../secret.md").is_none());
        assert!(parse_file_block_header("update:/tmp/secret.md").is_none());
        assert!(parse_file_block_header(r"create:src\secret.md").is_none());
    }

    #[test]
    fn parse_file_block_header_normalizes_safe_paths() {
        assert_eq!(
            parse_file_block_header("update: ./src//lib.rs"),
            Some(("update".to_string(), "src/lib.rs".to_string()))
        );
    }
}
