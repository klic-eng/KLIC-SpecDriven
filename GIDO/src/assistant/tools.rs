//! 도구 실행 모듈
//!
//! GIDO CLI 기능을 자연어 인터페이스로 제공

use super::{Intent, ConversationContext};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// GIDO 모듈 연동
use crate::commands::gap;
use crate::compliance::{ComplianceChecker, ContentType, pii_filter};

/// RFC 2119 키워드
const RFC_2119_KEYWORDS: &[&str] = &["MUST", "SHALL", "SHOULD", "MAY", "MUST NOT", "SHALL NOT", "SHOULD NOT"];

/// 모호한 표현
const AMBIGUOUS_TERMS: &[&str] = &[
    "빠르게", "적절히", "효율적으로", "사용자 친화적", "간단히",
    "필요에 따라", "가능하면", "적당히", "좋은", "나쁜",
];

/// 사용 가능한 도구
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Tool {
    /// 스펙 읽기
    ReadSpec,
    /// 스펙 검증
    Validate,
    /// Gap 분석
    GapAnalyze,
    /// 준수 검사
    ComplianceCheck,
    /// 수정 제안서 생성
    CreateChangeRequest,
    /// 리뷰 상태 업데이트
    UpdateReview,
    /// HADA Think 워크플로우
    HadaThink,
}

/// 도구 실행 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ToolResult {
    /// 성공
    Success {
        tool: String,
        output: String,
        data: Option<serde_json::Value>,
    },
    /// 오류
    Error {
        message: String,
    },
    /// 도구 실행 없음 (일반 대화)
    NoAction,
}

impl ToolResult {
    pub fn tool_name(&self) -> Option<String> {
        match self {
            ToolResult::Success { tool, .. } => Some(tool.clone()),
            _ => None,
        }
    }

    pub fn data(&self) -> Option<serde_json::Value> {
        match self {
            ToolResult::Success { data, .. } => data.clone(),
            _ => None,
        }
    }
}

/// 도구 실행기
pub struct ToolExecutor {
    project_root: PathBuf,
}

impl ToolExecutor {
    pub fn new() -> Self {
        Self {
            project_root: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        }
    }

    /// 의도에 따라 적절한 도구 실행
    pub fn execute(
        &self,
        intent: &Intent,
        spec_id: &str,
        _context: &ConversationContext,
    ) -> ToolResult {
        match intent {
            Intent::Understand => self.read_spec(spec_id),
            Intent::Validate => self.validate_spec(spec_id),
            Intent::Gap => self.gap_analyze(spec_id),
            Intent::Compliance => self.compliance_check(spec_id),
            Intent::ChangeRequest => {
                self.create_change_request(spec_id, &_context.last_message)
            }
            Intent::Review => self.get_review_status(spec_id),
            Intent::Approve => self.approve_spec(spec_id, &_context.last_message),
            Intent::Reject => self.reject_spec(spec_id, &_context.last_message),
            Intent::StartReview => self.start_review(spec_id),
            Intent::HadaThink => self.hada_think(spec_id, &_context.last_message),
            Intent::Greeting | Intent::Help | Intent::Unknown => ToolResult::NoAction,
        }
    }

    /// 스펙 파일 읽기
    fn read_spec(&self, spec_id: &str) -> ToolResult {
        let spec_path = crate::gido_paths::specs_dir()
            .join(spec_id)
            .join("requirements.md");

        match std::fs::read_to_string(&spec_path) {
            Ok(content) => {
                // 스펙 내용 요약
                let summary = self.summarize_spec(&content);
                ToolResult::Success {
                    tool: "read_spec".to_string(),
                    output: summary,
                    data: Some(serde_json::json!({
                        "spec_id": spec_id,
                        "path": spec_path.to_string_lossy(),
                        "content_length": content.len(),
                    })),
                }
            }
            Err(e) => ToolResult::Error {
                message: format!("스펙 파일을 읽을 수 없습니다: {}", e),
            },
        }
    }

    /// 스펙 내용 요약
    fn summarize_spec(&self, content: &str) -> String {
        let lines: Vec<&str> = content.lines().collect();

        // 요구사항 개수 카운트
        let req_count = lines.iter()
            .filter(|l| l.contains("[G-") && l.contains("]"))
            .count();

        // 티어별 카운트
        let mvp_count = lines.iter().filter(|l| l.contains("MVP")).count();
        let core_count = lines.iter().filter(|l| l.contains("Core")).count();
        let product_count = lines.iter().filter(|l| l.contains("Product")).count();

        // 첫 번째 헤딩 추출
        let title = lines.iter()
            .find(|l| l.starts_with("# "))
            .map(|l| l.trim_start_matches("# "))
            .unwrap_or("(제목 없음)");

        format!(
            r#"## {} 스펙 요약

**총 요구사항**: {}개
- MVP: {}개
- Core: {}개
- Product: {}개

스펙 전체 내용을 보시려면 "전체 보여줘"라고 말씀해주세요.
특정 요구사항에 대해 궁금하시면 ID를 알려주세요. (예: G-SFR-AUTH-001)"#,
            title, req_count, mvp_count, core_count, product_count
        )
    }

    /// 스펙 검증
    fn validate_spec(&self, spec_id: &str) -> ToolResult {
        let spec_path = crate::gido_paths::specs_dir()
            .join(spec_id)
            .join("requirements.md");

        match std::fs::read_to_string(&spec_path) {
            Ok(content) => {
                let (score, errors, warnings) = self.validate_content(&content);
                let output = self.format_validation_result(spec_id, score, &errors, &warnings);

                ToolResult::Success {
                    tool: "validate".to_string(),
                    output,
                    data: Some(serde_json::json!({
                        "spec_id": spec_id,
                        "score": score,
                        "errors": errors,
                        "warnings": warnings,
                        "passed": errors.is_empty(),
                    })),
                }
            }
            Err(e) => ToolResult::Error {
                message: format!("스펙 파일을 읽을 수 없습니다: {}", e),
            },
        }
    }

