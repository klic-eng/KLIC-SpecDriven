// src/code_quality/rules.rs
use regex::Regex;
use serde::{Deserialize, Serialize};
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
            secret_pattern: Regex::new(
                r#"(?i)(password|secret|api[_-]?key|token)\s*=\s*["'][^"']+["']"#,
            )
            .unwrap(),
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

    /// Check for SQL injection vulnerabilities
    pub fn check_sql_injection(&self, code: &str) -> Vec<Violation> {
        let mut violations = Vec::new();
        // More comprehensive SQL injection pattern - matches format! with SELECT, DELETE, UPDATE, INSERT, etc.
        let sql_pattern = Regex::new(r#"(?i)format!\s*\(\s*["'].*\b(SELECT|DELETE|UPDATE|INSERT|DROP|ALTER|CREATE|EXEC)\b.*FROM.*\{.*\}"#).unwrap();

        for (line_num, line) in code.lines().enumerate() {
            if sql_pattern.is_match(line) {
                violations.push(Violation {
                    rule_id: "no-sql-injection".to_string(),
                    line: line_num + 1,
                    message: "Potential SQL injection via format! string".to_string(),
                    severity: RuleSeverity::Critical,
                });
            }
        }

        violations
    }

    /// Check for command injection vulnerabilities
    pub fn check_command_injection(&self, code: &str) -> Vec<Violation> {
        let mut violations = Vec::new();
        let cmd_pattern =
            Regex::new(r#"Command::new\(["']sh["']\)\s*\.arg\(["']\-c["']\)\s*\.arg\(\s*format!"#)
                .unwrap();

        for (line_num, line) in code.lines().enumerate() {
            if cmd_pattern.is_match(line) {
                violations.push(Violation {
                    rule_id: "no-command-injection".to_string(),
                    line: line_num + 1,
                    message: "Potential command injection via shell".to_string(),
                    severity: RuleSeverity::Critical,
                });
            }
        }

        violations
    }

    /// Check for XSS vulnerabilities
    pub fn check_xss(&self, code: &str) -> Vec<Violation> {
        let mut violations = Vec::new();
        // More comprehensive XSS patterns
        let xss_patterns = [
            Regex::new(r#"(?i)\.innerHTML\s*=\s*[^=]"#).unwrap(), // innerHTML = anything that's not another =
            Regex::new(r#"format!\s*\(\s*["'].*<[^>]*>\{.*\}"#).unwrap(),
        ];

        for (line_num, line) in code.lines().enumerate() {
            for pattern in &xss_patterns {
                if pattern.is_match(line) {
                    violations.push(Violation {
                        rule_id: "no-xss".to_string(),
                        line: line_num + 1,
                        message: "Potential XSS vulnerability".to_string(),
                        severity: RuleSeverity::Critical,
                    });
                    break;
                }
            }
        }

        violations
    }

    /// Check for deep nesting
    pub fn check_deep_nesting(&self, code: &str, max_depth: usize) -> Vec<Violation> {
        let mut violations = Vec::new();
        let mut depth = 0;

        for (line_num, line) in code.lines().enumerate() {
            // Count braces to track nesting depth
            let open_braces = line.matches("{").count();
            let close_braces = line.matches("}").count();

            // Update depth after opening braces on this line
            depth += open_braces;

            // Check if depth exceeds max
            if depth > max_depth {
                violations.push(Violation {
                    rule_id: "max-nesting-depth".to_string(),
                    line: line_num + 1,
                    message: format!("Nesting depth {} exceeds maximum {}", depth, max_depth),
                    severity: RuleSeverity::High,
                });
            }

            // Then subtract closing braces
            depth = depth.saturating_sub(close_braces);
        }

        violations
    }

    /// Check for long functions
    pub fn check_long_functions(&self, code: &str, max_lines: usize) -> Vec<Violation> {
        let mut violations = Vec::new();
        let mut in_function = false;
        let mut function_start = 0;
        let mut function_lines = 0;
        let mut brace_count = 0;

        for (line_num, line) in code.lines().enumerate() {
            if line.contains("fn ") {
                in_function = true;
                function_start = line_num;
                function_lines = 1;
                brace_count = line
                    .matches("{")
                    .count()
                    .saturating_sub(line.matches("}").count());
            } else if in_function {
                function_lines += 1;
                brace_count += line.matches("{").count();
                brace_count = brace_count.saturating_sub(line.matches("}").count());

                if brace_count == 0 {
                    if function_lines > max_lines {
                        violations.push(Violation {
                            rule_id: "max-function-length".to_string(),
                            line: function_start + 1,
                            message: format!(
                                "Function length {} exceeds maximum {}",
                                function_lines, max_lines
                            ),
                            severity: RuleSeverity::High,
                        });
                    }
                    in_function = false;
                }
            }
        }

        violations
    }

    /// Check for too many parameters
    pub fn check_too_many_params(&self, code: &str, max_params: usize) -> Vec<Violation> {
        let mut violations = Vec::new();
        // Match both Rust (fn name(...)) and TypeScript/JavaScript (function name(...))
        let fn_pattern =
            Regex::new(r#"(fn|function|const\s+\w+\s*=\s*\w+)\s+\w+\s*\(([^)]*)\)"#).unwrap();

        for (line_num, line) in code.lines().enumerate() {
            if let Some(caps) = fn_pattern.captures(line) {
                if let Some(params) = caps.get(2) {
                    let param_count = params
                        .as_str()
                        .split(',')
                        .filter(|s| !s.trim().is_empty())
                        .count();
                    if param_count > max_params {
                        violations.push(Violation {
                            rule_id: "max-params".to_string(),
                            line: line_num + 1,
                            message: format!(
                                "Function has {} parameters, maximum is {}",
                                param_count, max_params
                            ),
                            severity: RuleSeverity::Medium,
                        });
                    }
                }
            }
        }

        violations
    }

    /// Check for TODO/FIXME comments
    pub fn check_todo_fixme(&self, code: &str) -> Vec<Violation> {
        let mut violations = Vec::new();
        let todo_pattern = Regex::new(r#"(?i)//\s*(TODO|FIXME|HACK)"#).unwrap();

        for (line_num, line) in code.lines().enumerate() {
            if todo_pattern.is_match(line) {
                violations.push(Violation {
                    rule_id: "no-todo-fixme".to_string(),
                    line: line_num + 1,
                    message: "TODO/FIXME comment found".to_string(),
                    severity: RuleSeverity::Low,
                });
            }
        }

        violations
    }

    /// Check for console.log statements
    pub fn check_console_log(&self, code: &str) -> Vec<Violation> {
        let mut violations = Vec::new();
        let log_patterns = [
            Regex::new(r#"console\.(log|error|warn|debug|info)"#).unwrap(),
            Regex::new(r#"println!"#).unwrap(),
        ];

        for (line_num, line) in code.lines().enumerate() {
            for pattern in &log_patterns {
                if pattern.is_match(line) {
                    violations.push(Violation {
                        rule_id: "no-console-log".to_string(),
                        line: line_num + 1,
                        message: "Console log statement found".to_string(),
                        severity: RuleSeverity::Low,
                    });
                    break;
                }
            }
        }

        violations
    }

    /// Check all rules at once
    pub fn check_all(
        &self,
        code: &str,
        max_complexity: usize,
        max_nesting: usize,
        max_fn_length: usize,
        max_params: usize,
    ) -> Vec<Violation> {
        let mut violations = Vec::new();

        violations.extend(self.check_secrets(code));
        violations.extend(self.check_sql_injection(code));
        violations.extend(self.check_command_injection(code));
        violations.extend(self.check_xss(code));
        violations.extend(self.check_complexity(code, max_complexity));
        violations.extend(self.check_deep_nesting(code, max_nesting));
        violations.extend(self.check_long_functions(code, max_fn_length));
        violations.extend(self.check_too_many_params(code, max_params));
        violations.extend(self.check_todo_fixme(code));
        violations.extend(self.check_console_log(code));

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
    let depth = line
        .chars()
        .filter(|&c| c == '(')
        .count()
        .saturating_sub(line.chars().filter(|&c| c == ')').count());

    count + depth.min(3)
}
