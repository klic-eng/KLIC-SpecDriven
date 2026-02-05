// src/code_quality/rules.rs
use serde::{Deserialize, Serialize};
use regex::Regex;
use std::collections::HashMap;

/// Quality rule definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub severity: RuleSeverity,
    pub category: RuleCategory,
    pub enabled: bool,
}

/// Rule severity level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleSeverity {
    Critical,
    High,
    Medium,
    Low,
}

/// Rule category
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RuleCategory {
    Security,
    Complexity,
    Style,
    Performance,
    Testing,
}

/// Rule violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Violation {
    pub rule_id: String,
    pub line: usize,
    pub message: String,
    pub severity: RuleSeverity,
}

/// Registry of quality rules
pub struct RuleRegistry {
    rules: HashMap<String, Rule>,
}

impl RuleRegistry {
    pub fn new() -> Self {
        Self {
            rules: HashMap::new(),
        }
    }

    pub fn register(&mut self, rule: Rule) {
        self.rules.insert(rule.id.clone(), rule);
    }

    pub fn count(&self) -> usize {
        self.rules.len()
    }

    pub fn contains(&self, id: &str) -> bool {
        self.rules.contains_key(id)
    }

    pub fn get_all(&self) -> Vec<&Rule> {
        self.rules.values().collect()
    }

    pub fn get_enabled(&self) -> Vec<&Rule> {
        self.rules.values().filter(|r| r.enabled).collect()
    }
}

impl Default for RuleRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Code quality rule checker
pub struct RuleChecker {
    secret_pattern: Regex,
}

impl RuleChecker {
    pub fn new() -> Self {
        Self {
            secret_pattern: Regex::new(r#"(?i)(password|secret|api[_-]?key|token)\s*=\s*["'][^"']+["']"#).unwrap(),
        }
    }

    /// Check for hardcoded secrets
    pub fn check_secrets(&self, code: &str) -> Vec<Violation> {
        let mut violations = Vec::new();

        for (line_num, line) in code.lines().enumerate() {
            if self.secret_pattern.is_match(line) {
                violations.push(Violation {
                    rule_id: "no-hardcoded-secrets".to_string(),
                    line: line_num + 1,
                    message: "Hardcoded secret detected".to_string(),
                    severity: RuleSeverity::Critical,
                });
            }
        }

        violations
    }

    /// Check cyclomatic complexity
    pub fn check_complexity(&self, code: &str, max: usize) -> Vec<Violation> {
        let mut violations = Vec::new();

        for (line_num, line) in code.lines().enumerate() {
            let complexity = count_complexity_indicators(line);
            if complexity > max {
                violations.push(Violation {
                    rule_id: "max-complexity".to_string(),
                    line: line_num + 1,
                    message: format!("Complexity {} exceeds maximum {}", complexity, max),
                    severity: RuleSeverity::Medium,
                });
            }
        }

        violations
    }
}

impl Default for RuleChecker {
    fn default() -> Self {
        Self::new()
    }
}

/// Count complexity indicators in a line of code
fn count_complexity_indicators(line: &str) -> usize {
    let mut count = 0;

    // Each if, else if, for, while, match increases complexity
    let keywords = ["if ", "else if", "for ", "while ", "match", "|| ", "&& "];
    for keyword in keywords {
        count += line.matches(keyword).count();
    }

    // Nested parentheses also increase complexity
    let depth = line.chars().filter(|&c| c == '(').count()
        .saturating_sub(line.chars().filter(|&c| c == ')').count());

    count + depth.min(3)
}
