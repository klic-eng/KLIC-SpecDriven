//! commands/ 모듈 호출 래퍼
//!
//! CLI 기능을 웹 Assistant에서 사용할 수 있도록 래핑

use super::{ConversationContext, Intent, ToolExecutor, ToolResult};
use serde::Serialize;

/// Gap 분석 결과
#[derive(Debug, Serialize)]
pub struct GapResult {
    pub spec_id: String,
    pub progress: f64,
    pub summary: String,
}

/// 검증 결과
#[derive(Debug, Serialize)]
pub struct ValidationResult {
    pub score: usize,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub details: String,
}

/// HADA Think 결과
#[derive(Debug, Serialize)]
pub struct HadaThinkResult {
    pub task: String,
    pub phases: Vec<PhaseResult>,
    pub summary: String,
}

#[derive(Debug, Serialize)]
pub struct PhaseResult {
    pub name: String,
    pub content: String,
}

/// Commands 어댑터
pub struct CommandsAdapter;

impl CommandsAdapter {
    /// Gap 분석 실행
    pub fn gap_analyze(spec_id: &str) -> Result<GapResult, String> {
        let result = execute_tool(Intent::Gap, spec_id, "")?;
        gap_result_from_tool(spec_id, result)
    }

    /// 스펙 검증 실행
    pub fn validate(spec_id: &str) -> Result<ValidationResult, String> {
        let result = execute_tool(Intent::Validate, spec_id, "")?;
        validation_result_from_tool(result)
    }

    /// HADA Think 실행
    pub fn hada_think(spec_id: &str, task: &str) -> Result<HadaThinkResult, String> {
        let result = execute_tool(Intent::HadaThink, spec_id, task)?;
        hada_result_from_tool(task, result)
    }
}

fn execute_tool(intent: Intent, spec_id: &str, message: &str) -> Result<ToolResult, String> {
    let executor = ToolExecutor::new();
    let mut context = ConversationContext::new("commands-adapter", spec_id);
    context.set_current_message(message);

    let result = executor.execute(&intent, spec_id, &context);
    match result {
        ToolResult::Success { .. } => Ok(result),
        ToolResult::Error { message } => Err(message),
        ToolResult::NoAction => Err("도구 실행 결과가 없습니다".to_string()),
    }
}

fn gap_result_from_tool(spec_id: &str, result: ToolResult) -> Result<GapResult, String> {
    let (output, data) = success_output_and_data(result)?;
    let progress = data
        .as_ref()
        .and_then(|value| value.get("match_rate"))
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0);

    Ok(GapResult {
        spec_id: spec_id.to_string(),
        progress,
        summary: output,
    })
}

fn validation_result_from_tool(result: ToolResult) -> Result<ValidationResult, String> {
    let (output, data) = success_output_and_data(result)?;
    let score = data
        .as_ref()
        .and_then(|value| value.get("score"))
        .and_then(|value| value.as_u64())
        .unwrap_or(0) as usize;
    let errors = string_array_field(data.as_ref(), "errors");
    let warnings = string_array_field(data.as_ref(), "warnings");

    Ok(ValidationResult {
        score,
        errors,
        warnings,
        details: output,
    })
}

fn hada_result_from_tool(
    default_task: &str,
    result: ToolResult,
) -> Result<HadaThinkResult, String> {
    let (output, data) = success_output_and_data(result)?;
    let task = data
        .as_ref()
        .and_then(|value| value.get("task"))
        .and_then(|value| value.as_str())
        .unwrap_or(default_task)
        .to_string();
    let phases = data
        .as_ref()
        .and_then(|value| value.get("phases"))
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|value| value.as_str())
                .map(|name| PhaseResult {
                    name: name.to_string(),
                    content: String::new(),
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(HadaThinkResult {
        task,
        phases,
        summary: output,
    })
}

fn success_output_and_data(
    result: ToolResult,
) -> Result<(String, Option<serde_json::Value>), String> {
    match result {
        ToolResult::Success { output, data, .. } => Ok((output, data)),
        ToolResult::Error { message } => Err(message),
        ToolResult::NoAction => Err("도구 실행 결과가 없습니다".to_string()),
    }
}

fn string_array_field(data: Option<&serde_json::Value>, key: &str) -> Vec<String> {
    data.and_then(|value| value.get(key))
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|value| value.as_str())
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gap_result_reads_match_rate_from_tool_data() {
        let result = ToolResult::Success {
            tool: "gap".to_string(),
            output: "summary".to_string(),
            data: Some(serde_json::json!({ "match_rate": 72.5 })),
        };

        let gap = gap_result_from_tool("auth-flow", result).expect("gap result");

        assert_eq!(gap.spec_id, "auth-flow");
        assert_eq!(gap.progress, 72.5);
        assert_eq!(gap.summary, "summary");
    }

    #[test]
    fn validation_result_reads_score_errors_and_warnings() {
        let result = ToolResult::Success {
            tool: "validate".to_string(),
            output: "details".to_string(),
            data: Some(serde_json::json!({
                "score": 80,
                "errors": ["missing EARS"],
                "warnings": ["ambiguous term"]
            })),
        };

        let validation = validation_result_from_tool(result).expect("validation result");

        assert_eq!(validation.score, 80);
        assert_eq!(validation.errors, vec!["missing EARS"]);
        assert_eq!(validation.warnings, vec!["ambiguous term"]);
        assert_eq!(validation.details, "details");
    }

    #[test]
    fn hada_result_reads_task_and_phase_names() {
        let result = ToolResult::Success {
            tool: "hada_think".to_string(),
            output: "summary".to_string(),
            data: Some(serde_json::json!({
                "task": "Review auth",
                "phases": ["Contra", "Radix"]
            })),
        };

        let hada = hada_result_from_tool("fallback", result).expect("hada result");

        assert_eq!(hada.task, "Review auth");
        assert_eq!(hada.phases.len(), 2);
        assert_eq!(hada.phases[0].name, "Contra");
        assert_eq!(hada.summary, "summary");
    }
}
