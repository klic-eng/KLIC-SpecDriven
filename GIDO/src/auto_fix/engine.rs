//! # Fix Engine
//!
//! 스펙 수정 엔진 - 정규식 기반 규칙으로 수정 제안 생성

use crate::auto_fix::types::*;
use regex::Regex;

/// 수정 엔진
pub struct FixEngine {
    /// EARS 형식 패턴
    ears_pattern: Regex,
    /// RFC 2119 키워드 패턴
    rfc_pattern: Regex,
    /// 요구사항 ID 패턴
    req_id_pattern: Regex,
    /// 모호한 표현 목록
    ambiguous_terms: Vec<String>,
    /// "SYSTEM SHALL" 패턴 (THE 누락)
    system_shall_pattern: Regex,
    /// "SHALL" 뒤 키워드 누락 패턴
    shall_without_keyword_pattern: Regex,
}

impl FixEngine {
    /// 새 수정 엔진 생성
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            ears_pattern: Regex::new(r"(?i)(WHEN|IF|WHERE|WHILE)\s+.+\s+(THE\s+SYSTEM\s+)?(SHALL|MUST|SHOULD|MAY)\s+(.+)")
                .map_err(|e| format!("EARS 패턴 컴파일 실패: {}", e))?,
            rfc_pattern: Regex::new(r"\b(MUST|SHALL|SHOULD|MAY|MUST\s+NOT|SHALL\s+NOT|SHOULD\s+NOT)\b")
                .map_err(|e| format!("RFC 패턴 컴파일 실패: {}", e))?,
            req_id_pattern: Regex::new(r"###\s+([A-Z]{2,4}-\d{3}):\s*(.+)")
                .map_err(|e| format!("ID 패턴 컴파일 실패: {}", e))?,
            ambiguous_terms: vec![
                "빠르게".to_string(),
                "적절히".to_string(),
                "효율적으로".to_string(),
                "사용자 친화적".to_string(),
                "간단히".to_string(),
                "필요에 따라".to_string(),
                "가능하면".to_string(),
                "quickly".to_string(),
                "appropriately".to_string(),
                "efficiently".to_string(),
                "user-friendly".to_string(),
            ],
            // "SYSTEM SHALL" (THE 누락) - 대소문자 구분
            system_shall_pattern: Regex::new(r"(?i)\bSYSTEM\s+SHALL\b(?!\s+THE\b)")
                .map_err(|e| format!("SYSTEM SHALL 패턴 컴파일 실패: {}", e))?,
            // "SHALL <동사>" (MUST/SHOULD/MAY 누락)
            shall_without_keyword_pattern: Regex::new(r"\bSHALL\s+([a-zA-Z]+)(?!\s*\(?(?:MUST|SHOULD|MAY)\)?)")
                .map_err(|e| format!("SHALL 키워드 패턴 컴파일 실패: {}", e))?,
        })
    }

    /// 스펙 내용 분석 및 이슈 생성
    pub fn analyze(&self, spec_id: &str, content: &str) -> Vec<FixIssue> {
        let mut issues = Vec::new();
        let lines: Vec<&str> = content.lines().collect();

        // 1. EARS 형식 검사
        issues.extend(self.check_ears_format(spec_id, &lines));

        // 2. RFC 2119 키워드 검사
        issues.extend(self.check_rfc_keywords(spec_id, &lines));

        // 3. 요구사항 ID 형식 검사
        issues.extend(self.check_requirement_ids(spec_id, &lines));

        // 4. 모호한 표현 검사
        issues.extend(self.check_ambiguous_terms(spec_id, &lines));

        // 5. 필수 섹션 검사
        issues.extend(self.check_required_sections(spec_id, content));

        // 6. THE SYSTEM 검사 (자동 수정 가능)
        issues.extend(self.check_missing_the(spec_id, &lines));

        // 7. SHALL 뒤 키워드 검사 (자동 수정 가능)
        issues.extend(self.check_shall_without_keyword(spec_id, &lines));

        issues
    }

    /// EARS 형식 검사
    fn check_ears_format(&self, spec_id: &str, lines: &[&str]) -> Vec<FixIssue> {
        let mut issues = Vec::new();
        let mut in_requirement = false;
        let mut current_req_id: Option<String> = None;
        let mut req_content = String::new();
        let mut req_start_line = 0;

        for (idx, line) in lines.iter().enumerate() {
            // 요구사항 헤더 확인
            if let Some(caps) = self.req_id_pattern.captures(line) {
                if in_requirement && !req_content.is_empty() {
                    // 이전 요구사항 검사
                    if !self.ears_pattern.is_match(&req_content) {
                        issues.push(FixIssue {
                            id: format!("ears_{}", issues.len()),
                            issue_type: FixIssueType::EarsViolation,
                            severity: FixSeverity::Error,
                            line: Some(req_start_line),
                            requirement_id: current_req_id.clone(),
                            title: "EARS 형식 위반".to_string(),
                            description: format!(
                                "요구사항 '{}'가 EARS 형식을 따르지 않습니다.",
                                current_req_id.as_deref().unwrap_or("Unknown")
                            ),
                            original_content: Some(req_content.clone()),
                            suggestion: FixSuggestion {
                                content: self.generate_ears_suggestion(&req_content),
                                reason: "EARS 형식은 명확성과 일관성을 보장합니다.".to_string(),
                                expected_effect: Some("요구사항의 명확성이 향상됩니다.".to_string()),
                                alternatives: vec![],
                            },
                            auto_fixable: false, // LLM 필요
                        });
                    }
                }

                current_req_id = caps.get(1).map(|m| m.as_str().to_string());
                req_content.clear();
                req_start_line = idx;
                in_requirement = true;
                continue;
            }

            // 요구사항 내용 수집
            if in_requirement {
                if line.starts_with("###") || line.starts_with("---") {
                    in_requirement = false;
                } else if !line.trim().is_empty() {
                    if !req_content.is_empty() {
                        req_content.push(' ');
                    }
                    req_content.push_str(line.trim());
                }
            }
        }

        // 마지막 요구사항 검사
        if in_requirement && !req_content.is_empty() {
            if !self.ears_pattern.is_match(&req_content) {
                issues.push(FixIssue {
                    id: format!("ears_{}", issues.len()),
                    issue_type: FixIssueType::EarsViolation,
                    severity: FixSeverity::Error,
                    line: Some(req_start_line),
                    requirement_id: current_req_id,
                    title: "EARS 형식 위반".to_string(),
                    description: "요구사항이 EARS 형식을 따르지 않습니다.".to_string(),
                    original_content: Some(req_content),
                    suggestion: FixSuggestion {
                        content: self.generate_ears_suggestion(&req_content),
                        reason: "EARS 형식은 명확성과 일관성을 보장합니다.".to_string(),
                        expected_effect: Some("요구사항의 명확성이 향상됩니다.".to_string()),
                        alternatives: vec![],
                    },
                    auto_fixable: false,
                });
            }
        }

        issues
    }

    /// RFC 2119 키워드 검사
    fn check_rfc_keywords(&self, spec_id: &str, lines: &[&str]) -> Vec<FixIssue> {
        let mut issues = Vec::new();

        for (idx, line) in lines.iter().enumerate() {
            // RFC 2119 키워드가 소문자로 사용된 경우
            let lower = line.to_lowercase();
            for keyword in &["must", "shall", "should", "may"] {
                if lower.contains(keyword) && !line.contains(keyword.to_uppercase().as_str()) {
                    issues.push(FixIssue {
                        id: format!("rfc_{}_{}", keyword, idx),
                        issue_type: FixIssueType::RfcKeywordError,
                        severity: FixSeverity::Error,
                        line: Some(idx + 1),
                        requirement_id: None,
                        title: format!("RFC 2119 키워드 '{}'가 대문자로 사용되지 않음", keyword),
                        description: format!(
                            "RFC 2119 키워드는 대문자로 사용해야 합니다: {} → {}",
                            keyword,
                            keyword.to_uppercase()
                        ),
                        original_content: Some(line.to_string()),
                        suggestion: FixSuggestion {
                            content: line.replace(keyword, &keyword.to_uppercase()),
                            reason: "RFC 2119 키워드는 대문자로 사용하여 명확성을 보장합니다.".to_string(),
                            expected_effect: Some("표준 준수 및 가독성 향상".to_string()),
                            alternatives: vec![],
                        },
                        auto_fixable: true,
                    });
                }
            }
        }

        issues
    }

    /// 요구사항 ID 형식 검사
    fn check_requirement_ids(&self, spec_id: &str, lines: &[&str]) -> Vec<FixIssue> {
        let mut issues = Vec::new();
        let mut has_requirement_id = false;

        for (idx, line) in lines.iter().enumerate() {
            if line.starts_with("###") {
                if let Some(caps) = self.req_id_pattern.captures(line) {
                    has_requirement_id = true;
                    let id = caps.get(1).map(|m| m.as_str()).unwrap_or("");

                    // ID 형식 검사 (예: AUTH-001)
                    if !id.contains('-') || id.split('-').count() != 2 {
                        issues.push(FixIssue {
                            id: format!("id_format_{}", idx),
                            issue_type: FixIssueType::IdFormatError,
                            severity: FixSeverity::Warning,
                            line: Some(idx + 1),
                            requirement_id: Some(id.to_string()),
                            title: "요구사항 ID 형식 오류".to_string(),
                            description: format!("ID 형식이 표준이 아닙니다: {} (예: AUTH-001)", id),
                            original_content: Some(line.to_string()),
                            suggestion: FixSuggestion {
                                content: format!("### {}: {}", id, line.split(':').nth(1).unwrap_or("")),
                                reason: "표준 ID 형식을 사용하면 추적이 쉬워집니다.".to_string(),
                                expected_effect: Some("요구사항 추적 및 관리가 용이해집니다.".to_string()),
                                alternatives: vec![],
                            },
                            auto_fixable: false,
                        });
                    }
                }
            }
        }

        // 요구사항 ID가 전혀 없는 경우
        if !has_requirement_id {
            issues.push(FixIssue {
                id: "missing_ids".to_string(),
                issue_type: FixIssueType::IdFormatError,
                severity: FixSeverity::Warning,
                line: None,
                requirement_id: None,
                title: "요구사항 ID 누락".to_string(),
                description: "요구사항에 ID가 지정되지 않았습니다.".to_string(),
                original_content: None,
                suggestion: FixSuggestion {
                    content: "### PREFIX-001: 요구사항 제목".to_string(),
                    reason: "요구사항 ID는 추적성과 관리를 위해 필수적입니다.".to_string(),
                    expected_effect: Some("요구사항 추적 및 변경 관리가 용이해집니다.".to_string()),
                    alternatives: vec![
                        FixAlternative {
                            id: "alt1".to_string(),
                            content: "### CAT-NNN: 제목".to_string(),
                            description: "CAT=카테고리, NNN=숫자".to_string(),
                        },
                    ],
                },
                auto_fixable: false,
            });
        }

        issues
    }

    /// 모호한 표현 검사
    fn check_ambiguous_terms(&self, spec_id: &str, lines: &[&str]) -> Vec<FixIssue> {
        let mut issues = Vec::new();

        for (idx, line) in lines.iter().enumerate() {
            for term in &self.ambiguous_terms {
                if line.to_lowercase().contains(&term.to_lowercase()) {
                    issues.push(FixIssue {
                        id: format!("ambiguous_{}_{}", term, idx),
                        issue_type: FixIssueType::AmbiguousTerm,
                        severity: FixSeverity::Suggestion,
                        line: Some(idx + 1),
                        requirement_id: None,
                        title: format!("모호한 표현: '{}'", term),
                        description: format!(
                            "'{}'는(은) 모호한 표현입니다. 구체적인 수치나 조건으로 변경 권장합니다.",
                            term
                        ),
                        original_content: Some(line.to_string()),
                        suggestion: FixSuggestion {
                            content: self.concrete_term_suggestion(term),
                            reason: "구체적인 수치나 조건은 구현의 명확성을 높입니다.".to_string(),
                            expected_effect: Some("구현 시 해석의 여지가 줄어듭니다.".to_string()),
                            alternatives: vec![],
                        },
                        auto_fixable: false,
                    });
                }
            }
        }

        issues
    }

    /// 필수 섹션 검사
    fn check_required_sections(&self, spec_id: &str, content: &str) -> Vec<FixIssue> {
        let mut issues = Vec::new();

        // 필수 섹션 목록
        let required_sections = vec![
            ("## 요구사항", "요구사항 섹션"),
            ("## 검증 기준", "검증 기준 섹션"),
            ("## 시나리오", "GIVEN-WHEN-THEN 시나리오"),
        ];

        for (pattern, name) in required_sections {
            if !content.contains(pattern) {
                issues.push(FixIssue {
                    id: format!("missing_{}", name.replace(' ', "_")),
                    issue_type: FixIssueType::MissingSection,
                    severity: FixSeverity::Warning,
                    line: None,
                    requirement_id: None,
                    title: format!("누락된 섹션: {}", name),
                    description: format!("'{}'이(가) 없습니다.", name),
                    original_content: None,
                    suggestion: FixSuggestion {
                        content: format!("{}\n\n(내용 추가 필요)", pattern),
                        reason: "이 섹션은 스펙의 완전성을 위해 필요합니다.".to_string(),
                        expected_effect: Some("스펙의 품질과 완전성이 향상됩니다.".to_string()),
                        alternatives: vec![],
                    },
                    auto_fixable: true,
                });
            }
        }

        // 검증 기준 구체성 검사
        if content.contains("## 검증 기준") {
            let validation_section = content.split("## 검증 기준")
                .nth(1)
                .and_then(|s| s.split("##").next())
                .unwrap_or("");

            if validation_section.lines().count() < 3 {
                issues.push(FixIssue {
                    id: "validation_too_brief".to_string(),
                    issue_type: FixIssueType::MissingValidationCriteria,
                    severity: FixSeverity::Warning,
                    line: None,
                    requirement_id: None,
                    title: "검증 기준 부족".to_string(),
                    description: "검증 기준이 너무 간단합니다. 구체적인 기준을 추가하세요.".to_string(),
                    original_content: Some(validation_section.to_string()),
                    suggestion: FixSuggestion {
                        content: "- [ ] 단위 테스트 통과\n- [ ] 통합 테스트 통과\n- [ ] 사용자 승인".to_string(),
                        reason: "구체적인 검증 기준은 테스트 작성을 돕습니다.".to_string(),
                        expected_effect: Some("테스트 계획 수립이 용이해집니다.".to_string()),
                        alternatives: vec![],
                    },
                    auto_fixable: false,
                });
            }
        }

        issues
    }

    /// THE 누락 검사 (SYSTEM SHALL → THE SYSTEM SHALL)
    fn check_missing_the(&self, spec_id: &str, lines: &[&str]) -> Vec<FixIssue> {
        let mut issues = Vec::new();

        for (idx, line) in lines.iter().enumerate() {
            // "SYSTEM SHALL"이 있는데 앞에 "THE"가 없는 경우
            if self.system_shall_pattern.is_match(line) {
                // 이미 "THE SYSTEM SHALL"이 있는지 확인
                if !line.to_uppercase().contains("THE SYSTEM SHALL") {
                    let fixed = self.system_shall_pattern.replace_all(line, "THE SYSTEM SHALL");
                    issues.push(FixIssue {
                        id: format!("missing_the_{}", idx),
                        issue_type: FixIssueType::MissingThe,
                        severity: FixSeverity::Warning,
                        line: Some(idx + 1),
                        requirement_id: None,
                        title: "THE 누락".to_string(),
                        description: "SYSTEM SHALL 앞에 THE가 누락되었습니다.".to_string(),
                        original_content: Some(line.to_string()),
                        suggestion: FixSuggestion {
                            content: fixed.to_string(),
                            reason: "EARS 형식에서는 'THE SYSTEM SHALL'을 사용합니다.".to_string(),
                            expected_effect: Some("표준 EARS 형식 준수".to_string()),
                            alternatives: vec![],
                        },
                        auto_fixable: true,
                    });
                }
            }
        }

        issues
    }

    /// SHALL 뒤 키워드 누락 검사 (SHALL respond → SHALL respond (MUST))
    fn check_shall_without_keyword(&self, spec_id: &str, lines: &[&str]) -> Vec<FixIssue> {
        let mut issues = Vec::new();

        for (idx, line) in lines.iter().enumerate() {
            // SHALL 다음에 동사가 오는데 (MUST/SHOULD/MAY)가 없는 경우
            if let Some(caps) = self.shall_without_keyword_pattern.captures(line) {
                let verb = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                // 일반적인 동사인지 확인 (불용어 제외)
                let common_verbs = ["be", "is", "are", "was", "were", "have", "has", "do", "does"];
                if !common_verbs.contains(&verb.to_lowercase().as_str()) && verb.len() > 2 {
                    // 이미 괄호 안에 키워드가 있는지 확인
                    if !line.contains("(MUST)") && !line.contains("(SHOULD)") && !line.contains("(MAY)") {
                        let original = caps.get(0).map(|m| m.as_str()).unwrap_or("");
                        let fixed = format!("{} (MUST)", original);
                        issues.push(FixIssue {
                            id: format!("missing_keyword_{}", idx),
                            issue_type: FixIssueType::MissingRfcKeywordAfterShall,
                            severity: FixSeverity::Warning,
                            line: Some(idx + 1),
                            requirement_id: None,
                            title: "RFC 2119 키워드 누락".to_string(),
                            description: format!("SHALL '{}' 뒤에 (MUST/SHOULD/MAY) 키워드가 누락되었습니다.", verb),
                            original_content: Some(line.to_string()),
                            suggestion: FixSuggestion {
                                content: line.replace(original, &fixed),
                                reason: "RFC 2119에 따르면 SHALL 뒤에 의무 수준을 명시해야 합니다.".to_string(),
                                expected_effect: Some("요구사항의 의무 수준 명확화".to_string()),
                                alternatives: vec![
                                    FixAlternative {
                                        id: "must".to_string(),
                                        content: line.replace(original, &format!("{} (MUST)", original)),
                                        description: "필수 요구사항 (MVP/Core)".to_string(),
                                    },
                                    FixAlternative {
                                        id: "should".to_string(),
                                        content: line.replace(original, &format!("{} (SHOULD)", original)),
                                        description: "권장 요구사항 (Product)".to_string(),
                                    },
                                    FixAlternative {
                                        id: "may".to_string(),
                                        content: line.replace(original, &format!("{} (MAY)", original)),
                                        description: "선택 요구사항 (RFP)".to_string(),
                                    },
                                ],
                            },
                            auto_fixable: true,
                        });
                    }
                }
            }
        }

        issues
    }

    /// EARS 형식 제안 생성
    fn generate_ears_suggestion(&self, content: &str) -> String {
        // 간단한 EARS 변환 시도
        if content.contains("만약") || content.contains("when") || content.contains("if") {
            format!("WHEN {} THE SYSTEM SHALL {}", "[조건]", "[행위]")
        } else {
            format!("THE SYSTEM SHALL {}", content)
        }
    }

    /// 구체적 용어 제안 생성
    fn concrete_term_suggestion(&self, term: &str) -> String {
        match term {
            "빠르게" | "quickly" => "3초 이내에 / 100ms 이내에".to_string(),
            "적절히" | "appropriately" => "표준에 따라 / 사전 정의된 규칙에 따라".to_string(),
            "효율적으로" | "efficiently" => "CPU 사용률 80% 미만 / 메모리 사용량 100MB 미만".to_string(),
            "사용자 친화적" | "user-friendly" => "3클릭 이내 완료 / 화면 표시 가이드라인 준수".to_string(),
            "간단히" | "simply" => "단계별 가이드 제공 / 기본 설정으로 동작".to_string(),
            _ => format!("[구체적인 수치로 변경 필요: {}]", term),
        }
    }

    /// 분석 결과 생성
    pub fn create_analysis(&self, spec_id: &str, issues: &[FixIssue]) -> FixAnalysis {
        use std::collections::HashMap;

        let mut by_severity = HashMap::new();
        let mut by_type = HashMap::new();

        for issue in issues {
            *by_severity.entry(format!("{:?}", issue.severity)).or_insert(0) += 1;
            *by_type.entry(format!("{:?}", issue.issue_type)).or_insert(0) += 1;
        }

        let auto_fixable_count = issues.iter().filter(|i| i.auto_fixable).count();
        let estimated_time = auto_fixable_count * 2 + (issues.len() - auto_fixable_count) * 10;

        FixAnalysis {
            spec_id: spec_id.to_string(),
            total_issues: issues.len(),
            auto_fixable_count,
            by_severity,
            by_type,
            estimated_time_minutes: estimated_time,
        }
    }
}

