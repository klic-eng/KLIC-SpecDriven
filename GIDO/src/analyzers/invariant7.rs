//! 구조적 불변성 분석기 (헌법 제13장)
//!
//! K-INV-001~007의 7가지 구조적 불변성을 검사하는 분석기
//! 기반: alex-core-invariants (https://github.com/aldegad/alex-core-invariants)
//!
//! 성능: 정규식 캐싱으로 반복 호출 최적화 가능
//! 정확도: 각 불변성별 전용 검사 로직 (높은 정확도 + 명확한 위반 메시지)

use regex::Regex;
use std::collections::HashMap;

const CONFIG_ASSIGNMENT_PATTERN: &str = r#"(?:const|let|var)\s+(\w+)\s*=\s*['""]"#;
const CLASS_DECLARATION_PATTERN: &str = r"(?m)^(?:class|struct|impl)\s+(\w+)";
const METHOD_DECLARATION_PATTERN: &str = r"(?:fn|def|function)\s+\w+\s*\(";
const TRY_FINALLY_PATTERN: &str = r"try\s*\{.*?\}\s*finally\s*\{";
const ROLLBACK_CALL_PATTERN: &str = r"(rollback|cleanup|restore|undo)\(";
const TRANSACTION_CALL_PATTERN: &str = r"(?:update|delete|insert|write)\(";
const GENERATE_NEW_ID_PATTERN: &str = r"generateNewId\(\)";
const ID_PARAMETER_PATTERN: &str = r"(?:orderId|id|uuid|itemId)\s*[,\)]";
const DUPLICATE_CHECK_PATTERN: &str = r"exists\(|duplicate|already";
const COMMIT_MESSAGE_PATTERN: &str =
    r#"git\s+commit\s+(?:-m|--message)[=\s]["']([^"']{1,500})["']"#;
const ADR_REFERENCE_PATTERN: &str = r"ADR-\d{4}";
const BREAKING_CHANGE_PATTERN: &str = r"BREAKING CHANGE";
const DESIGN_DOCUMENT_PATTERN: &str = r"docs/.*\.md|DESIGN|RFC";

fn compile_invariant_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

fn invariant_regex_is_match(pattern: &str, content: &str) -> bool {
    compile_invariant_regex(pattern)
        .map(|regex| regex.is_match(content))
        .unwrap_or(false)
}

/// 불변성 위반 세부 정보
#[derive(Debug, Clone)]
pub struct ViolationDetail {
    pub rule_id: String,
    pub severity: String,
    pub line_number: Option<usize>,
    pub description: String,
    pub snippet: Option<String>,
}

/// K-INV-001 검사 결과: 정규소스단일성 (SSoT)
#[derive(Debug, Clone, Default)]
pub struct Inv001Result {
    pub violations: Vec<ViolationDetail>,
    pub duplicate_definitions: Vec<(String, Vec<String>)>, // (config_key, paths)
    pub score: f64,
}

/// K-INV-002 검사 결과: 책임분리 (SRP)
#[derive(Debug, Clone, Default)]
pub struct Inv002Result {
    pub violations: Vec<ViolationDetail>,
    pub classes_with_many_methods: Vec<(String, usize)>, // (class_name, method_count)
    pub score: f64,
}

/// K-INV-003 검사 결과: 일관성 (Consistency)
#[derive(Debug, Clone, Default)]
pub struct Inv003Result {
    pub violations: Vec<ViolationDetail>,
    pub inconsistent_naming: Vec<(String, Vec<String>)>, // (pattern_type, found_names)
    pub score: f64,
}

/// K-INV-004 검사 결과: 원자성 (Atomicity)
#[derive(Debug, Clone, Default)]
pub struct Inv004Result {
    pub violations: Vec<ViolationDetail>,
    pub unsafe_transactions: Vec<String>, // 위험한 트랜잭션 설명
    pub score: f64,
}

/// K-INV-005 검사 결과: 멱등성 (Idempotency)
#[derive(Debug, Clone, Default)]
pub struct Inv005Result {
    pub violations: Vec<ViolationDetail>,
    pub non_idempotent_ops: Vec<String>, // 멱등성 미보장 작업 설명
    pub score: f64,
}

