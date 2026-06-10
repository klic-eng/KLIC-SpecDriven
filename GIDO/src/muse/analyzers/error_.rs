//! Error Pattern Analyzer
//!
//! 반복되는 에러 패턴을 감지하고 해결책을 제안

use super::{Analyzer, AnalyzerResult};
use regex::Regex;
use std::collections::HashMap;

const LINE_NUMBER_PATTERN: &str = r"\d+";
const FILE_PATH_PATTERN: &str = r"[a-zA-Z0-9_\-/\\]+\.[a-zA-Z0-9]+";

fn replace_regex_all(input: String, pattern: &str, replacement: &str) -> String {
    match Regex::new(pattern) {
        Ok(re) => re.replace_all(&input, replacement).to_string(),
        Err(_) => input,
    }
}

/// 에러 패턴
#[derive(Debug, Clone)]
pub struct ErrorPattern {
    pub id: String,
    pub error_type: String,
    pub pattern: String,
    pub solution: Option<String>,
    pub occurrences: Vec<String>,
}

/// 에러 패턴 분석기
pub struct ErrorAnalyzer;

impl ErrorAnalyzer {
    /// 새 분석기 생성
    pub fn new() -> Self {
        Self
    }

    /// 에러 메시지 추출
    pub fn extract_error_message(data: &serde_json::Value) -> Option<String> {
        // 일반적인 필드 확인
        if let Some(msg) = data.get("error").and_then(|v| v.as_str()) {
            return Some(msg.to_string());
        }
        if let Some(msg) = data.get("message").and_then(|v| v.as_str()) {
            return Some(msg.to_string());
        }
        if let Some(msg) = data.get("stderr").and_then(|v| v.as_str()) {
            return Some(msg.to_string());
        }

        None
    }

    /// 에러 메시지 정규화 (변동 부분 제거)
    pub fn normalize_error(&self, error_msg: &str) -> String {
        let mut normalized = error_msg.to_string();

        // 줄 번호 제거
        normalized = replace_regex_all(normalized, LINE_NUMBER_PATTERN, "N");

        // 파일 경로 제거
        normalized = replace_regex_all(normalized, FILE_PATH_PATTERN, "PATH");

        // 소문자, 공백 정규화
        normalized = normalized.to_lowercase();
        normalized.split_whitespace().collect::<Vec<_>>().join(" ");

        // 헥스값 제거 및 특수문자 정리
        normalized
            .chars()
            .filter(|c| {
                c.is_ascii_alphanumeric() || c.is_ascii_whitespace() || "():{}[]|".contains(*c)
            })
            .collect()
    }

    /// 에러 타입 추론
    pub fn infer_error_type(&self, error_msg: &str) -> &str {
        let lower = error_msg.to_lowercase();

        if lower.contains("compil") || lower.contains("syntax") {
            "CompilationError"
        } else if lower.contains("borrow") || lower.contains("ownership") {
            "BorrowCheckerError"
        } else if lower.contains("test") && lower.contains("fail") {
            "TestFailure"
        } else if lower.contains("timeout") || lower.contains("timed out") {
            "TimeoutError"
        } else if lower.contains("network") || lower.contains("connection") {
            "NetworkError"
        } else if lower.contains("not found") || lower.contains("no such") {
            "NotFoundError"
        } else {
            "UnknownError"
        }
    }

    /// 패턴별 에러 그룹화
    pub fn group_by_pattern(&self, errors: &[serde_json::Value]) -> Vec<ErrorPattern> {
        let mut pattern_map: HashMap<String, Vec<&serde_json::Value>> = HashMap::new();

        // 에러 메시지 추출 및 그룹화
        for error in errors {
            if let Some(msg) = Self::extract_error_message(error) {
                let normalized = self.normalize_error(&msg);
                pattern_map.entry(normalized).or_default().push(error);
            }
        }

        // ErrorPattern 생성
        pattern_map
            .into_iter()
            .enumerate()
            .map(|(i, (pattern, occurrences))| {
                let original_msg = occurrences
                    .first()
                    .and_then(|e| Self::extract_error_message(e))
                    .unwrap_or_else(|| pattern.clone());

                ErrorPattern {
                    id: format!("err-{:03}", i),
                    error_type: self.infer_error_type(&original_msg).to_string(),
                    pattern,
                    solution: None,
                    occurrences: occurrences
                        .into_iter()
                        .filter_map(|e| e.get("id").and_then(|v| v.as_str()).map(|s| s.to_string()))
                        .collect(),
                }
            })
            .collect()
    }
}

impl Default for ErrorAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl Analyzer for ErrorAnalyzer {
    fn analyze(&self, data: &serde_json::Value) -> Vec<AnalyzerResult> {
        let mut results = Vec::new();

        // observations 배열 추출
        let observations = match data.as_array() {
            Some(arr) => arr,
            None => return results,
        };

        // 에러 이벤트 필터링
        let errors: Vec<_> = observations
            .iter()
            .filter(|obs| {
                obs.get("event_type")
                    .and_then(|v| v.as_str())
                    .map(|e| e.contains("Error") || e.contains("Fail"))
                    .unwrap_or(false)
            })
            .cloned()
            .collect();

        if errors.is_empty() {
            return results;
        }

        // 패턴 그룹화
        let patterns = self.group_by_pattern(&errors);

        // 반복 패턴 (2회 이상)만 결과에 추가
        for pattern in patterns {
            if pattern.occurrences.len() >= 2 {
                results.push(AnalyzerResult::ErrorPattern {
                    error_id: pattern.id,
                    error_type: pattern.error_type,
                    pattern: pattern.pattern.clone(),
                    solution: pattern.solution,
                });
            }
        }

        results
    }

    fn name(&self) -> &str {
        "ErrorAnalyzer"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_error_replaces_line_numbers_and_paths() {
        let analyzer = ErrorAnalyzer::new();

        let normalized = analyzer.normalize_error("src/main.rs:42: Compilation failed");

        assert!(normalized.contains("path:n"));
        assert!(normalized.contains("compilation failed"));
    }
}
