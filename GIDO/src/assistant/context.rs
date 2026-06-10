//! 대화 컨텍스트 관리 모듈
//!
//! 세션별 대화 히스토리 및 상태 관리

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// 메시지 역할
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageRole {
    User,
    Assistant,
    System,
}

/// 대화 메시지
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: MessageRole,
    pub content: String,
    pub timestamp: DateTime<Utc>,
}

/// 도구 실행 결과 (컨텍스트 참조용)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResultRef {
    pub tool: String,
    pub timestamp: DateTime<Utc>,
    pub data: Option<serde_json::Value>,
}

/// 대화 컨텍스트
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationContext {
    /// 세션 ID
    pub session_id: String,
    /// 현재 선택된 스펙 ID
    pub spec_id: String,
    /// 대화 히스토리
    pub messages: Vec<Message>,
    /// 이전 도구 실행 결과 (참조용)
    pub tool_results: Vec<ToolResultRef>,
    /// 생성 시간
    pub created_at: DateTime<Utc>,
    /// 마지막 활동 시간
    pub last_activity: DateTime<Utc>,
    /// 현재 처리 중인 메시지 (도구 실행에 사용)
    #[serde(default)]
    pub last_message: String,
}

impl ConversationContext {
    /// 새 컨텍스트 생성
    pub fn new(session_id: &str, spec_id: &str) -> Self {
        let now = Utc::now();
        Self {
            session_id: session_id.to_string(),
            spec_id: spec_id.to_string(),
            messages: Vec::new(),
            tool_results: Vec::new(),
            created_at: now,
            last_activity: now,
            last_message: String::new(),
        }
    }

    /// 현재 메시지 설정
    pub fn set_current_message(&mut self, message: &str) {
        self.last_message = message.to_string();
    }

    /// 메시지 추가
    pub fn add_message(&mut self, message: Message) {
        self.messages.push(message);
        self.last_activity = Utc::now();
    }

    /// 도구 결과 추가
    pub fn add_tool_result(&mut self, tool: &str, data: Option<serde_json::Value>) {
        self.tool_results.push(ToolResultRef {
            tool: tool.to_string(),
            timestamp: Utc::now(),
            data,
        });
        self.last_activity = Utc::now();
    }

    /// 스펙 변경
    pub fn change_spec(&mut self, spec_id: &str) {
        self.spec_id = spec_id.to_string();
        self.last_activity = Utc::now();
    }

    /// 최근 N개 메시지 가져오기
    pub fn recent_messages(&self, n: usize) -> &[Message] {
        let len = self.messages.len();
        if len <= n {
            &self.messages
        } else {
            &self.messages[len - n..]
        }
    }

    /// 마지막 도구 결과 가져오기
    pub fn last_tool_result(&self) -> Option<&ToolResultRef> {
        self.tool_results.last()
    }

    /// 컨텍스트 초기화 (메시지만)
    pub fn clear_messages(&mut self) {
        self.messages.clear();
        self.tool_results.clear();
        self.last_activity = Utc::now();
    }
}

/// 세션 관리자
type SessionMap = HashMap<String, ConversationContext>;

pub struct SessionManager {
    sessions: Arc<RwLock<SessionMap>>,
    /// 세션 타임아웃 (초)
    timeout_seconds: u64,
}

impl SessionManager {
    /// 새 세션 관리자 생성
    pub fn new(timeout_seconds: u64) -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
            timeout_seconds,
        }
    }

    fn read_sessions(&self) -> RwLockReadGuard<'_, SessionMap> {
        self.sessions
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn write_sessions(&self) -> RwLockWriteGuard<'_, SessionMap> {
        self.sessions
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// 세션 가져오기 또는 생성
    pub fn get_or_create(&self, session_id: &str, spec_id: &str) -> ConversationContext {
        let mut sessions = self.write_sessions();

        if let Some(ctx) = sessions.get(session_id) {
            ctx.clone()
        } else {
            let ctx = ConversationContext::new(session_id, spec_id);
            sessions.insert(session_id.to_string(), ctx.clone());
            ctx
        }
    }

    /// 세션 업데이트
    pub fn update(&self, context: ConversationContext) {
        let mut sessions = self.write_sessions();
        sessions.insert(context.session_id.clone(), context);
    }

    /// 세션 삭제
    pub fn remove(&self, session_id: &str) {
        let mut sessions = self.write_sessions();
        sessions.remove(session_id);
    }

    /// 만료된 세션 정리
    pub fn cleanup_expired(&self) {
        let mut sessions = self.write_sessions();
        let now = Utc::now();
        let timeout = chrono::Duration::seconds(self.timeout_seconds as i64);

        sessions.retain(|_, ctx| now.signed_duration_since(ctx.last_activity) < timeout);
    }

    /// 활성 세션 수
    pub fn active_count(&self) -> usize {
        let sessions = self.read_sessions();
        sessions.len()
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new(3600) // 1시간 기본 타임아웃
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_creation() {
        let ctx = ConversationContext::new("session-1", "auth-spec");
        assert_eq!(ctx.session_id, "session-1");
        assert_eq!(ctx.spec_id, "auth-spec");
        assert!(ctx.messages.is_empty());
    }

    #[test]
    fn test_add_message() {
        let mut ctx = ConversationContext::new("session-1", "auth-spec");
        ctx.add_message(Message {
            role: MessageRole::User,
            content: "안녕".to_string(),
            timestamp: Utc::now(),
        });
        assert_eq!(ctx.messages.len(), 1);
    }

    #[test]
    fn test_session_manager() {
        let manager = SessionManager::new(3600);

        let ctx1 = manager.get_or_create("session-1", "spec-1");
        assert_eq!(ctx1.spec_id, "spec-1");

        let ctx2 = manager.get_or_create("session-1", "spec-2");
        // 이미 존재하므로 원래 spec_id 유지
        assert_eq!(ctx2.spec_id, "spec-1");

        assert_eq!(manager.active_count(), 1);
    }

    #[test]
    fn session_manager_recovers_from_poisoned_lock() {
        let manager = SessionManager::new(3600);
        let sessions = Arc::clone(&manager.sessions);

        let _ = std::thread::spawn(move || {
            let _guard = sessions
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            panic!("poison session lock");
        })
        .join();

        manager.update(ConversationContext::new("session-1", "spec-1"));

        assert_eq!(manager.active_count(), 1);
        assert_eq!(
            manager.get_or_create("session-1", "spec-2").spec_id,
            "spec-1"
        );
    }
}
