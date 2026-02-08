//! Hook Runner
//!
//! 훅을 실행하고 결과를 반환하는 러너

use crate::hooks::{Hook, types::HookEvent, Matcher};
use std::process::Command;
use std::time::Duration;
use tokio::process::Command as AsyncCommand;

/// 훅 실행 결과
#[derive(Debug, Clone)]
pub struct HookResult {
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
}

/// 훅 러너
pub struct HookRunner {
    timeout: Duration,
}

impl HookRunner {
    pub fn new() -> Self {
        Self {
            timeout: Duration::from_secs(5),
        }
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// 훅 실행
    pub async fn run(&self, hook: &Hook, event: &HookEvent) -> Result<HookResult, String> {
        // 1. Matcher 체크
        if !self.matcher_matches(&hook.matcher, event) {
            return Err("Hook matcher does not match event".to_string());
        }

        // 2. 스크립트 실행
        let result = tokio::time::timeout(
            self.timeout,
            self.execute_script(&hook.script)
        )
        .await
        .map_err(|_| "Hook execution timed out".to_string())?
        .map_err(|e| format!("Script execution failed: {}", e))?;

        // 3. 결과 반환
        Ok(result)
    }

    fn matcher_matches(&self, matcher: &Matcher, event: &HookEvent) -> bool {
        // 이벤트를 문자열로 변환하여 매칭
        let event_str = self.event_to_string(event);
        matcher.matches(&event_str)
    }

    fn event_to_string(&self, event: &HookEvent) -> String {
        match event {
            HookEvent::UserPromptSubmit { .. } => "UserPromptSubmit".to_string(),
            HookEvent::PreToolUse { .. } => "PreToolUse".to_string(),
            HookEvent::PostToolUse { .. } => "PostToolUse".to_string(),
            HookEvent::Stop { .. } => "Stop".to_string(),
        }
    }

    async fn execute_script(&self, script: &str) -> Result<HookResult, std::io::Error> {
        // sh -c를 사용하여 파이프와 리다이렉션 지원
        let output = AsyncCommand::new("sh")
            .arg("-c")
            .arg(script)
            .output()
            .await?;

        Ok(HookResult {
            success: output.status.success(),
            output: String::from_utf8_lossy(&output.stdout).to_string(),
            error: if output.status.success() {
                None
            } else {
                Some(String::from_utf8_lossy(&output.stderr).to_string())
            },
        })
    }
}

impl Default for HookRunner {
    fn default() -> Self {
        Self::new()
    }
}
