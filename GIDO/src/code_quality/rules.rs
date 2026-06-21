// src/code_quality/rules.rs
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const SECRET_ASSIGNMENT_PATTERN: &str =
    r#"(?i)(password|secret|api[_-]?key|token)\s*=\s*["'][^"']+["']"#;
const SQL_FORMAT_PATTERN: &str = r#"(?i)format!\s*\(\s*["'].*\b(SELECT|DELETE|UPDATE|INSERT|DROP|ALTER|CREATE|EXEC)\b.*FROM.*\{.*\}"#;
const COMMAND_FORMAT_PATTERN: &str =
    r#"Command::new\(["']sh["']\)\s*\.arg\(["']\-c["']\)\s*\.arg\(\s*format!"#;
const INNER_HTML_ASSIGNMENT_PATTERN: &str = r#"(?i)\.innerHTML\s*=\s*[^=]"#;
const HTML_FORMAT_PATTERN: &str = r#"format!\s*\(\s*["'].*<[^>]*>\{.*\}"#;
const FUNCTION_PARAMS_PATTERN: &str = r#"(fn|function|const\s+\w+\s*=\s*\w+)\s+\w+\s*\(([^)]*)\)"#;
const TODO_COMMENT_PATTERN: &str = r#"(?i)//\s*(TODO|FIXME|HACK)"#;
const CONSOLE_LOG_PATTERN: &str = r#"console\.(log|error|warn|debug|info)"#;
const PRINTLN_PATTERN: &str = r#"println!"#;

fn compile_quality_rule_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

fn compile_quality_rule_patterns(patterns: &[&str]) -> Vec<Regex> {
    patterns
        .iter()
        .filter_map(|pattern| compile_quality_rule_regex(pattern).ok())
        .collect()
}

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
    secret_pattern: Option<Regex>,
}

impl RuleChecker {
    pub fn new() -> Self {
        Self {
            secret_pattern: compile_quality_rule_regex(SECRET_ASSIGNMENT_PATTERN).ok(),
        }
    }