impl Default for FixEngine {
    fn default() -> Self {
        Self::new().expect("FixEngine 생성 실패")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let engine = FixEngine::new();
        assert!(engine.is_ok());
    }

    #[test]
    fn test_rfc_keyword_detection() {
        let engine = FixEngine::new().unwrap();
        let content = "the system must do something";
        let issues = engine.check_rfc_keywords("test", &content.lines().collect());
        assert!(!issues.is_empty());
    }

    #[test]
    fn test_ears_pattern() {
        let engine = FixEngine::new().unwrap();
        assert!(engine.ears_pattern.is_match("WHEN user clicks THE SYSTEM SHALL respond"));
    }

    #[test]
    fn test_missing_the_detection() {
        let engine = FixEngine::new().unwrap();
        let content = "SYSTEM SHALL respond to user";
        let issues = engine.check_missing_the("test", &content.lines().collect());
        assert!(!issues.is_empty());
        assert!(issues[0].auto_fixable);
        assert!(issues[0].suggestion.content.contains("THE SYSTEM SHALL"));
    }

    #[test]
    fn test_missing_the_not_triggered_when_present() {
        let engine = FixEngine::new().unwrap();
        let content = "THE SYSTEM SHALL respond (MUST)";
        let issues = engine.check_missing_the("test", &content.lines().collect());
        assert!(issues.is_empty());
    }

    #[test]
    fn test_shall_without_keyword_detection() {
        let engine = FixEngine::new().unwrap();
        let content = "THE SYSTEM SHALL respond to user requests";
        let issues = engine.check_shall_without_keyword("test", &content.lines().collect());
        assert!(!issues.is_empty());
        assert!(issues[0].auto_fixable);
        assert!(issues[0].suggestion.content.contains("(MUST)"));
    }

    #[test]
    fn test_shall_with_keyword_not_triggered() {
        let engine = FixEngine::new().unwrap();
        let content = "THE SYSTEM SHALL respond (MUST)";
        let issues = engine.check_shall_without_keyword("test", &content.lines().collect());
        assert!(issues.is_empty());
    }

    #[test]
    fn test_auto_fix_integration() {
        let engine = FixEngine::new().unwrap();
        let content = r#"
### G-SFR-001: User Authentication

SYSTEM SHALL authenticate users
THE SYSTEM SHALL process requests
"#;
        let issues = engine.analyze("test", content);
        // Should detect: missing THE, missing keyword after SHALL
        let auto_fixable: Vec<_> = issues.iter().filter(|i| i.auto_fixable).collect();
        assert!(!auto_fixable.is_empty(), "Should have auto-fixable issues");
    }
}
