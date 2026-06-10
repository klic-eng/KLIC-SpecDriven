//! Constitution API handler
//!
//! Returns constitution.toml compliance status with real spec checking

use crate::commands::web::helpers::*;
use crate::commands::web::types::*;
use axum::response::Json;
use std::collections::HashMap;
use std::path::PathBuf;

const CONSTITUTION_RULE_BLOCK_PATTERN: &str = r#"(?m)^\[\[chapter_(\d+)\.rules\]\]\s*\n(?:.*\n)*?id\s*=\s*"([^"]+)".*\n(?:.*\n)*?rule\s*=\s*"([^"]+)".*\n(?:.*\n)*?severity\s*=\s*"([^"]+)""#;

fn compile_constitution_handler_regex(pattern: &str) -> Result<regex::Regex, regex::Error> {
    regex::Regex::new(pattern)
}

/// Constitution handler - returns real compliance status
pub async fn constitution_handler() -> Json<ConstitutionResponse> {
    let constitution_path = find_constitution_path();
    let mut rules = parse_constitution_rules(&constitution_path);

    // Run real spec-level checks
    let (spec_results, spec_violations) = run_spec_checks();

    // Map spec check results onto the parsed rules
    for rule in &mut rules {
        if let Some(passed) = spec_results.get(&rule.id) {
            rule.compliant = *passed;
        }
    }

    let total_rules = rules.len() as u32;
    let compliant_rules = rules.iter().filter(|r| r.compliant).count() as u32;
    let rate = if total_rules > 0 {
        (compliant_rules as f64 / total_rules as f64) * 100.0
    } else {
        100.0
    };

    let violations: Vec<Violation> = spec_violations
        .into_iter()
        .map(|sv| Violation {
            rule_id: sv.rule_id,
            spec_id: sv.spec_id,
            message: sv.message,
            severity: "high".to_string(),
            file: None,
            line: None,
        })
        .collect();

    Json(ConstitutionResponse {
        status: ConstitutionStatus {
            rate,
            total_rules,
            compliant_rules,
            violations: violations.len() as u32,
            warnings: 0,
        },
        rules,
        violations,
    })
}

/// Run spec-level checks and return (rule_id -> passed, spec_violations)
fn run_spec_checks() -> (HashMap<String, bool>, Vec<SpecViolation>) {
    use crate::compliance::constitution::ConstitutionChecker;

    let specs_dir = match find_specs_dir() {
        Some(d) => d,
        None => return (HashMap::new(), Vec::new()),
    };

    let checker = ConstitutionChecker::new();
    let mut rule_results: HashMap<String, (usize, usize)> = HashMap::new();
    let mut spec_violations = Vec::new();

    for entry in walkdir::WalkDir::new(&specs_dir)
        .max_depth(3)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path.file_name().and_then(|n| n.to_str()) != Some("requirements.md") {
            continue;
        }

        let content = match std::fs::read_to_string(path) {
            Ok(c) if !c.is_empty() => c,
            _ => continue,
        };

        let spec_id = path
            .parent()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        let result = checker.check_spec(&content);
        for rule in &result.rules {
            let entry = rule_results.entry(rule.rule_id.clone()).or_insert((0, 0));
            entry.0 += 1;
            if rule.passed {
                entry.1 += 1;
            } else {
                spec_violations.push(SpecViolation {
                    rule_id: rule.rule_id.clone(),
                    spec_id: spec_id.clone(),
                    message: rule.message.clone(),
                });
            }
        }
    }

    let rule_passed = rule_results
        .into_iter()
        .map(|(id, (total, passed))| (id, passed == total))
        .collect();

    (rule_passed, spec_violations)
}

/// Per-spec violation detail
#[derive(serde::Serialize)]
struct SpecViolation {
    rule_id: String,
    spec_id: String,
    message: String,
}

/// Find constitution.toml file path
fn find_constitution_path() -> Option<PathBuf> {
    let constitution = crate::gido_paths::constitution_toml();
    if constitution.exists() {
        return Some(constitution);
    }

    None
}

/// Parse constitution.toml and return rules list
fn parse_constitution_rules(path: &Option<PathBuf>) -> Vec<ConstitutionRule> {
    let path = match path {
        Some(p) => p,
        None => return get_default_rules(),
    };

    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return get_default_rules(),
    };

    let mut rules = Vec::new();

    // Parse [[chapter_X.rules]] blocks with regex
    let Ok(rule_re) = compile_constitution_handler_regex(CONSTITUTION_RULE_BLOCK_PATTERN) else {
        return parse_constitution_simple(&content);
    };

    // Category mapping
    let chapter_categories: HashMap<&str, &str> = [
        ("1", "Principal"),
        ("2", "Hard Constraints"),
        ("3", "Honesty"),
        ("4", "Harm Avoidance"),
        ("5", "Corrigibility"),
        ("6", "Cognitive Autonomy"),
        ("7", "GIDO Development"),
        ("8", "Helpfulness"),
        ("9", "GIDO Development"),
        ("10", "Korean AI Law"),
    ]
    .into_iter()
    .collect();

    for cap in rule_re.captures_iter(&content) {
        let chapter = cap.get(1).map(|m| m.as_str()).unwrap_or("0");
        let id = cap.get(2).map(|m| m.as_str()).unwrap_or("").to_string();
        let rule = cap.get(3).map(|m| m.as_str()).unwrap_or("").to_string();
        let severity = cap
            .get(4)
            .map(|m| m.as_str())
            .unwrap_or("medium")
            .to_string();

        let category = chapter_categories
            .get(chapter)
            .unwrap_or(&"General")
            .to_string();

        rules.push(ConstitutionRule {
            id,
            category,
            description: rule,
            severity,
            compliant: true,
        });
    }

    // Try simple parsing if no rules found
    if rules.is_empty() {
        rules = parse_constitution_simple(&content);
    }

    if rules.is_empty() {
        get_default_rules()
    } else {
        rules
    }
}