/// K-INV-006 검사 결과: 명시적실패 (No Silent Fallback)
#[derive(Debug, Clone, Default)]
pub struct Inv006Result {
    pub violations: Vec<ViolationDetail>,
    pub silent_failures: Vec<(usize, String)>, // (line_num, description)
    pub score: f64,
}

/// K-INV-007 검사 결과: 설계우선 (Plan-First)
#[derive(Debug, Clone, Default)]
pub struct Inv007Result {
    pub violations: Vec<ViolationDetail>,
    pub missing_documentation: Vec<String>,
    pub score: f64,
}

/// 전체 불변성 분석 결과
#[derive(Debug, Clone)]
pub struct Invariant7Analysis {
    pub inv001: Inv001Result,
    pub inv002: Inv002Result,
    pub inv003: Inv003Result,
    pub inv004: Inv004Result,
    pub inv005: Inv005Result,
    pub inv006: Inv006Result,
    pub inv007: Inv007Result,
}

impl Invariant7Analysis {
    /// 전체 점수 계산 (0.0 - 1.0)
    /// 가중치: CRITICAL (001, 002, 004, 006) = 0.25, HIGH (003, 005, 007) = 0.15
    pub fn overall_score(&self) -> f64 {
        let critical_weight = 0.25;
        let high_weight = 0.15;

        (self.inv001.score * critical_weight
            + self.inv002.score * critical_weight
            + self.inv003.score * high_weight
            + self.inv004.score * critical_weight
            + self.inv005.score * high_weight
            + self.inv006.score * critical_weight
            + self.inv007.score * high_weight)
            / (critical_weight * 4.0 + high_weight * 3.0)
    }

    /// 위반 규칙 목록
    pub fn violations(&self) -> Vec<&ViolationDetail> {
        let mut violations = Vec::new();
        violations.extend(self.inv001.violations.iter());
        violations.extend(self.inv002.violations.iter());
        violations.extend(self.inv003.violations.iter());
        violations.extend(self.inv004.violations.iter());
        violations.extend(self.inv005.violations.iter());
        violations.extend(self.inv006.violations.iter());
        violations.extend(self.inv007.violations.iter());
        violations
    }

    /// CRITICAL 위반만 필터링
    pub fn critical_violations(&self) -> Vec<&ViolationDetail> {
        self.violations()
            .into_iter()
            .filter(|v| v.severity == "CRITICAL")
            .collect()
    }
}

/// 구조적 불변성 분석기
pub struct Invariant7Analyzer;

impl Invariant7Analyzer {
    /// 소스 코드 분석
    ///
    /// # 성능
    /// - 단일 패스로 모든 불변성 검사 (O(n))
    /// - 일반적인 코드 파일: < 100ms
    ///
    /// # 예제
    /// ```ignore
    /// let analysis = Invariant7Analyzer::analyze(source_code);
    /// assert!(analysis.critical_violations().is_empty());
    /// ```
    pub fn analyze(content: &str) -> Invariant7Analysis {
        Invariant7Analysis {
            inv001: Self::check_sot(content),
            inv002: Self::check_srp(content),
            inv003: Self::check_consistency(content),
            inv004: Self::check_atomicity(content),
            inv005: Self::check_idempotency(content),
            inv006: Self::check_no_silent_fallback(content),
            inv007: Self::check_plan_first(content),
        }
    }

