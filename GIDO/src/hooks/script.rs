//! Script Executor
//!
//! Shell 스크립트를 실행하는 유틸리티

use std::collections::HashMap;
use std::process::Output;
use tokio::process::Command;

/// 스크립트 실행 결과
#[derive(Debug, Clone)]
pub struct ScriptResult {
    pub success: bool,
    pub stdout: String,
    pub stderr: Option<String>,
    pub exit_code: Option<i32>,
}

/// 스크립트 실행기
pub struct ScriptExecutor {
    timeout: std::time::Duration,
}

impl ScriptExecutor {
    pub fn new() -> Self {
        Self {
            timeout: std::time::Duration::from_secs(30),
        }
    }

    pub fn with_timeout(mut self, timeout: std::time::Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// 스크립트 실행
    pub async fn execute(&self, script: &str) -> Result<ScriptResult, String> {
        self.execute_with_env(script, &[]).await
    }

    /// 환경변수와 함께 스크립트 실행
    pub async fn execute_with_env(
        &self,
        script: &str,
        env_vars: &[(&str, &str)]
    ) -> Result<ScriptResult, String> {
        let output = tokio::time::timeout(
            self.timeout,
            async {
                let mut cmd = Command::new("sh");
                cmd.arg("-c").arg(script);

                for (key, value) in env_vars {
                    cmd.env(key, value);
                }

                cmd.output().await
                    .map_err(|e| format!("Script execution failed: {}", e))
            }
        )
        .await
        .map_err(|_| "Script execution timed out".to_string())??;

        Ok(ScriptResult {
            success: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: if output.stderr.is_empty() {
                None
            } else {
                Some(String::from_utf8_lossy(&output.stderr).to_string())
            },
            exit_code: output.status.code(),
        })
    }
}

impl Default for ScriptExecutor {
    fn default() -> Self {
        Self::new()
    }
}
