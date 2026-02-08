//! GIDO Assistant 모듈
//!
//! 비개발자(PM/기획자/리뷰어)를 위한 자연어 인터페이스

pub mod intent;
pub mod tools;
pub mod context;
pub mod commands_adapter;
pub mod hada;

pub use intent::{Intent, IntentClassifier};
pub use tools::{ToolExecutor, ToolResult};
pub use context::{ConversationContext, Message, MessageRole};
pub use commands_adapter::*;
pub use hada::*;

use serde::{Deserialize, Serialize};

/// Assistant 응답
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantResponse {
    /// 응답 메시지
    pub message: String,
    /// 감지된 의도
    pub intent: Option<String>,
    /// 실행된 도구
    pub tool_used: Option<String>,
    /// 추가 데이터 (JSON)
    pub data: Option<serde_json::Value>,
}

/// Assistant 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantRequest {
    /// 세션 ID
    pub session_id: String,
    /// 스펙 ID
    pub spec_id: String,
    /// 사용자 메시지
    pub message: String,
}

/// GIDO Assistant 엔진
pub struct GidoAssistant {
    intent_classifier: IntentClassifier,
    tool_executor: ToolExecutor,
}

impl GidoAssistant {
    /// 새 Assistant 생성
    pub fn new() -> Self {
        Self {
            intent_classifier: IntentClassifier::new(),
            tool_executor: ToolExecutor::new(),
        }
    }

    /// 의도 분류 (공개 메서드)
    pub fn classify_intent(&self, message: &str, context: &ConversationContext) -> Intent {
        self.intent_classifier.classify(message, context)
    }

    /// 메시지 처리
    pub fn process(
        &self,
        request: &AssistantRequest,
        context: &mut ConversationContext,
    ) -> AssistantResponse {
        // 1. 사용자 메시지 저장
        context.add_message(Message {
            role: MessageRole::User,
            content: request.message.clone(),
            timestamp: chrono::Utc::now(),
        });

        // 현재 메시지 저장 (도구 실행에서 사용)
        context.set_current_message(&request.message);

        // 2. 의도 분류
        let intent = self.intent_classifier.classify(&request.message, context);

        // 3. 도구 실행
        let tool_result = self.tool_executor.execute(&intent, &request.spec_id, context);

        // 4. 응답 생성
        let response = self.generate_response(&intent, &tool_result, context);

        // 5. 응답 저장
        context.add_message(Message {
            role: MessageRole::Assistant,
            content: response.message.clone(),
            timestamp: chrono::Utc::now(),
        });

        response
    }

    /// 응답 생성
    fn generate_response(
        &self,
        intent: &Intent,
        tool_result: &ToolResult,
        _context: &ConversationContext,
    ) -> AssistantResponse {
        let message = match tool_result {
            ToolResult::Success { output, .. } => output.clone(),
            ToolResult::Error { message } => format!("오류가 발생했습니다: {}", message),
            ToolResult::NoAction => self.generate_chat_response(intent),
        };

        AssistantResponse {
            message,
            intent: Some(format!("{:?}", intent)),
            tool_used: tool_result.tool_name(),
            data: tool_result.data(),
        }
    }

    /// 일반 대화 응답 생성
    fn generate_chat_response(&self, intent: &Intent) -> String {
        match intent {
            Intent::Greeting => "안녕하세요! GIDO Assistant입니다. 스펙에 대해 궁금한 점이 있으시면 물어보세요.".to_string(),
            Intent::Help => r#"다음과 같은 것들을 도와드릴 수 있습니다:

• **스펙 이해하기** - "이 스펙이 뭐야?", "요구사항 설명해줘"
• **검증하기** - "문제 있어?", "스펙 검증해줘"
• **진행 확인** - "구현 얼마나 됐어?", "진행률 알려줘"
• **HADA 분석** - "HADA Think로 분석해줘", "종합 분석해줘"
• **준수 검사** - "AI 기본법 준수 검사해줘"
• **수정 요청** - "OTP 기능 추가해줘", "이 부분 수정해줘"
• **리뷰** - "스펙 승인할게", "리뷰 상태 알려줘"

상단의 퀵 액션 버튼을 사용하시면 더 빠르게 진행할 수 있습니다."#.to_string(),
            Intent::Unknown => "죄송합니다, 이해하지 못했습니다. '도움말'이라고 입력하시면 사용 가능한 기능을 안내해드립니다.".to_string(),
            _ => "처리 중입니다...".to_string(),
        }
    }
}

impl Default for GidoAssistant {
    fn default() -> Self {
        Self::new()
    }
}
