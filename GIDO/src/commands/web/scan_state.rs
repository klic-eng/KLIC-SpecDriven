//! Scan State Tracker
//!
//! 전역 스캔 상태 추적 및 수동 스캔 트리거

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

/// 스캔 상태
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ScanStatus {
    Idle,
    Running,
    Completed,
    Failed,
}

impl ScanStatus {
    pub fn is_running(&self) -> bool {
        matches!(self, ScanStatus::Running)
    }
}

/// 스캔 상태 정보
#[derive(Debug, Clone, Serialize)]
pub struct ScanStateInfo {
    pub status: ScanStatus,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub progress: f64,  // 0.0 ~ 1.0
    pub message: String,
    pub files_scanned: usize,
    pub total_files: usize,
}

impl Default for ScanStateInfo {
    fn default() -> Self {
        Self {
            status: ScanStatus::Idle,
            started_at: None,
            completed_at: None,
            progress: 0.0,
            message: "대기 중".to_string(),
            files_scanned: 0,
            total_files: 0,
        }
    }
}

/// 전역 스캔 상태 트래커
#[derive(Clone)]
pub struct ScanState {
    inner: Arc<RwLock<ScanStateInfo>>,
}

impl ScanState {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(ScanStateInfo::default())),
        }
    }

    /// 현재 상태 조회
    pub async fn get(&self) -> ScanStateInfo {
        self.inner.read().await.clone()
    }

    /// 스캔 시작
    pub async fn start(&self, total_files: usize) {
        let mut state = self.inner.write().await;
        state.status = ScanStatus::Running;
        state.started_at = Some(chrono::Utc::now().to_rfc3339());
        state.completed_at = None;
        state.progress = 0.0;
        state.message = "스캔 시작...".to_string();
        state.files_scanned = 0;
        state.total_files = total_files;
    }

    /// 진행률 업데이트
    pub async fn update_progress(&self, files_scanned: usize, message: String) {
        let mut state = self.inner.write().await;
        state.files_scanned = files_scanned;
        if state.total_files > 0 {
            state.progress = files_scanned as f64 / state.total_files as f64;
        }
        state.message = message;
    }

    /// 스캔 완료
    pub async fn complete(&self, message: String) {
        let mut state = self.inner.write().await;
        state.status = ScanStatus::Completed;
        state.completed_at = Some(chrono::Utc::now().to_rfc3339());
        state.progress = 1.0;
        state.message = message.clone();
    }

    /// 스캔 실패
    pub async fn fail(&self, error: String) {
        let mut state = self.inner.write().await;
        state.status = ScanStatus::Failed;
        state.completed_at = Some(chrono::Utc::now().to_rfc3339());
        state.message = format!("실패: {}", error);
    }

    /// 대기 상태로 리셋
    pub async fn reset(&self) {
        let mut state = self.inner.write().await;
        *state = ScanStateInfo::default();
    }
}

impl Default for ScanState {
    fn default() -> Self {
        Self::new()
    }
}