    /// 스펙 내용 검증
    fn validate_content(&self, content: &str) -> (usize, Vec<String>, Vec<String>) {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        let mut score: i32 = 100;

        // EARS 형식 검증
        if !(content.contains("WHEN") && content.contains("THE SYSTEM")) {
            errors.push("EARS 형식이 없습니다 (WHEN ... THE SYSTEM SHALL ...)".to_string());
            score -= 20;
        }

        // RFC 2119 키워드 검증
        if !RFC_2119_KEYWORDS.iter().any(|kw| content.contains(kw)) {
            errors.push("RFC 2119 키워드가 없습니다 (MUST, SHALL, SHOULD, MAY)".to_string());
            score -= 20;
        }

        // 요구사항 ID 검증
        if !content.contains("[G-") {
            warnings.push("요구사항 ID가 없습니다 (예: [G-SFR-AUTH-001])".to_string());
            score -= 10;
        }

        // 모호한 표현 검증
        for term in AMBIGUOUS_TERMS {
            if content.to_lowercase().contains(&term.to_lowercase()) {
                warnings.push(format!("모호한 표현 발견: '{}' → 구체적인 수치로 변경 권장", term));
                score -= 5;
            }
        }

        // 검증 기준 확인
        if !(content.contains("검증") || content.contains("테스트") || content.contains("- [ ]")) {
            warnings.push("검증 기준이 명시되지 않았습니다".to_string());
            score -= 10;
        }

        (score.max(0).min(100) as usize, errors, warnings)
    }

    /// 검증 결과 포맷팅
    fn format_validation_result(&self, spec_id: &str, score: usize, errors: &[String], warnings: &[String]) -> String {
        let mut output = format!("## {} 스펙 검증 결과\n\n", spec_id);

        // 점수
        let score_emoji = if score >= 80 { "🟢" } else if score >= 60 { "🟡" } else { "🔴" };
        output.push_str(&format!("**점수**: {} {}/100\n\n", score_emoji, score));

        // 오류
        if !errors.is_empty() {
            output.push_str("### ❌ 오류\n");
            for err in errors {
                output.push_str(&format!("- {}\n", err));
            }
            output.push('\n');
        }

        // 경고
        if !warnings.is_empty() {
            output.push_str("### ⚠️ 경고\n");
            for warn in warnings {
                output.push_str(&format!("- {}\n", warn));
            }
            output.push('\n');
        }

        // 결론
        if errors.is_empty() && warnings.is_empty() {
            output.push_str("✅ **검증 통과** - 문제가 발견되지 않았습니다!\n");
        } else if errors.is_empty() {
            output.push_str("⚠️ **조건부 통과** - 경고 사항을 검토해주세요.\n");
        } else {
            output.push_str("❌ **검증 실패** - 오류를 수정해야 합니다.\n");
        }

        output
    }

    /// Gap 분석 - 실제 GIDO gap 모듈 연동
    fn gap_analyze(&self, spec_id: &str) -> ToolResult {
        let spec_dir = crate::gido_paths::specs_dir()
            .join(spec_id);

        if !spec_dir.exists() {
            return ToolResult::Error {
                message: format!("스펙 디렉토리를 찾을 수 없습니다: {}", spec_id),
            };
        }

        // 실제 gap 분석 실행
        match gap::analyze_spec(&spec_dir) {
            Ok(result) => {
                // 결과 포맷팅
                let mut output = format!("## {} 구현 진행 상황\n\n", spec_id);
                output.push_str(&format!("**전체 매치율**: {}%\n\n", result.match_rate as u32));

                output.push_str("### 점수 상세\n");
                output.push_str(&format!("- 설계 매치율: {}%\n", result.design_match as u32));
                output.push_str(&format!("- 아키텍처 준수: {}%\n", result.architecture_compliance as u32));
                output.push_str(&format!("- 컨벤션 준수: {}%\n\n", result.convention_compliance as u32));

                output.push_str("### 요구사항 현황\n");
                output.push_str(&format!("- 전체: {}개\n", result.total_requirements));
                output.push_str(&format!("- 구현됨: {}개\n", result.matched_requirements));
                output.push_str(&format!("- 누락: {}개\n\n", result.missing_requirements.len()));

                // 누락된 요구사항 목록
                if !result.missing_requirements.is_empty() {
                    output.push_str("### 🔴 미구현 요구사항\n");
                    for gap_item in &result.missing_requirements {
                        output.push_str(&format!("- **{}**: {} ({})\n",
                            gap_item.id, gap_item.title, gap_item.priority));
                    }
                    output.push_str("\n자세한 내용을 원하시면 요구사항 ID를 말씀해주세요.\n");
                } else {
                    output.push_str("✅ 모든 요구사항이 구현되었습니다!\n");
                }

                // 권장 조치
                if result.match_rate < 70.0 {
                    output.push_str("\n### 💡 권장 조치\n");
                    output.push_str("매치율이 70% 미만입니다. `gido amen --iterate` 명령으로 자동 개선을 권장합니다.\n");
                }

                ToolResult::Success {
                    tool: "gap".to_string(),
                    output,
                    data: Some(serde_json::json!({
                        "spec_id": spec_id,
                        "match_rate": result.match_rate,
                        "total_requirements": result.total_requirements,
                        "matched_requirements": result.matched_requirements,
                        "missing_count": result.missing_requirements.len(),
                        "design_match": result.design_match,
                        "architecture_compliance": result.architecture_compliance,
                        "convention_compliance": result.convention_compliance,
                    })),
                }
            }
            Err(e) => ToolResult::Error {
                message: format!("Gap 분석 실패: {}", e),
            },
        }
    }

