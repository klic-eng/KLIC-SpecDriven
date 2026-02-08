//! Error Learning System
//!
//! 반복되는 에러 패턴을 학습하고 해결책을 제안

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 에러 패턴
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorPattern {
    pub id: String,
    pub error_type: String,
    pub pattern: String,
    pub solution: String,
    pub occurrence_count: usize,
    pub last_seen: chrono::DateTime<chrono::Utc>,
}

/// 에러 학습 시스템
pub struct ErrorLearning {
    patterns: HashMap<String, ErrorPattern>,
}

impl ErrorLearning {
    pub fn new() -> Self {
        Self {
            patterns: HashMap::new(),
        }
    }

    /// 에러 추적
    pub async fn track(&mut self, error_type: &str, pattern: &str) -> Result<(), String> {
        let key = format!("{}:{}", error_type, pattern);

        if let Some(existing) = self.patterns.get_mut(&key) {
            existing.occurrence_count += 1;
            existing.last_seen = chrono::Utc::now();
        } else {
            let new_pattern = ErrorPattern {
                id: format!("error-{}", uuid::Uuid::new_v4()),
                error_type: error_type.to_string(),
                pattern: pattern.to_string(),
                solution: "No solution yet".to_string(),
                occurrence_count: 1,
                last_seen: chrono::Utc::now(),
            };
            self.patterns.insert(key, new_pattern);
        }

        Ok(())
    }

    /// 에러 타입별 패턴 조회
    pub fn get_patterns(&self, error_type: &str) -> Result<Vec<&ErrorPattern>, String> {
        let patterns: Vec<&ErrorPattern> = self.patterns
            .values()
            .filter(|p| p.error_type == error_type)
            .collect();

        if patterns.is_empty() {
            Err(format!("No patterns found for error type: {}", error_type))
        } else {
            Ok(patterns)
        }
    }

    /// 빈도 패턴 조회
    pub fn get_empty_solution_patterns(&self) -> Vec<&ErrorPattern> {
        self.patterns
            .values()
            .filter(|p| p.solution == "No solution yet")
            .collect()
    }

    /// 해결책 업데이트
    pub fn update_solution(&mut self, id: &str, solution: &str) -> Result<(), String> {
        if let Some(pattern) = self.patterns.values_mut().find(|p| p.id == id) {
            pattern.solution = solution.to_string();
            Ok(())
        } else {
            Err(format!("Pattern {} not found", id))
        }
    }
}

impl Default for ErrorLearning {
    fn default() -> Self {
        Self::new()
    }
}
