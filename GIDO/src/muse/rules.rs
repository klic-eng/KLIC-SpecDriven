//! MUSE Rules System
//!
//! 자동으로 생성된 규칙들을 관리하는 시스템

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 규칙 우선순위
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RulePriority {
    Critical,
    High,
    Medium,
    Low,
}

/// 규칙
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub priority: RulePriority,
    pub category: String,
}

/// 규칙 관리자
pub struct RuleManager {
    rules: HashMap<String, Rule>,
}

impl RuleManager {
    pub fn new() -> Self {
        Self {
            rules: HashMap::new(),
        }
    }

    /// 규칙 추가
    pub fn add(&mut self, rule: Rule) -> Result<(), String> {
        if self.rules.contains_key(&rule.id) {
            return Err(format!("Rule {} already exists", rule.id));
        }
        self.rules.insert(rule.id.clone(), rule);
        Ok(())
    }

    /// 규칙 조회
    pub fn get(&self, id: &str) -> Option<&Rule> {
        self.rules.get(id)
    }

    /// 카테고리별 규칙 목록
    pub fn list_by_category(&self, category: &str) -> Vec<&Rule> {
        self.rules
            .values()
            .filter(|r| r.category == category)
            .collect()
    }

    /// 전체 규칙 목록
    pub fn list_all(&self) -> Vec<&Rule> {
        self.rules.values().collect()
    }

    /// 규칙 삭제
    pub fn remove(&mut self, id: &str) -> Result<(), String> {
        self.rules
            .remove(id)
            .ok_or_else(|| format!("Rule {} not found", id))?;
        Ok(())
    }
}

impl Default for RuleManager {
    fn default() -> Self {
        Self::new()
    }
}