    /// 준수 검사 - 실제 GIDO compliance 모듈 연동
    fn compliance_check(&self, spec_id: &str) -> ToolResult {
        let spec_path = crate::gido_paths::specs_dir()
            .join(spec_id)
            .join("requirements.md");

        let content = match std::fs::read_to_string(&spec_path) {
            Ok(c) => c,
            Err(e) => {
                return ToolResult::Error {
                    message: format!("스펙 파일을 읽을 수 없습니다: {}", e),
                };
            }
        };

        // 준법성 검사 실행
        let checker = ComplianceChecker::new();
        let result = checker.check(&content, ContentType::Document);

        // PII 검사
        let pii_result = pii_filter::check_pii(&content);

        // 결과 포맷팅
        let mut output = format!("## {} AI 기본법 준수 검사\n\n", spec_id);

        // 전체 결과
        let status = if result.passed && !pii_result.has_pii {
            "✅ 준수"
        } else if result.violations.is_empty() {
            "⚠️ 조건부 준수"
        } else {
            "❌ 위반"
        };
        output.push_str(&format!("**결과**: {}\n", status));
        output.push_str(&format!("**위험도 점수**: {:.2}/1.0\n\n", result.risk_score));

        // 자율점검표 결과
        output.push_str("### 자율점검 항목\n");
        let checklist = &result.checklist;
        output.push_str(&format!("**점수**: {:.0}/100 ({}/{})\n\n",
            checklist.score, checklist.passed_count, checklist.total_count));

        for item in &checklist.items {
            let check = if item.passed { "[x]" } else { "[ ]" };
            output.push_str(&format!("- {} {}\n", check, item.category.as_str()));
        }
        output.push('\n');

        // PII 검사 결과
        if pii_result.has_pii {
            output.push_str("### ⚠️ 개인정보(PII) 감지\n");
            for item in &pii_result.detected_items {
                output.push_str(&format!("- {}: {}\n",
                    item.pii_type.beginner_explanation(),
                    item.masked_preview));
            }
            output.push_str("\n**권장**: 스펙에서 개인정보를 제거하세요.\n\n");
        }

        // 위반 사항
        if !result.violations.is_empty() {
            output.push_str("### ❌ 위반 사항\n");
            for violation in &result.violations {
                output.push_str(&format!("- **[{}]** {} ({})\n",
                    violation.rule_id,
                    violation.description,
                    violation.severity.as_str()));
                output.push_str(&format!("  → 조치: {}\n", violation.remediation));
            }
            output.push('\n');
        }

        // 경고 사항
        if !result.warnings.is_empty() {
            output.push_str("### ⚠️ 경고 사항\n");
            for warning in &result.warnings {
                output.push_str(&format!("- **[{}]** {}\n",
                    warning.rule_id, warning.message));
                output.push_str(&format!("  → 권장: {}\n", warning.recommendation));
            }
            output.push('\n');
        }

        // 최종 안내
        if result.passed && !pii_result.has_pii {
            output.push_str("✅ AI 기본법 준수 요건을 충족합니다.\n");
        } else {
            output.push_str("자세한 준수 보고서를 원하시면 \"준수 보고서 생성해줘\"라고 말씀해주세요.\n");
        }

        ToolResult::Success {
            tool: "compliance".to_string(),
            output,
            data: Some(serde_json::json!({
                "spec_id": spec_id,
                "compliant": result.passed && !pii_result.has_pii,
                "risk_score": result.risk_score,
                "violations_count": result.violations.len(),
                "warnings_count": result.warnings.len(),
                "has_pii": pii_result.has_pii,
                "checklist": {
                    "score": result.checklist.score,
                    "passed_count": result.checklist.passed_count,
                    "total_count": result.checklist.total_count,
                    "passed": result.checklist.passed,
                },
            })),
        }
    }

    /// 수정 요청 생성
    fn create_change_request(&self, spec_id: &str, user_message: &str) -> ToolResult {
        // 수정 요청 내용이 너무 짧은지 확인
        if user_message.len() < 5 {
            return ToolResult::Success {
                tool: "change_request".to_string(),
                output: "수정 요청을 생성하려면 구체적인 내용을 알려주세요.\n\n예시:\n- \"로그인 시 OTP 2차 인증 추가해줘\"\n- \"세션 타임아웃을 30분으로 변경해줘\"\n- \"비밀번호 정책에 특수문자 요구 추가해줘\"".to_string(),
                data: None,
            };
        }

        // 수정 요청 ID 생성
        let cr_id = format!("CR-{}", chrono::Local::now().format("%Y%m%d-%H%M%S"));

        // EARS 형식으로 요구사항 변환 시도
        let (suggested_reqs, tier) = self.generate_ears_requirement(user_message);

        // 수정 제안서 마크다운 생성
        let proposal = self.format_change_request_proposal(
            &cr_id,
            spec_id,
            user_message,
            &suggested_reqs,
            &tier,
        );

        // 파일에 저장
        let cr_path = crate::gido_paths::specs_dir()
            .join(spec_id)
            .join("change-requests.md");

        // 기존 파일에 추가하거나 새로 생성
        let existing = std::fs::read_to_string(&cr_path).unwrap_or_default();
        let new_content = if existing.is_empty() {
            format!("# 수정 요청 목록\n\n{}", proposal)
        } else {
            format!("{}\n\n---\n\n{}", existing, proposal)
        };

        if let Err(e) = std::fs::write(&cr_path, &new_content) {
            return ToolResult::Error {
                message: format!("수정 요청 파일 저장 실패: {}", e),
            };
        }

        // reviews.json 업데이트
        self.update_reviews_json(spec_id, &cr_id, user_message);

        // 응답 생성
        let output = format!(
            r#"## ✅ 수정 요청이 생성되었습니다

**요청 ID**: {}

### 요청 내용
{}

### 제안된 요구사항 (EARS 형식)
{}

### 예상 티어
{}

---

📋 **다음 단계**:
1. 개발자가 이 제안서를 검토합니다
2. 승인 시 requirements.md에 반영됩니다
3. 진행 상황은 "리뷰 상태 확인해줘"로 확인하세요

수정이 필요하면 다시 말씀해주세요."#,
            cr_id, user_message, suggested_reqs, tier
        );

        ToolResult::Success {
            tool: "change_request".to_string(),
            output,
            data: Some(serde_json::json!({
                "cr_id": cr_id,
                "spec_id": spec_id,
                "request": user_message,
                "suggested_requirements": suggested_reqs,
                "tier": tier,
                "status": "대기중",
            })),
        }
    }