    /// Check for hardcoded secrets
    pub fn check_secrets(&self, code: &str) -> Vec<Violation> {
        let mut violations = Vec::new();
        let Some(secret_pattern) = &self.secret_pattern else {
            return violations;
        };

        for (line_num, line) in code.lines().enumerate() {
            if secret_pattern.is_match(line) {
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
        let Ok(sql_pattern) = compile_quality_rule_regex(SQL_FORMAT_PATTERN) else {
            return violations;
        };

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
        let Ok(cmd_pattern) = compile_quality_rule_regex(COMMAND_FORMAT_PATTERN) else {
            return violations;
        };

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
        let xss_patterns =
            compile_quality_rule_patterns(&[INNER_HTML_ASSIGNMENT_PATTERN, HTML_FORMAT_PATTERN]);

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

    /// Check for deep nesting inside function bodies only.
    ///
    /// Ignores braces in struct/enum/trait/impl/mod definitions,
    /// string literals, and comments — only counts actual control-flow nesting.
    #[allow(unused_assignments)]
    pub fn check_deep_nesting(&self, code: &str, max_depth: usize) -> Vec<Violation> {
        let mut violations = Vec::new();
        let mut in_fn_body = false;
        let mut fn_brace_depth: usize = 0; // depth relative to fn body start
        let mut global_brace_depth: usize = 0; // tracks top-level struct/enum/impl/etc
        let mut in_string = false;
        let mut in_line_comment = false;

        for (line_num, line) in code.lines().enumerate() {
            in_line_comment = false;
            let chars: Vec<char> = line.chars().collect();
            let mut i = 0;

            while i < chars.len() {
                let c = chars[i];

                // String literal tracking (basic — no escape handling needed for brace counting)
                if !in_line_comment && (c == '"' || c == '\'') && !in_string {
                    // Check if this is actually a char literal '' or string ""
                    let quote = c;
                    in_string = true;
                    i += 1;
                    while i < chars.len() && chars[i] != quote {
                        if chars[i] == '\\' && i + 1 < chars.len() {
                            i += 2;
                            continue;
                        }
                        i += 1;
                    }
                    in_string = false;
                    i += 1;
                    continue;
                }

                // Line comment
                if !in_string && c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
                    in_line_comment = true;
                    break;
                }

                // Brace tracking (only outside strings/comments)
                if !in_string && !in_line_comment {
                    if c == '{' {
                        if in_fn_body {
                            fn_brace_depth += 1;
                            if fn_brace_depth > max_depth {
                                violations.push(Violation {
                                    rule_id: "max-nesting-depth".to_string(),
                                    line: line_num + 1,
                                    message: format!(
                                        "Nesting depth {} exceeds maximum {}",
                                        fn_brace_depth, max_depth
                                    ),
                                    severity: RuleSeverity::High,
                                });
                            }
                        } else {
                            global_brace_depth += 1;
                        }
                    } else if c == '}' {
                        if in_fn_body {
                            fn_brace_depth = fn_brace_depth.saturating_sub(1);
                            if fn_brace_depth == 0 {
                                in_fn_body = false;
                            }
                        } else {
                            global_brace_depth = global_brace_depth.saturating_sub(1);
                        }
                    }
                }
                i += 1;
            }

            // Detect fn body start: line has "fn" keyword followed eventually by "{"
            // Only when we're at global level (not inside another fn)
            if !in_fn_body && global_brace_depth <= 1 {
                let trimmed = line.trim();
                // Match lines like "fn foo() {", "pub async fn bar() -> T {", "  fn baz() {"
                if trimmed.contains("fn ") && trimmed.contains('{') {
                    // Check this isn't a struct/trait/impl line that happens to have "fn" in a comment
                    if !trimmed.starts_with("//")
                        && !trimmed.starts_with("///")
                        && !trimmed.starts_with('*')
                    {
                        in_fn_body = true;
                        fn_brace_depth = 1; // the fn body opening brace
                        global_brace_depth = global_brace_depth.saturating_sub(1usize);
                    }
                }
            }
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
        let Ok(fn_pattern) = compile_quality_rule_regex(FUNCTION_PARAMS_PATTERN) else {
            return violations;
        };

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
        let Ok(todo_pattern) = compile_quality_rule_regex(TODO_COMMENT_PATTERN) else {
            return violations;
        };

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
        let log_patterns = compile_quality_rule_patterns(&[CONSOLE_LOG_PATTERN, PRINTLN_PATTERN]);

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
        violations.extend(self.check_long_functions(code, max_fn_length));
        violations.extend(self.check_too_many_params(code, max_params));
        violations.extend(self.check_deep_nesting(code, max_nesting));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quality_rule_patterns_compile() {
        let patterns = [
            SECRET_ASSIGNMENT_PATTERN,
            SQL_FORMAT_PATTERN,
            COMMAND_FORMAT_PATTERN,
            INNER_HTML_ASSIGNMENT_PATTERN,
            HTML_FORMAT_PATTERN,
            FUNCTION_PARAMS_PATTERN,
            TODO_COMMENT_PATTERN,
            CONSOLE_LOG_PATTERN,
            PRINTLN_PATTERN,
        ];

        for pattern in patterns {
            assert!(compile_quality_rule_regex(pattern).is_ok());
        }
    }

    #[test]
    fn compile_quality_rule_regex_reports_invalid_patterns() {
        let err = compile_quality_rule_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn rule_checker_detects_hardcoded_secret() {
        let checker = RuleChecker::new();
        let secret_fixture = format!("let {} = \"{}\";", "password", "secret");
        let violations = checker.check_secrets(&secret_fixture);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule_id, "no-hardcoded-secrets");
    }

    #[test]
    fn rule_checker_detects_console_log() {
        let checker = RuleChecker::new();
        let violations = checker.check_console_log("console.log(value);");

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule_id, "no-console-log");
    }
}