/// Simple line-based parsing
fn parse_constitution_simple(content: &str) -> Vec<ConstitutionRule> {
    let mut rules = Vec::new();
    let mut current_chapter = String::new();
    let mut current_id = String::new();
    let mut current_rule = String::new();
    let mut current_severity = String::new();

    let chapter_categories: HashMap<&str, &str> = [
        ("chapter_1", "Principal"),
        ("chapter_2", "Hard Constraints"),
        ("chapter_3", "Honesty"),
        ("chapter_4", "Harm Avoidance"),
        ("chapter_5", "Corrigibility"),
        ("chapter_6", "Cognitive Autonomy"),
        ("chapter_7", "GIDO Development"),
        ("chapter_8", "Helpfulness"),
        ("chapter_9", "GIDO Development"),
        ("chapter_10", "Korean AI Law"),
    ]
    .into_iter()
    .collect();

    for line in content.lines() {
        let line = line.trim();

        // Detect chapter rule start
        if line.starts_with("[[chapter_") && line.contains(".rules]]") {
            // Save previous rule
            if !current_id.is_empty() && !current_rule.is_empty() {
                let category = chapter_categories
                    .get(current_chapter.as_str())
                    .unwrap_or(&"General")
                    .to_string();
                rules.push(ConstitutionRule {
                    id: current_id.clone(),
                    category,
                    description: current_rule.clone(),
                    severity: if current_severity.is_empty() {
                        "medium".to_string()
                    } else {
                        current_severity.clone()
                    },
                    compliant: true,
                });
            }

            // Extract new chapter
            if let Some(start) = line.find("[[") {
                if let Some(end) = line.find(".rules]]") {
                    current_chapter = line[start + 2..end].to_string();
                }
            }
            current_id.clear();
            current_rule.clear();
            current_severity.clear();
        } else if let Some(v) = line.strip_prefix("id = ") {
            current_id = v.trim().trim_matches('"').to_string();
        } else if let Some(v) = line.strip_prefix("rule = ") {
            current_rule = v.trim().trim_matches('"').to_string();
        } else if let Some(v) = line.strip_prefix("severity = ") {
            current_severity = v.trim().trim_matches('"').to_string();
        }
    }

    // Save last rule
    if !current_id.is_empty() && !current_rule.is_empty() {
        let category = chapter_categories
            .get(current_chapter.as_str())
            .unwrap_or(&"General")
            .to_string();
        rules.push(ConstitutionRule {
            id: current_id,
            category,
            description: current_rule,
            severity: if current_severity.is_empty() {
                "medium".to_string()
            } else {
                current_severity
            },
            compliant: true,
        });
    }

    rules
}

/// Default rules (when file not found)
fn get_default_rules() -> Vec<ConstitutionRule> {
    vec![
        ConstitutionRule {
            id: "K-TDD-001".to_string(),
            category: "GIDO Development".to_string(),
            description: "프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성한다".to_string(),
            severity: "critical".to_string(),
            compliant: true,
        },
        ConstitutionRule {
            id: "K-TDD-002".to_string(),
            category: "GIDO Development".to_string(),
            description: "테스트 없이 머지하지 않는다".to_string(),
            severity: "critical".to_string(),
            compliant: true,
        },
        ConstitutionRule {
            id: "K-SPEC-001".to_string(),
            category: "GIDO Development".to_string(),
            description: "requirements.md에 없는 기능은 구현하지 않는다".to_string(),
            severity: "critical".to_string(),
            compliant: true,
        },
        ConstitutionRule {
            id: "K-SEC-001".to_string(),
            category: "GIDO Development".to_string(),
            description: "시크릿을 코드에 하드코딩하지 않는다".to_string(),
            severity: "critical".to_string(),
            compliant: true,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constitution_rule_block_pattern_compiles() {
        assert!(compile_constitution_handler_regex(CONSTITUTION_RULE_BLOCK_PATTERN).is_ok());
    }

    #[test]
    fn compile_constitution_handler_regex_reports_invalid_patterns() {
        let err = compile_constitution_handler_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn parse_constitution_rules_reads_rule_blocks() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("constitution.toml");
        std::fs::write(
            &path,
            r#"[[chapter_9.rules]]
id = "K-TDD-001"
rule = "테스트를 먼저 작성한다"
severity = "critical"
"#,
        )
        .unwrap();

        let rules = parse_constitution_rules(&Some(path));

        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].id, "K-TDD-001");
        assert_eq!(rules[0].severity, "critical");
    }
}
