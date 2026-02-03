//! # Fix Generator
//!
//! LLM 기반 수정 제안 생성기 (Claude API 활용)

use crate::auto_fix::types::*;
use crate::auto_fix::AutoFixError;
use serde_json::json;
use std::collections::HashMap;

/// LLM 수정 생성기
pub struct FixGenerator {
    /// API 키
    api_key: String,
    /// API 엔드포인트
    api_endpoint: String,
    /// 모델
    model: String,
}

impl FixGenerator {
    /// 새 생성기 생성
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            api_endpoint: "https://api.anthropic.com/v1/messages".to_string(),
            model: "claude-sonnet-4-20250514".to_string(),
        }
    }

    /// 엔드포인트 설정
    pub fn with_endpoint(mut self, endpoint: String) -> Self {
        self.api_endpoint = endpoint;
        self
    }

    /// 모델 설정
    pub fn with_model(mut self, model: String) -> Self {
        self.model = model;
        self
    }

    /// LLM으로 수정 제안 생성
    pub async fn generate_fixes(
        &self,
        request: &LlmFixRequest,
    ) -> Result<Vec<FixIssue>, AutoFixError> {
        let prompt = self.build_prompt(request);

        let client = reqwest::Client::new();
        let response = client
            .post(&self.api_endpoint)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&self.build_request_body(&prompt))
            .send()
            .await
            .map_err(|e| AutoFixError::ApiError(format!("요청 실패: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AutoFixError::ApiError(
                format!("API 오류 ({}): {}", status, error_text),
            ));
        }

        let response_json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| AutoFixError::ApiError(format!("응답 파싱 실패: {}", e)))?;

        self.parse_fix_suggestions(&response_json, &request.spec_id)
    }

    /// 프롬프트 생성
    fn build_prompt(&self, request: &LlmFixRequest) -> String {
        let style_instruction = match request.style {
            FixStyle::Minimal => "최소한의 수정만 적용하세요.",
            FixStyle::Verbose => "충분한 설명과 예시를 포함하세요.",
            FixStyle::WithExamples => "구체적인 예시를 포함하세요.",
            FixStyle::TemplateCompliant => "GIDO 템플릿 표준을 따르세요.",
        };

        format!(
            "당신은 스펙 명세서 전문가입니다. 주어진 요구사항 스펙의 문제점을 분석하고 수정 제안을 생성하세요.

## 수정 스타일
{}

## 스펙 내용
{}

## 관련 컨텍스트
{}

## 요청 사항
다음 유형의 이슈에 대해 수정 제안을 생성하세요:
- EARS 형식 위반: WHEN/IF/WHERE/WHILE ... THE SYSTEM SHALL/MUST/SHOULD/MAY ... 형식으로 수정
- RFC 2119 키워드 오류: MUST, SHALL, SHOULD, MAY 등 대문자 사용
- 모호한 표현: 구체적인 수치나 조건으로 변경
- 누락된 섹션: 필수 섹션 추가

## 응답 형식
JSON 배열로 각 수정 제안을 반환하세요:
```json
[
  {{
    \"id\": \"fix_1\",
    \"issue_type\": \"ears_violation\",
    \"line\": 10,
    \"title\": \"EARS 형식 위반\",
    \"description\": \"설명\",
    \"original_content\": \"원본\",
    \"suggestion\": {{
      \"content\": \"수정된 내용\",
      \"reason\": \"수정 이유\",
      \"expected_effect\": \"예상 효과\"
    }},
    \"auto_fixable\": false
  }}
]
```",
            style_instruction,
            request.content,
            request.context.as_deref().unwrap_or("없음")
        )
    }

    /// API 요청 본문 생성
    fn build_request_body(&self, prompt: &str) -> serde_json::Value {
        json!({
            "model": self.model,
            "max_tokens": 4096,
            "messages": [
                {
                    "role": "user",
                    "content": prompt
                }
            ]
        })
    }

    /// 응답 파싱
    fn parse_fix_suggestions(
        &self,
        response: &serde_json::Value,
        spec_id: &str,
    ) -> Result<Vec<FixIssue>, AutoFixError> {
        let content = response
            .get("content")
            .and_then(|c| c.as_array())
            .and_then(|arr| arr.first())
            .and_then(|item| item.get("text"))
            .and_then(|t| t.as_str())
            .ok_or_else(|| {
                AutoFixError::ParseError("응답 형식이 올바르지 않습니다".to_string())
            })?;

        // JSON 코드 블록 추출
        let json_str = content
            .split("```json")
            .nth(1)
            .and_then(|s| s.split("```").next())
            .ok_or_else(|| {
                AutoFixError::ParseError("JSON 코드 블록을 찾을 수 없습니다".to_string())
            })?;

        let issues: Vec<serde_json::Value> = serde_json::from_str(json_str)
            .map_err(|e| AutoFixError::ParseError(format!("JSON 파싱 실패: {}", e)))?;

        let mut result = Vec::new();
        for issue in issues {
            let issue_type_str = issue
                .get("issue_type")
                .and_then(|v| v.as_str())
                .unwrap_or("other");

            let issue_type = match issue_type_str {
                "ears_violation" => FixIssueType::EarsViolation,
                "rfc_keyword_error" => FixIssueType::RfcKeywordError,
                "missing_section" => FixIssueType::MissingSection,
                "ambiguous_term" => FixIssueType::AmbiguousTerm,
                "duplicate_content" => FixIssueType::DuplicateContent,
                "id_format_error" => FixIssueType::IdFormatError,
                "missing_validation_criteria" => FixIssueType::MissingValidationCriteria,
                _ => FixIssueType::Other,
            };

            let suggestion = issue.get("suggestion").ok_or_else(|| {
                AutoFixError::ParseError("suggestion 필드가 없습니다".to_string())
            })?;

            result.push(FixIssue {
                id: issue
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown")
                    .to_string(),
                issue_type,
                severity: issue
                    .get("severity")
                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                    .unwrap_or_else(|| issue_type.severity()),
                line: issue.get("line").and_then(|v| v.as_u64()).map(|v| v as usize),
                requirement_id: issue
                    .get("requirement_id")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                title: issue
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("제안")
                    .to_string(),
                description: issue
                    .get("description")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                original_content: issue
                    .get("original_content")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                suggestion: FixSuggestion {
                    content: suggestion
                        .get("content")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    reason: suggestion
                        .get("reason")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    expected_effect: suggestion
                        .get("expected_effect")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    alternatives: vec![],
                },
                auto_fixable: issue.get("auto_fixable").and_then(|v| v.as_bool()).unwrap_or(false),
            });
        }

        Ok(result)
    }

    /// 단일 이슈에 대한 수정 제안 생성
    pub async fn generate_single_fix(
        &self,
        spec_id: &str,
        issue: &FixIssue,
        content: &str,
    ) -> Result<FixIssue, AutoFixError> {
        let request = LlmFixRequest {
            spec_id: spec_id.to_string(),
            content: content.to_string(),
            issue_ids: vec![issue.id.clone()],
            context: Some(format!(
                "이슈: {}\n원본: {}",
                issue.title,
                issue.original_content.as_deref().unwrap_or("")
            )),
            style: FixStyle::TemplateCompliant,
        };

        let mut fixes = self.generate_fixes(&request).await?;
        fixes.into_iter().next().ok_or_else(|| {
            AutoFixError::ApiError("수정 제안을 생성하지 못했습니다".to_string())
        })
    }

    /// 일괄 수정 적용
    pub async fn apply_batch_fixes(
        &self,
        spec_path: &std::path::Path,
        session_id: &str,
        issues: &[FixIssue],
        backup: bool,
    ) -> Result<BatchFixResponse, AutoFixError> {
        use chrono::Local;

        let mut succeeded = Vec::new();
        let mut failed = Vec::new();
        let backup_path = if backup {
            Some(
                crate::auto_fix::backup_spec_file(spec_path)?
                    .to_str()
                    .ok_or_else(|| AutoFixError::BackupError("백업 경로 변환 실패".to_string()))?
                    .to_string(),
            )
        } else {
            None
        };

        let mut content = crate::auto_fix::load_spec_content(spec_path)?;
        let mut lines: Vec<&str> = content.lines().collect();

        for issue in issues {
            if let Some(line_num) = issue.line {
                if line_num > 0 && line_num <= lines.len() {
                    let idx = line_num - 1;
                    let original = lines[idx].to_string();

                    if issue.auto_fixable {
                        lines[idx] = &issue.suggestion.content;
                        succeeded.push(issue.id.clone());
                    } else {
                        // LLM 생성이 필요한 경우
                        match self
                            .generate_single_fix(session_id, issue, &content)
                            .await
                        {
                            Ok(fixed_issue) => {
                                lines[idx] = &fixed_issue.suggestion.content;
                                succeeded.push(issue.id.clone());
                            }
                            Err(e) => {
                                failed.push(FixError {
                                    issue_id: issue.id.clone(),
                                    error: e.to_string(),
                                });
                            }
                        }
                    }
                }
            }
        }

        content = lines.join("\n");
        crate::auto_fix::save_spec_content(spec_path, &content)?;

        Ok(BatchFixResponse {
            session_id: session_id.to_string(),
            succeeded,
            failed,
            backup_path,
        })
    }
}

/// 세션 ID 생성
pub fn generate_session_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    format!("fix_session_{}", timestamp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generator_creation() {
        let gen = FixGenerator::new("test_key".to_string());
        assert_eq!(gen.model, "claude-sonnet-4-20250514");
    }

    #[test]
    fn test_session_id_generation() {
        let id1 = generate_session_id();
        let id2 = generate_session_id();
        assert_ne!(id1, id2);
        assert!(id1.starts_with("fix_session_"));
    }
}