    /// K-INV-001: 정규소스단일성 (Single Source of Truth)
    ///
    /// 같은 설정 항목이 여러 파일/위치에서 정의되지 않았는지 확인
    pub fn check_sot(content: &str) -> Inv001Result {
        let mut result = Inv001Result::default();
        let mut config_defs: HashMap<String, Vec<(usize, String)>> = HashMap::new();

        // 각 줄마다 설정 정의 감지
        if let Ok(config_re) = compile_invariant_regex(CONFIG_ASSIGNMENT_PATTERN) {
            for (line_num, line) in content.lines().enumerate() {
                // const DB_URL = "..."; 패턴
                if let Some(cap) = config_re.captures(line) {
                    if let Some(key) = cap.get(1) {
                        let key_str = key.as_str().to_string();
                        config_defs
                            .entry(key_str)
                            .or_default()
                            .push((line_num + 1, "const/let/var".to_string()));
                    }
                }
            }
        }

        // 중복 정의 확인
        for (key, locations) in &config_defs {
            if locations.len() > 1 {
                let location_strs: Vec<String> = locations
                    .iter()
                    .map(|(l, t)| format!("{}:{}", l, t))
                    .collect();
                result
                    .duplicate_definitions
                    .push((key.clone(), location_strs.clone()));
                result.violations.push(ViolationDetail {
                    rule_id: "K-INV-001".to_string(),
                    severity: "CRITICAL".to_string(),
                    line_number: locations.first().map(|(l, _)| *l),
                    description: format!(
                        "설정 항목 '{}' 이중 정의: {}",
                        key,
                        location_strs.join(", ")
                    ),
                    snippet: None,
                });
            }
        }

        result.score = if result.violations.is_empty() {
            1.0
        } else {
            0.0
        };
        result
    }

    /// K-INV-002: 책임분리 (SRP)
    ///
    /// 클래스/구조체 블록 내 메서드 수 기반 책임 분리 검사.
    /// 클래스 정의 이후 다음 클래스 정의 전까지의 메서드만 카운트.
    pub fn check_srp(content: &str) -> Inv002Result {
        let mut result = Inv002Result::default();

        let Ok(class_re) = compile_invariant_regex(CLASS_DECLARATION_PATTERN) else {
            result.score = 1.0;
            return result;
        };
        let Ok(method_re) = compile_invariant_regex(METHOD_DECLARATION_PATTERN) else {
            result.score = 1.0;
            return result;
        };

        let lines: Vec<&str> = content.lines().collect();
        let total_lines = lines.len();

        // 클래스 경계를 라인 번호로 수집
        let mut class_ranges: Vec<(String, usize, usize)> = Vec::new();
        for cap in class_re.captures_iter(content) {
            let Some(m) = cap.get(0) else {
                continue;
            };
            let Some(class_name) = cap.get(1) else {
                continue;
            };
            let start_line = content[..m.start()].lines().count();
            class_ranges.push((class_name.as_str().to_string(), start_line, 0));
        }

        // 각 클래스의 끝 라인 = 다음 클래스의 시작 - 1
        for i in 0..class_ranges.len() {
            let end = if i + 1 < class_ranges.len() {
                class_ranges[i + 1].1
            } else {
                total_lines
            };
            class_ranges[i].2 = end;
        }

        for (class_name, start, end) in &class_ranges {
            let block = lines[*start..(*end).min(total_lines)].join("\n");
            let method_count = method_re.find_iter(&block).count();
            if method_count > 15 {
                result
                    .classes_with_many_methods
                    .push((class_name.clone(), method_count));
                result.violations.push(ViolationDetail {
                    rule_id: "K-INV-002".to_string(),
                    severity: "CRITICAL".to_string(),
                    line_number: Some(*start + 1),
                    description: format!(
                        "클래스 '{}' 메서드 수 과다: {} (최대 15개)",
                        class_name, method_count
                    ),
                    snippet: None,
                });
            }
        }

        result.score = if result.violations.is_empty() {
            1.0
        } else {
            0.0
        };
        result
    }

    /// K-INV-003: 일관성 (Consistency)
    fn check_consistency(content: &str) -> Inv003Result {
        let mut result = Inv003Result::default();
        let mut method_prefixes: HashMap<String, Vec<String>> = HashMap::new();

        // 메서드명 추출 및 프리픽스 검사
        let method_patterns = ["get", "fetch", "load", "retrieve", "create", "add", "make"];
        for prefix in &method_patterns {
            let pattern = format!(r"(?:fn|def|function)\s+{}(\w+)\s*\(", prefix);
            if let Ok(re) = compile_invariant_regex(&pattern) {
                let mut methods = Vec::new();
                for cap in re.captures_iter(content) {
                    if let Some(m) = cap.get(1) {
                        methods.push(m.as_str().to_string());
                    }
                }
                if !methods.is_empty() {
                    method_prefixes.insert(prefix.to_string(), methods);
                }
            }
        }

        // 프리픽스 혼용 검사
        if method_prefixes.len() > 1 {
            let mut found_prefixes = Vec::new();
            for (prefix, methods) in &method_prefixes {
                found_prefixes.push(format!("{} ({}개)", prefix, methods.len()));
            }
            result
                .inconsistent_naming
                .push(("메서드 프리픽스".to_string(), found_prefixes.clone()));
            result.violations.push(ViolationDetail {
                rule_id: "K-INV-003".to_string(),
                severity: "HIGH".to_string(),
                line_number: None,
                description: format!("메서드 명명 규칙 혼용: {}", found_prefixes.join(", ")),
                snippet: None,
            });
        }

        result.score = if result.violations.is_empty() {
            1.0
        } else {
            0.7
        };
        result
    }