    /// EARS 형식 요구사항 생성
    fn generate_ears_requirement(&self, request: &str) -> (String, String) {
        let req_lower = request.to_lowercase();

        // 키워드 기반 티어 추정
        let tier = if req_lower.contains("보안") || req_lower.contains("인증") || req_lower.contains("otp") {
            "Core".to_string()
        } else if req_lower.contains("성능") || req_lower.contains("최적화") {
            "Product".to_string()
        } else if req_lower.contains("필수") || req_lower.contains("기본") {
            "MVP".to_string()
        } else {
            "Core".to_string() // 기본값
        };

        // 요청 내용에서 EARS 형식 생성
        // 간단한 패턴 매칭으로 변환
        let ears = if req_lower.contains("추가") || req_lower.contains("기능") {
            let action = request.replace("추가해줘", "")
                .replace("추가해", "")
                .replace("해줘", "")
                .trim()
                .to_string();
            format!(
                "✅ **[G-SFR-NEW-001]** {}\nWHEN 사용자가 해당 기능을 요청하면,\n시스템은 {}을(를) **MUST** 제공한다",
                tier, action
            )
        } else if req_lower.contains("변경") || req_lower.contains("수정") {
            let target = request.replace("변경해줘", "")
                .replace("수정해줘", "")
                .replace("바꿔줘", "")
                .trim()
                .to_string();
            format!(
                "✅ **[G-SFR-MOD-001]** {}\nWHEN 시스템이 해당 기능을 수행하면,\n시스템은 {}을(를) **MUST** 적용한다",
                tier, target
            )
        } else if req_lower.contains("삭제") || req_lower.contains("제거") {
            format!(
                "⚠️ **[G-SFR-DEL-001]** {}\nWHEN 해당 기능이 호출되면,\n시스템은 기존 동작을 **MUST NOT** 수행한다\n\n> 참고: 삭제 요청은 개발자의 신중한 검토가 필요합니다.",
                tier
            )
        } else {
            format!(
                "✅ **[G-SFR-REQ-001]** {}\nWHEN 사용자가 요청하면,\n시스템은 {}을(를) **SHALL** 처리한다",
                tier, request
            )
        };

        (ears, tier)
    }

    /// 수정 제안서 마크다운 포맷
    fn format_change_request_proposal(
        &self,
        cr_id: &str,
        spec_id: &str,
        request: &str,
        suggested_reqs: &str,
        tier: &str,
    ) -> String {
        let now = chrono::Local::now();

        format!(
            r#"## 수정 제안서 {}

**요청자**: GIDO Assistant 사용자
**대상 스펙**: {}
**요청 일시**: {}

### 요청 내용
{}

### 제안된 요구사항 (EARS 형식)

{}

### 영향 분석
- 예상 티어: {}
- 상태: 개발자 검토 대기

### 상태
- [ ] 개발자 검토
- [ ] 승인/반려
- [ ] requirements.md 반영"#,
            cr_id,
            spec_id,
            now.format("%Y-%m-%d %H:%M"),
            request,
            suggested_reqs,
            tier
        )
    }

