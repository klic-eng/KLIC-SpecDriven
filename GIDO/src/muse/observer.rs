//! MUSE Observer
//!
//! Claude Code 호환 이벤트를 관찰하고 수집하는 모듈

use crate::muse::types::Observation;
use chrono::Utc;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Observer는 이벤트를 관찰하고 Observation을 생성
pub struct Observer {
    session_id: Arc<String>,
    context: Arc<RwLock<Vec<(String, String)>>>,
}

impl Observer {
    /// 새 Observer 생성
    pub fn new() -> Self {
        Self {
            session_id: Arc::new(Uuid::new_v4().to_string()),
            context: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// 세션 ID로 Observer 생성
    pub fn with_session_id(session_id: String) -> Self {
        Self {
            session_id: Arc::new(session_id),
            context: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// 이벤트 관찰 (간단 버전)
    pub async fn observe_event(&self, event_type: &str, data: serde_json::Value) -> Observation {
        self.observe_with_context(event_type, data, vec![]).await
    }

    /// 컨텍스트와 함께 이벤트 관찰
    pub async fn observe_with_context(
        &self,
        event_type: &str,
        data: serde_json::Value,
        context: Vec<(String, String)>
    ) -> Observation {
        // 컨텍스트 업데이트
        if !context.is_empty() {
            let mut ctx = self.context.write().await;
            ctx.extend(context);
        }

        Observation {
            id: format!("obs-{}", Uuid::new_v4()),
            timestamp: Utc::now(),
            event_type: event_type.to_string(),
            data,
        }
    }

    /// 현재 세션 ID 반환
    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    /// 현재 컨텍스트 반환
    pub async fn get_context(&self) -> Vec<(String, String)> {
        let ctx = self.context.read().await;
        ctx.clone()
    }

    /// 컨텍스트 초기화
    pub async fn clear_context(&self) {
        let mut ctx = self.context.write().await;
        ctx.clear();
    }
}

impl Default for Observer {
    fn default() -> Self {
        Self::new()
    }
}