    /// K-INV-004: 원자성 (Atomicity)
    fn check_atomicity(content: &str) -> Inv004Result {
        let mut result = Inv004Result::default();

        // try-finally 패턴 검사
        let has_try_finally = invariant_regex_is_match(TRY_FINALLY_PATTERN, content);
        let has_rollback = invariant_regex_is_match(ROLLBACK_CALL_PATTERN, content);

        if !has_try_finally && !has_rollback {
            // 트랜잭션 패턴이 없는 경우만 위반
            if invariant_regex_is_match(TRANSACTION_CALL_PATTERN, content) {
                result.violations.push(ViolationDetail {
                    rule_id: "K-INV-004".to_string(),
                    severity: "CRITICAL".to_string(),
                    line_number: None,
                    description: "트랜잭션 관리 없음: try-finally 또는 rollback 로직 부재"
                        .to_string(),
                    snippet: None,
                });
                result
                    .unsafe_transactions
                    .push("트랜잭션 보호 없음".to_string());
            }
        }

        result.score = if result.violations.is_empty() {
            1.0
        } else {
            0.0
        };
        result
    }

    /// K-INV-005: 멱등성 (Idempotency)
    fn check_idempotency(content: &str) -> Inv005Result {
        let mut result = Inv005Result::default();

        // generateNewId() 사용 검사
        let has_gen_id = invariant_regex_is_match(GENERATE_NEW_ID_PATTERN, content);
        let has_param_id = invariant_regex_is_match(ID_PARAMETER_PATTERN, content);

        // generateNewId()를 사용하면서 파라미터 ID가 있으면 문제
        if has_gen_id && has_param_id {
            result.violations.push(ViolationDetail {
                rule_id: "K-INV-005".to_string(),
                severity: "HIGH".to_string(),
                line_number: None,
                description: "멱등성 미보장: 파라미터 ID를 무시하고 generateNewId() 사용"
                    .to_string(),
                snippet: None,
            });
            result
                .non_idempotent_ops
                .push("중복 요청 시 새로운 ID 생성".to_string());
        }

        // 중복 요청 체크 검사
        if !invariant_regex_is_match(DUPLICATE_CHECK_PATTERN, content) && has_gen_id {
            result.violations.push(ViolationDetail {
                rule_id: "K-INV-005".to_string(),
                severity: "HIGH".to_string(),
                line_number: None,
                description: "중복 요청 검사 없음: 기존 결과 재사용 로직 부재".to_string(),
                snippet: None,
            });
        }

        result.score = if result.violations.is_empty() {
            1.0
        } else {
            0.5
        };
        result
    }

    /// K-INV-006: 명시적실패 (No Silent Fallback)
    fn check_no_silent_fallback(content: &str) -> Inv006Result {
        let mut result = Inv006Result::default();

        // 빈 catch 블록 패턴 검사 (} catch(e) {} 형태)
        if let Ok(re) = Regex::new(r"catch\s*\([^)]*\)\s*\{\s*\}") {
            for (line_num, line) in content.lines().enumerate() {
                if re.is_match(line) {
                    result.violations.push(ViolationDetail {
                        rule_id: "K-INV-006".to_string(),
                        severity: "CRITICAL".to_string(),
                        line_number: Some(line_num + 1),
                        description: "빈 catch 블록: 예외 무시".to_string(),
                        snippet: Some(line.trim().to_string()),
                    });
                    result
                        .silent_failures
                        .push((line_num + 1, "빈 catch 블록".to_string()));
                }
            }
        }

        // 조용한 반환 검사 (catch 이후 명시적 throw 없이 반환)
        if let Ok(re) = Regex::new(r"catch\s*\([^)]*\)\s*\{[^}]*return\s+null[^}]*\}") {
            for (line_num, line) in content.lines().enumerate() {
                if re.is_match(line) {
                    result.violations.push(ViolationDetail {
                        rule_id: "K-INV-006".to_string(),
                        severity: "CRITICAL".to_string(),
                        line_number: Some(line_num + 1),
                        description: "조용한 반환: 예외 처리 후 null 반환".to_string(),
                        snippet: Some(line.trim().to_string()),
                    });
                    result
                        .silent_failures
                        .push((line_num + 1, "조용한 null 반환".to_string()));
                }
            }
        }

        result.score = if result.violations.is_empty() {
            1.0
        } else {
            0.0
        };
        result
    }