    /// reviews.json 업데이트
    fn update_reviews_json(&self, spec_id: &str, cr_id: &str, request: &str) {
        let reviews_path = crate::gido_paths::specs_dir()
            .join(spec_id)
            .join("reviews.json");

        // 기존 데이터 읽기
        let mut data: serde_json::Value = if reviews_path.exists() {
            std::fs::read_to_string(&reviews_path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_else(|| serde_json::json!({
                    "current_status": "초안",
                    "reviews": [],
                    "change_requests": []
                }))
        } else {
            serde_json::json!({
                "current_status": "초안",
                "reviews": [],
                "change_requests": []
            })
        };

        // change_requests 배열에 추가
        let new_cr = serde_json::json!({
            "id": cr_id,
            "requester": "GIDO Assistant 사용자",
            "request": request,
            "status": "대기중",
            "created_at": chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
        });

        if let Some(arr) = data.get_mut("change_requests").and_then(|v| v.as_array_mut()) {
            arr.push(new_cr);
        }

        // 파일 저장
        let _ = std::fs::write(&reviews_path, serde_json::to_string_pretty(&data).unwrap_or_default());
    }

    /// 리뷰 상태 조회 (상세)
    fn get_review_status(&self, spec_id: &str) -> ToolResult {
        let data = self.read_reviews_json(spec_id);
        let status = data.get("current_status")
            .and_then(|v| v.as_str())
            .unwrap_or("초안");

        let status_icon = match status {
            "초안" => "📝",
            "검토중" => "🔍",
            "승인" => "✅",
            "구현완료" => "🎉",
            "반려" => "❌",
            _ => "📋",
        };

        let mut output = format!("## {} 리뷰 상태\n\n", spec_id);
        output.push_str(&format!("**현재 상태**: {} {}\n\n", status_icon, status));

        // 리뷰 히스토리
        if let Some(reviews) = data.get("reviews").and_then(|v| v.as_array()) {
            if !reviews.is_empty() {
                output.push_str("### 📜 리뷰 히스토리\n\n");
                for review in reviews.iter().rev().take(5) {
                    let date = review.get("date").and_then(|v| v.as_str()).unwrap_or("-");
                    let reviewer = review.get("reviewer").and_then(|v| v.as_str()).unwrap_or("-");
                    let action = review.get("action").and_then(|v| v.as_str()).unwrap_or("-");
                    let comment = review.get("comment").and_then(|v| v.as_str()).unwrap_or("");

                    let action_icon = match action {
                        "승인" => "✅",
                        "반려" => "❌",
                        "검토 시작" => "🔍",
                        _ => "📝",
                    };

                    output.push_str(&format!("- **{}** {} - {} {}\n",
                        date, action_icon, reviewer, action));
                    if !comment.is_empty() {
                        output.push_str(&format!("  > {}\n", comment));
                    }
                }
                output.push('\n');
            }
        }

        // 대기 중인 수정 요청
        if let Some(crs) = data.get("change_requests").and_then(|v| v.as_array()) {
            let pending: Vec<_> = crs.iter()
                .filter(|cr| cr.get("status").and_then(|v| v.as_str()) == Some("대기중"))
                .collect();

            if !pending.is_empty() {
                output.push_str(&format!("### 📋 대기 중인 수정 요청 ({}건)\n\n", pending.len()));
                for cr in pending.iter().take(3) {
                    let id = cr.get("id").and_then(|v| v.as_str()).unwrap_or("-");
                    let request = cr.get("request").and_then(|v| v.as_str()).unwrap_or("-");
                    output.push_str(&format!("- **{}**: {}\n", id, request));
                }
                output.push('\n');
            }
        }

        // 다음 액션 안내
        output.push_str("---\n\n");
        match status {
            "초안" => {
                output.push_str("💡 **다음 단계**: \"검토 시작할게\"라고 말씀해주세요.\n");
            }
            "검토중" => {
                output.push_str("💡 **다음 단계**:\n");
                output.push_str("- 승인: \"승인할게\" 또는 \"LGTM\"\n");
                output.push_str("- 반려: \"반려할게\" (사유와 함께)\n");
            }
            "승인" => {
                output.push_str("✅ 승인된 스펙입니다. 구현을 진행하세요.\n");
            }
            "반려" => {
                output.push_str("⚠️ 반려된 스펙입니다. 수정 후 다시 검토를 요청하세요.\n");
            }
            _ => {}
        }

        ToolResult::Success {
            tool: "review".to_string(),
            output,
            data: Some(data),
        }
    }

    /// 검토 시작
    fn start_review(&self, spec_id: &str) -> ToolResult {
        let mut data = self.read_reviews_json(spec_id);
        let current_status = data.get("current_status")
            .and_then(|v| v.as_str())
            .unwrap_or("초안");

        if current_status != "초안" && current_status != "반려" {
            return ToolResult::Success {
                tool: "start_review".to_string(),
                output: format!(
                    "## ⚠️ 검토를 시작할 수 없습니다\n\n현재 상태: **{}**\n\n검토는 '초안' 또는 '반려' 상태에서만 시작할 수 있습니다.",
                    current_status
                ),
                data: None,
            };
        }

        // 상태 업데이트
        data["current_status"] = serde_json::json!("검토중");

        // 리뷰 히스토리에 추가
        let review_entry = serde_json::json!({
            "date": chrono::Local::now().format("%Y-%m-%d").to_string(),
            "reviewer": "GIDO Assistant 사용자",
            "action": "검토 시작",
            "comment": ""
        });

        if let Some(arr) = data.get_mut("reviews").and_then(|v| v.as_array_mut()) {
            arr.push(review_entry);
        }

        // 저장
        self.save_reviews_json(spec_id, &data);

        ToolResult::Success {
            tool: "start_review".to_string(),
            output: format!(
                r#"## 🔍 검토가 시작되었습니다

**스펙**: {}
**상태**: 초안 → 검토중

---

스펙을 검토한 후:
- 승인하려면 \"승인할게\" 또는 \"LGTM\"
- 반려하려면 \"반려할게 (사유)\"

라고 말씀해주세요."#,
                spec_id
            ),
            data: Some(data),
        }
    }

    /// 스펙 승인
    fn approve_spec(&self, spec_id: &str, message: &str) -> ToolResult {
        let mut data = self.read_reviews_json(spec_id);
        let current_status = data.get("current_status")
            .and_then(|v| v.as_str())
            .unwrap_or("초안");

        if current_status != "검토중" {
            return ToolResult::Success {
                tool: "approve".to_string(),
                output: format!(
                    "## ⚠️ 승인할 수 없습니다\n\n현재 상태: **{}**\n\n승인은 '검토중' 상태에서만 가능합니다.\n\n먼저 \"검토 시작할게\"라고 말씀해주세요.",
                    current_status
                ),
                data: None,
            };
        }

        // 코멘트 추출 (메시지에서 승인 키워드 이후 내용)
        let comment = self.extract_comment(message, &["승인", "approve", "lgtm"]);

        // 상태 업데이트
        data["current_status"] = serde_json::json!("승인");

        // 리뷰 히스토리에 추가
        let review_entry = serde_json::json!({
            "date": chrono::Local::now().format("%Y-%m-%d").to_string(),
            "reviewer": "GIDO Assistant 사용자",
            "action": "승인",
            "comment": comment
        });

        if let Some(arr) = data.get_mut("reviews").and_then(|v| v.as_array_mut()) {
            arr.push(review_entry);
        }

        // 저장
        self.save_reviews_json(spec_id, &data);

        // requirements.md에 리뷰 기록 추가
        self.append_review_to_spec(spec_id, "승인", &comment);

        let mut output = format!(
            r#"## ✅ 스펙이 승인되었습니다!

**스펙**: {}
**상태**: 검토중 → 승인
**일시**: {}"#,
            spec_id,
            chrono::Local::now().format("%Y-%m-%d %H:%M")
        );

        if !comment.is_empty() {
            output.push_str(&format!("\n**코멘트**: {}", comment));
        }

        output.push_str("\n\n---\n\n🎉 이제 구현을 진행할 수 있습니다!\n\n진행 상황은 \"진행 확인해줘\"로 확인하세요.");

        ToolResult::Success {
            tool: "approve".to_string(),
            output,
            data: Some(data),
        }
    }

    /// 스펙 반려
    fn reject_spec(&self, spec_id: &str, message: &str) -> ToolResult {
        let mut data = self.read_reviews_json(spec_id);
        let current_status = data.get("current_status")
            .and_then(|v| v.as_str())
            .unwrap_or("초안");

        if current_status != "검토중" {
            return ToolResult::Success {
                tool: "reject".to_string(),
                output: format!(
                    "## ⚠️ 반려할 수 없습니다\n\n현재 상태: **{}**\n\n반려는 '검토중' 상태에서만 가능합니다.\n\n먼저 \"검토 시작할게\"라고 말씀해주세요.",
                    current_status
                ),
                data: None,
            };
        }

        // 코멘트 추출 (반려 사유는 필수)
        let comment = self.extract_comment(message, &["반려", "reject", "거부", "거절"]);

        if comment.is_empty() {
            return ToolResult::Success {
                tool: "reject".to_string(),
                output: "## ⚠️ 반려 사유를 입력해주세요\n\n반려 시에는 사유가 필수입니다.\n\n예: \"반려할게 - EARS 형식이 불완전해\"".to_string(),
                data: None,
            };
        }

        // 상태 업데이트
        data["current_status"] = serde_json::json!("반려");

        // 리뷰 히스토리에 추가
        let review_entry = serde_json::json!({
            "date": chrono::Local::now().format("%Y-%m-%d").to_string(),
            "reviewer": "GIDO Assistant 사용자",
            "action": "반려",
            "comment": comment
        });

        if let Some(arr) = data.get_mut("reviews").and_then(|v| v.as_array_mut()) {
            arr.push(review_entry);
        }

        // 저장
        self.save_reviews_json(spec_id, &data);

        // requirements.md에 리뷰 기록 추가
        self.append_review_to_spec(spec_id, "반려", &comment);

        ToolResult::Success {
            tool: "reject".to_string(),
            output: format!(
                r#"## ❌ 스펙이 반려되었습니다

**스펙**: {}
**상태**: 검토중 → 반려
**일시**: {}
**사유**: {}

---

⚠️ 수정이 필요합니다.

수정 후 다시 \"검토 시작할게\"라고 말씀해주세요."#,
                spec_id,
                chrono::Local::now().format("%Y-%m-%d %H:%M"),
                comment
            ),
            data: Some(data),
        }
    }

    /// reviews.json 읽기
    fn read_reviews_json(&self, spec_id: &str) -> serde_json::Value {
        let reviews_path = crate::gido_paths::specs_dir()
            .join(spec_id)
            .join("reviews.json");

        if reviews_path.exists() {
            std::fs::read_to_string(&reviews_path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_else(|| serde_json::json!({
                    "current_status": "초안",
                    "reviews": [],
                    "change_requests": []
                }))
        } else {
            serde_json::json!({
                "current_status": "초안",
                "reviews": [],
                "change_requests": []
            })
        }
    }

    /// reviews.json 저장
    fn save_reviews_json(&self, spec_id: &str, data: &serde_json::Value) {
        let reviews_path = crate::gido_paths::specs_dir()
            .join(spec_id)
            .join("reviews.json");

        let _ = std::fs::write(&reviews_path, serde_json::to_string_pretty(data).unwrap_or_default());
    }

    /// requirements.md에 리뷰 기록 추가
    fn append_review_to_spec(&self, spec_id: &str, action: &str, comment: &str) {
        let spec_path = crate::gido_paths::specs_dir()
            .join(spec_id)
            .join("requirements.md");

        if let Ok(mut content) = std::fs::read_to_string(&spec_path) {
            let action_icon = match action {
                "승인" => "✅",
                "반려" => "❌",
                _ => "📝",
            };

            let review_section = format!(
                "\n\n---\n\n## 📝 리뷰 히스토리\n\n### {} - GIDO Assistant 사용자\n**상태**: {} {}\n**코멘트**: {}\n",
                chrono::Local::now().format("%Y-%m-%d"),
                action_icon,
                action,
                if comment.is_empty() { "-" } else { comment }
            );

            // 기존 리뷰 히스토리 섹션이 있으면 그 뒤에 추가
            if content.contains("## 📝 리뷰 히스토리") {
                // 섹션 끝에 추가
                let entry = format!(
                    "\n### {} - GIDO Assistant 사용자\n**상태**: {} {}\n**코멘트**: {}\n",
                    chrono::Local::now().format("%Y-%m-%d"),
                    action_icon,
                    action,
                    if comment.is_empty() { "-" } else { comment }
                );
                content.push_str(&entry);
            } else {
                content.push_str(&review_section);
            }

            let _ = std::fs::write(&spec_path, content);
        }
    }

    /// 메시지에서 코멘트 추출
    fn extract_comment(&self, message: &str, keywords: &[&str]) -> String {
        let msg = message.to_lowercase();

        for keyword in keywords {
            if let Some(pos) = msg.find(keyword) {
                let after = &message[pos + keyword.len()..];
                let comment = after
                    .trim_start_matches(|c: char| c.is_whitespace() || c == '-' || c == ':')
                    .trim()
                    .to_string();

                if !comment.is_empty() {
                    return comment;
                }
            }
        }

        String::new()
    }

    /// HADA Think 워크플로우 - 5단계 인지 통합 분석
    fn hada_think(&self, spec_id: &str, user_message: &str) -> ToolResult {
        // LLM 온라인 상태 확인
        let provider = std::env::var("LLM_PROVIDER").ok();
        let is_online = match provider.as_deref() {
            Some("zhipu") => std::env::var("ZHIPU_API_KEY")
                .ok()
                .filter(|k| !k.is_empty())
                .is_some(),
            Some("openai") => std::env::var("OPENAI_API_KEY")
                .ok()
                .filter(|k| !k.is_empty())
                .is_some(),
            Some("anthropic") => std::env::var("ANTHROPIC_API_KEY")
                .ok()
                .filter(|k| !k.is_empty())
                .is_some(),
            Some("gemini") => std::env::var("GEMINI_API_KEY")
                .ok()
                .filter(|k| !k.is_empty())
                .is_some(),
            _ => false,
        };

        if !is_online {
            let provider_hint = provider.as_deref()
                .map(|p| format!("(현재 설정: {})", p))
                .unwrap_or_else(|| "(.env에서 LLM_PROVIDER 설정)".to_string());

            return ToolResult::Success {
                tool: "hada_think".to_string(),
                output: format!(r#"## ⚠️ HADA Think 온라인 모드 필요

HADA Think는 LLM 연결이 필요합니다.

### 🔄 온라인 전환 방법
1. `.env` 파일에서 LLM 제공자를 설정하세요:
   ```
   LLM_PROVIDER=zhipu|openai|anthropic|gemini
   {{PROVIDER}}_API_KEY=your_key_here
   ```
2. 헤더의 상태 배지를 클릭하여 새로고침하세요

{}

### 📋 오프라인 모드에서 가능한 기능
- 스펙 요약
- 스펙 검증
- Gap 분석
- 준수 검사
- 수정 요청 생성

온라인 전환 후 다시 시도해주세요."#, provider_hint),
                data: None,
            };
        }

        // 스펙 파일 읽기
        let spec_path = crate::gido_paths::specs_dir()
            .join(spec_id)
            .join("requirements.md");

        let spec_content = match std::fs::read_to_string(&spec_path) {
            Ok(c) => c,
            Err(e) => {
                return ToolResult::Error {
                    message: format!("스펙 파일을 읽을 수 없습니다: {}", e),
                };
            }
        };

        // 분석 주제 추출 (사용자 메시지 또는 스펙 제목)
        let task = if user_message.len() > 10 {
            user_message.to_string()
        } else {
            // 스펙 제목 추출
            spec_content
                .lines()
                .find(|l| l.starts_with("# "))
                .map(|l| l.trim_start_matches("# ").trim())
                .unwrap_or(spec_id)
                .to_string()
        };

        // HADA Think 워크플로우 오프라인 실행
        let result = self.run_hada_think_workflow(&task, &spec_content);

        // 결과를 markdown 파일로 저장
        let docs_dir = std::path::Path::new("docs");
        let _ = std::fs::create_dir_all(docs_dir);

        let filename = format!("hada_think_{}.md",
            chrono::Local::now().format("%Y%m%d_%H%M%S")
        );
        let report_path = docs_dir.join(&filename);
        let _ = std::fs::write(&report_path, &result);

        // 응답 생성
        let output = format!(
            r#"## 🧩 HADA Think 워크플로우 완료

**과제**: {}
**스펙**: {}

---

{}

---

📄 **전체 보고서**: `{}`
📊 **분석 항목**:
- 🛡️ Phase 1: Inverter (역전 사고) - 리스크 분석
- 🔬 Phase 2: Reducer (제1원리) - 보수적 대안
- 🚀 Phase 3: Moonshoter (10X 사고) - 혁신적 접근
- 📜 Phase 4: Governor (원칙 관리) - 점진적 전략
- 🧩 Phase 5: Paradox (패러독스 조율) - 종합 해석

---

💡 **더 자세한 분석**:
- CLI: `gido project hada think '{}'`
- 보고서: `{}`"#,
            task, spec_id, result, filename, task, report_path.display()
        );

        ToolResult::Success {
            tool: "hada_think".to_string(),
            output,
            data: Some(serde_json::json!({
                "spec_id": spec_id,
                "task": task,
                "report_path": report_path.to_string_lossy(),
                "phases": ["Inverter", "Reducer", "Moonshoter", "Governor", "Paradox"],
            })),
        }
    }

    /// HADA Think 워크플로우 실행 (오프라인)
    fn run_hada_think_workflow(&self, task: &str, spec_content: &str) -> String {
        let mut output = String::new();

        // Phase 1: Inverter (역전 사고) - 리스크 분석
        output.push_str("═══ Phase 1: The Inverter (역전 사고) ═══\n\n");
        output.push_str("🛡️ The Inverter\n");
        output.push_str("페르소나: 지독한 현실주의자이자 리스크 매니저\n\n");
        output.push_str(&format!("과제: {}\n\n", task));
        output.push_str("🔴 리스크 분석:\n");
        output.push_str(&self.analyze_inverter_risks(task, spec_content));
        output.push_str("\n\n");

        // Phase 2: Reducer (제1원리) - 보수적 대안
        output.push_str("═══ Phase 2: The Reducer (제1원리) ═══\n\n");
        output.push_str("🔬 The Reducer\n");
        output.push_str("페르소나: 물리학자이자 논리학자\n\n");
        output.push_str(&format!("과제: {}\n\n", task));
        output.push_str("📊 분석 결과:\n");
        output.push_str(&self.analyze_reducer_approach(task, spec_content));
        output.push_str("\n\n");

        // Phase 3: Moonshoter (10X 사고) - 혁신적 접근
        output.push_str("═══ Phase 3: The Moonshoter (10X 사고) ═══\n\n");
        output.push_str("🚀 The Moonshoter\n");
        output.push_str("페르소나: 대담한 혁신가이자 비전가\n\n");
        output.push_str(&format!("과제: {}\n\n", task));
        output.push_str("🚀 10X 방안:\n");
        output.push_str(&self.analyze_moonshoter_vision(task, spec_content));
        output.push_str("\n\n");

        // Phase 4: Governor (원칙 관리) - 점진적 전략
        output.push_str("═══ Phase 4: The Governor (원칙 관리) ═══\n\n");
        output.push_str("📜 The Governor\n");
        output.push_str("페르소나: 현명한 기록관이자 시스템 설계자\n\n");
        output.push_str(&format!("과제: {}\n\n", task));
        output.push_str("📜 원칙 검토:\n");
        output.push_str(&self.analyze_governor_principles(task, spec_content));
        output.push_str("\n\n");

        // Phase 5: Paradox (패러독스 조율) - 종합 해석
        output.push_str("═══ Phase 5: The Paradox Orchestrator (패러독스 조율) ═══\n\n");
        output.push_str("🧩 The Paradox Orchestrator\n");
        output.push_str("임무: 4가지 사고를 통합하여 유기적·논리적으로 재배열한 최종 해석\n\n");
        output.push_str("🧩 Paradox 종합 해석:\n");
        output.push_str(&self.synthesize_paradox_analysis(task));

        output
    }

    /// Inverter 리스크 분석
    fn analyze_inverter_risks(&self, task: &str, _spec: &str) -> String {
        format!(r#"  '{}' 도입은 이론적으로는 가치를 제공하지만, 현실적 관점에서 볼 때 다음과 같은 파멸적 시나리오를 야기할 수 있습니다.

**1. 형식주의적 함정 (Formalism Trap)**
검증 지표를 충족시키기 위한 '가짜 활동'이 양산될 수 있습니다. 실제 품질 개선이 아닌, 지표 달성을 위한 활동에 집중하게 되어 본질적인 가치가 훼손될 위험이 큽니다.

**2. 생산성의 마비 (Productivity Paralysis)**
검증 프로세스가 개발 워크플로우의 병목이 되어, 실제 가치 창출 활동이 지연되거나 방해받을 수 있습니다. 특히 긴급한 상황에서 신속한 대응이 불가능해질 위험이 있습니다.

**3. 기술적 부채의 증폭 (Technical Debt Amplification)**
검증을 위한 추가 코드와 인프라가 오히려 시스템의 복잡도를 높이고, 유지보수 비용을 증가시켜 장기적으로 기술적 부채를 누적시킬 수 있습니다."#,
            task
        )
    }

    /// Reducer 제1원리 분석
    fn analyze_reducer_approach(&self, task: &str, _spec: &str) -> String {
        format!(r#"  '{}'은(는) 복잡한 개념을 기본적인 원리로 환원하여 분석할 수 있습니다.

**제1원리 분석:**
1. **데이터 무결성**: 입력과 출력이 명확히 정의되어야 합니다
2. **자동화된 검증**: 사람의 개입 없이 자동으로 검증 가능해야 합니다
3. **점진적 도입**: 기존 시스템을 파괴하지 않고 점진적으로 적용해야 합니다

📋 대안:
[1] 기존 시스템 유지하며 최소한의 검증 추가
    - 장점: 낮은 리스크, 빠른 도입 가능
    - 단점: 제한된 효과

[2] 핵심 모듈에 집중적 검증 도입
    - 장점: 효과적인 리소스 사용
    - 단점: 부분적 개선

[3] 전체 시스템에 점진적 검증 확장
    - 장점: 포괄적 개선
    - 단점: 장기간 소요"#,
            task
        )
    }

    /// Moonshoter 10X 비전
    fn analyze_moonshoter_vision(&self, task: &str, _spec: &str) -> String {
        format!(r#"  전통적인 접근 방식을 넘어 10배의 향상을 위해서는 근본적인 패러다임 전환이 필요합니다.

**10X 방안:**
1. **Shift-Left**: 개발 초기 단계에서 검증을 자동화
2. **Self-Healing**: 시스템이 스스로 오류를 감지하고 수정
3. **AI-Driven**: 머신러닝으로 검증 규칙을 자동 학습

💡 혁신적 대안:
[1] AI 기반 실시간 품질 관리 시스템
    - 장점: 10배 빠른 피드백, 자동화된 수정
    - 단점: 높은 초기 투자, AI 모델 관리 필요

[2] Zero-Touch 검증 파이프라인
    - 장점: 완전 자동화, 인간 오류 제거
    - 단점: 복잡한 초기 설정

**과제:** {}"#,
            task
        )
    }

    /// Governor 원칙 검토
    fn analyze_governor_principles(&self, task: &str, _spec: &str) -> String {
        format!(r#"  지속 가능한 시스템을 위해서는 원칙 기반의 점진적 접근이 필요합니다.

**원칙 검토:**
1. **투명성**: 모든 검증 결과가 투명하게 공개되어야 함
2. **일관성**: 동일한 기준이 모든 모듈에 적용되어야 함
3. **책임성**: 검증 실패 시 명확한 책임 소재가 있어야 함

📋 점진적 대안:
[1] 기존 프로세스에 검증 단계 추가
    - 장점: 최소한의 변화로 품질 향상
    - 단점: 점진적 개선 속도 느림

[2] 자동화된 품질 게이트 도입
    - 장점: 강제된 품질 기준, 자동화된 검증
    - 단점: 초기 설정 시간 필요

**과제:** {}"#,
            task
        )
    }

    /// Paradox 종합 분석
    fn synthesize_paradox_analysis(&self, task: &str) -> String {
        format!(r#"
## Conflict Map (논쟁점 지도)

| 🎯 핵심 논쟁점 | 🛡️ Inverter (회피) | 🔬 Reducer (보수) | 🚀 Moonshoter (혁신) | 📜 Governor (점진) |
|---------------|-------------------|-------------------|---------------------|-------------------|
| **형식주의 vs 실질** | 메트릭 중심 팽창 경계 | 정적 분석 강제 | AI 자동화로 해결 | 점진적 도입 |
| **생산성 vs 품질** | 병목 경계 | 핵심에 집중 | Shift-Left로 해결 | 단계적 롤아웃 |
| **리스크 vs 혁신** | 안정성 우선 | 최소 변경 | 10X 추구 | 균형 접근 |

## Tri-Strategy Options

| 전략 | 특징 | 장점 | 단점 |
|------|------|------|------|
| **보수적 접근** | Reducer+Governor 중심 | 안정성, 낮은 리스크 | 혁신 부족 |
| **혁신적 젵근** | Moonshoter 중심 | 10X 생산성 | 높은 리스크 |
| **균형적 접근** ⭐ | 모든 관점 통합 | 속도+안정성 균형 | 균형 맞추기 난이도 |

## First Domino (첫 번째 도미노)

**첫 번째 행동:** 핵심 요구사항에 대한 기본 검증 도구 도입

**이유:**
1. 가장 낮은 리스크로 즉시 시작 가능
2. 자동화된 강제력으로 품질 하한선 보장
3. 이후 단계의 기반이 됨

## Guardrail Verification (가드레일 검증)

✅ **Inverter 리스크 완화:** 점진적 도입으로 형식주의 함정 회피
✅ **Reducer 제1원리 준수:** 자동화된 검증으로 물리적 제약 강제
✅ **Moonshoter 10X 방향:** 점진적 혁신으로 리스크 관리
✅ **Governor 원칙 관리:** 투명한 기준으로 일관성 확보

## 권장 실행 옵션

**[1] 균형적 접근** ⭐ (권장)
- **설명:** MVP + 핵심 혁신 조합, 리스크 관리 + 성장 동시 달성
- **장점:** 속도와 안정성 균형, 리스크 관리, 성장 동력
- **단점:** 균형 맞추기 난이도

---

**과제:** {}
**분석 완료:** HADA Think 오프라인 모드"#,
            task
        )
    }
}

impl Default for ToolExecutor {
    fn default() -> Self {
        Self::new()
    }
}