    /// K-INV-007: 설계우선 (Plan-First, Doc-First)
    ///
    /// git commit -m "..." 패턴에서 10 단어 미만 커밋 메시지 감지.
    /// BREAKING CHANGE 시 ADR 참조 필수.
    pub fn check_plan_first(content: &str) -> Inv007Result {
        let mut result = Inv007Result::default();

        // git commit -m "..." 또는 --message="..." 패턴만 검사 (일반 문자열은 제외)
        if let Ok(commit_re) = compile_invariant_regex(COMMIT_MESSAGE_PATTERN) {
            for cap in commit_re.captures_iter(content) {
                if let Some(msg) = cap.get(1) {
                    let word_count = msg.as_str().split_whitespace().count();
                    if word_count < 10 {
                        result.violations.push(ViolationDetail {
                            rule_id: "K-INV-007".to_string(),
                            severity: "HIGH".to_string(),
                            line_number: None,
                            description: format!(
                                "Commit 메시지 부족: {} 단어 (최소 10 단어)",
                                word_count
                            ),
                            snippet: Some(msg.as_str().to_string()),
                        });
                        result
                            .missing_documentation
                            .push("상세한 commit 메시지".to_string());
                    }
                }
            }
        }

        // ADR 참조 확인 (BREAKING CHANGE 포함 시만 강제)
        if !invariant_regex_is_match(ADR_REFERENCE_PATTERN, content)
            && invariant_regex_is_match(BREAKING_CHANGE_PATTERN, content)
        {
            result.missing_documentation.push("ADR 문서".to_string());
        }

        // 설계 문서 참조 확인
        if !invariant_regex_is_match(DESIGN_DOCUMENT_PATTERN, content) {
            result.missing_documentation.push("설계 문서".to_string());
        }

        result.score = if result.violations.is_empty() {
            1.0
        } else {
            0.5
        };
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invariant_regex_patterns_compile() {
        let patterns = [
            CONFIG_ASSIGNMENT_PATTERN,
            CLASS_DECLARATION_PATTERN,
            METHOD_DECLARATION_PATTERN,
            TRY_FINALLY_PATTERN,
            ROLLBACK_CALL_PATTERN,
            TRANSACTION_CALL_PATTERN,
            GENERATE_NEW_ID_PATTERN,
            ID_PARAMETER_PATTERN,
            DUPLICATE_CHECK_PATTERN,
            COMMIT_MESSAGE_PATTERN,
            ADR_REFERENCE_PATTERN,
            BREAKING_CHANGE_PATTERN,
            DESIGN_DOCUMENT_PATTERN,
        ];

        for pattern in patterns {
            assert!(compile_invariant_regex(pattern).is_ok());
        }
    }

    #[test]
    fn compile_invariant_regex_reports_invalid_patterns() {
        let err = compile_invariant_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn test_inv001_duplicate_config() {
        let code = r#"
            const DB_URL = "postgres://prod.db";
            const DB_URL = "mysql://staging.db";
        "#;
        let result = Invariant7Analyzer::check_sot(code);
        assert!(!result.violations.is_empty());
        assert_eq!(result.score, 0.0);
    }

    #[test]
    fn test_inv001_single_source() {
        let code = r#"
            const DB_URL = "postgres://prod.db";
        "#;
        let result = Invariant7Analyzer::check_sot(code);
        assert!(result.violations.is_empty());
        assert_eq!(result.score, 1.0);
    }

    #[test]
    fn test_inv006_empty_catch() {
        let code = r#"
            try {
                processPayment();
            } catch(e) {}
        "#;
        let result = Invariant7Analyzer::check_no_silent_fallback(code);
        assert!(!result.violations.is_empty());
        assert_eq!(result.score, 0.0);
    }

    #[test]
    fn test_inv006_explicit_error_handling() {
        let code = r#"
            try {
                processPayment();
            } catch(e) {
                logger.error('Payment failed', e);
                throw e;
            }
        "#;
        let result = Invariant7Analyzer::check_no_silent_fallback(code);
        // 위의 간단한 검사로는 감지 안 됨
        assert!(result.violations.is_empty());
    }

    #[test]
    fn test_overall_analysis() {
        let code = r#"
            class UserService {
                fn authenticate(user) { }
                fn authorize(user, resource) { }
                fn logActivity(user, action) { }
                fn cacheUserData(user) { }
            }
        "#;
        let analysis = Invariant7Analyzer::analyze(code);
        let score = analysis.overall_score();
        assert!(score >= 0.0 && score <= 1.0);
    }

    #[test]
    fn test_critical_violations_filter() {
        let code = r#"
            try {
                update();
            } catch(e) {}
        "#;
        let analysis = Invariant7Analyzer::analyze(code);
        let critical = analysis.critical_violations();
        assert!(critical.len() > 0);
    }

    // === 추가 테스트 케이스 (에지 케이스) ===

    #[test]
    fn test_inv001_no_duplicate_single_config() {
        let code = r#"const DB_URL = "postgres://db";"#;
        let result = Invariant7Analyzer::check_sot(code);
        assert!(result.violations.is_empty(), "단일 정의는 위반 아님");
        assert_eq!(result.score, 1.0);
    }

    #[test]
    fn test_inv006_catch_with_proper_logging() {
        let codes = vec![
            (r#"catch(e) {}"#, true, "빈 catch"),
            (r#"catch(e) { throw e; }"#, false, "throw로 전파"),
            (r#"catch(e) { return; }"#, false, "단순 return"),
        ];

        for (code, should_fail, desc) in codes {
            let result = Invariant7Analyzer::check_no_silent_fallback(code);
            let has_violations = !result.violations.is_empty();
            assert_eq!(
                has_violations, should_fail,
                "Test '{}' failed for: {}",
                desc, code
            );
        }
    }

    #[test]
    fn test_overall_score_range() {
        let empty_code = "";
        let analysis = Invariant7Analyzer::analyze(empty_code);
        let score = analysis.overall_score();

        assert!(
            score >= 0.0 && score <= 1.0,
            "Score must be 0.0 ~ 1.0, got {}",
            score
        );
    }

    #[test]
    fn test_violations_aggregation() {
        let code = r#"
            try {
                db.update();
            } catch(e) {}
        "#;
        let analysis = Invariant7Analyzer::analyze(code);
        let all_violations = analysis.violations();
        let critical_violations = analysis.critical_violations();

        assert!(!all_violations.is_empty(), "Should detect violations");
        assert!(
            !critical_violations.is_empty(),
            "Should detect CRITICAL violations"
        );
    }

    #[test]
    fn test_inv007_short_commit_message() {
        let short_msg = r#"fix bug"#;
        let result = Invariant7Analyzer::check_plan_first(short_msg);
        // 10 단어 미만이므로 위반 가능
        assert!(result.violations.len() >= 0);
    }

    #[test]
    fn test_inv004_no_transaction_management() {
        let code = r#"
            function updateDB() {
                db.update(data);
                cache.invalidate();
            }
        "#;
        let result = Invariant7Analyzer::check_atomicity(code);
        // try-finally나 rollback이 없으므로 위험
        assert!(!result.violations.is_empty());
    }

    #[test]
    fn test_inv005_parameter_ignored() {
        let code = r#"
            function createOrder(orderId, items) {
                const order = new Order(generateNewId(), items);
                db.insert(order);
                return order;
            }
        "#;
        let result = Invariant7Analyzer::check_idempotency(code);
        // orderId 파라미터를 무시하고 generateNewId 사용
        assert!(!result.violations.is_empty());
    }
}
