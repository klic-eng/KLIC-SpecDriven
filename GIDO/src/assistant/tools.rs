//! 도구 실행 모듈
//!
//! GIDO CLI 기능을 자연어 인터페이스로 제공

use super::{ConversationContext, Intent};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// GIDO 모듈 연동
use crate::commands::gap;
use crate::commands::spec::helpers::safe_spec_dir_path;
use crate::compliance::{pii_filter, ComplianceChecker, ContentType};

/// RFC 2119 키워드
const RFC_2119_KEYWORDS: &[&str] = &[
    "MUST",
    "SHALL",
    "SHOULD",
    "MAY",
    "MUST NOT",
    "SHALL NOT",
    "SHOULD NOT",
];

/// 모호한 표현
const AMBIGUOUS_TERMS: &[&str] = &[
    "빠르게",
    "적절히",
    "효율적으로",
    "사용자 친화적",
    "간단히",
    "필요에 따라",
    "가능하면",
    "적당히",
    "좋은",
    "나쁜",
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
    Error { message: String },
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

fn assistant_spec_dir_path(spec_id: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(&crate::gido_paths::specs_dir(), spec_id)
        .map_err(|_| format!("유효하지 않은 스펙 ID입니다: {}", spec_id))
}

fn assistant_spec_file_path(spec_id: &str, filename: &str) -> Result<PathBuf, String> {
    Ok(assistant_spec_dir_path(spec_id)?.join(filename))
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
            Intent::ChangeRequest => self.create_change_request(spec_id, &_context.last_message),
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
        let spec_path = match assistant_spec_file_path(spec_id, "requirements.md") {
            Ok(path) => path,
            Err(message) => return ToolResult::Error { message },
        };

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
        let req_count = lines
            .iter()
            .filter(|l| l.contains("[G-") && l.contains("]"))
            .count();

        // 티어별 카운트
        let mvp_count = lines.iter().filter(|l| l.contains("MVP")).count();
        let core_count = lines.iter().filter(|l| l.contains("Core")).count();
        let product_count = lines.iter().filter(|l| l.contains("Product")).count();

        // 첫 번째 헤딩 추출
        let title = lines
            .iter()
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
        let spec_path = match assistant_spec_file_path(spec_id, "requirements.md") {
            Ok(path) => path,
            Err(message) => return ToolResult::Error { message },
        };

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
                warnings.push(format!(
                    "모호한 표현 발견: '{}' → 구체적인 수치로 변경 권장",
                    term
                ));
                score -= 5;
            }
        }

        // 검증 기준 확인
        if !(content.contains("검증") || content.contains("테스트") || content.contains("- [ ]"))
        {
            warnings.push("검증 기준이 명시되지 않았습니다".to_string());
            score -= 10;
        }

        (score.clamp(0, 100) as usize, errors, warnings)
    }

    /// 검증 결과 포맷팅
    fn format_validation_result(
        &self,
        spec_id: &str,
        score: usize,
        errors: &[String],
        warnings: &[String],
    ) -> String {
        let mut output = format!("## {} 스펙 검증 결과\n\n", spec_id);

        // 점수
        let score_emoji = if score >= 80 {
            "🟢"
        } else if score >= 60 {
            "🟡"
        } else {
            "🔴"
        };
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
        let spec_dir = match assistant_spec_dir_path(spec_id) {
            Ok(path) => path,
            Err(message) => return ToolResult::Error { message },
        };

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
                output.push_str(&format!(
                    "**전체 매치율**: {}%\n\n",
                    result.match_rate as u32
                ));

                output.push_str("### 점수 상세\n");
                output.push_str(&format!("- 설계 매치율: {}%\n", result.design_match as u32));
                output.push_str(&format!(
                    "- 아키텍처 준수: {}%\n",
                    result.architecture_compliance as u32
                ));
                output.push_str(&format!(
                    "- 컨벤션 준수: {}%\n\n",
                    result.convention_compliance as u32
                ));

                output.push_str("### 요구사항 현황\n");
                output.push_str(&format!("- 전체: {}개\n", result.total_requirements));
                output.push_str(&format!("- 구현됨: {}개\n", result.matched_requirements));
                output.push_str(&format!(
                    "- 누락: {}개\n\n",
                    result.missing_requirements.len()
                ));

                // 누락된 요구사항 목록
                if !result.missing_requirements.is_empty() {
                    output.push_str("### 🔴 미구현 요구사항\n");
                    for gap_item in &result.missing_requirements {
                        output.push_str(&format!(
                            "- **{}**: {} ({})\n",
                            gap_item.id, gap_item.title, gap_item.priority
                        ));
                    }
                    output.push_str("\n자세한 내용을 원하시면 요구사항 ID를 말씀해주세요.\n");
                } else {
                    output.push_str("✅ 모든 요구사항이 구현되었습니다!\n");
                }

                // 권장 조치
                if result.match_rate < 70.0 {
                    output.push_str("\n### 💡 권장 조치\n");
                    output.push_str("매치율이 70% 미만입니다. `gido code create <spec> --iterate` 명령으로 자동 개선을 권장합니다.\n");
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
        let spec_path = match assistant_spec_file_path(spec_id, "requirements.md") {
            Ok(path) => path,
            Err(message) => return ToolResult::Error { message },
        };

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
        output.push_str(&format!(
            "**위험도 점수**: {:.2}/1.0\n\n",
            result.risk_score
        ));

        // 자율점검표 결과
        output.push_str("### 자율점검 항목\n");
        let checklist = &result.checklist;
        output.push_str(&format!(
            "**점수**: {:.0}/100 ({}/{})\n\n",
            checklist.score, checklist.passed_count, checklist.total_count
        ));

        for item in &checklist.items {
            let check = if item.passed { "[x]" } else { "[ ]" };
            output.push_str(&format!("- {} {}\n", check, item.category.as_str()));
        }
        output.push('\n');

        // PII 검사 결과
        if pii_result.has_pii {
            output.push_str("### ⚠️ 개인정보(PII) 감지\n");
            for item in &pii_result.detected_items {
                output.push_str(&format!(
                    "- {}: {}\n",
                    item.pii_type.beginner_explanation(),
                    item.masked_preview
                ));
            }
            output.push_str("\n**권장**: 스펙에서 개인정보를 제거하세요.\n\n");
        }

        // 위반 사항
        if !result.violations.is_empty() {
            output.push_str("### ❌ 위반 사항\n");
            for violation in &result.violations {
                output.push_str(&format!(
                    "- **[{}]** {} ({})\n",
                    violation.rule_id,
                    violation.description,
                    violation.severity.as_str()
                ));
                output.push_str(&format!("  → 조치: {}\n", violation.remediation));
            }
            output.push('\n');
        }

        // 경고 사항
        if !result.warnings.is_empty() {
            output.push_str("### ⚠️ 경고 사항\n");
            for warning in &result.warnings {
                output.push_str(&format!(
                    "- **[{}]** {}\n",
                    warning.rule_id, warning.message
                ));
                output.push_str(&format!("  → 권장: {}\n", warning.recommendation));
            }
            output.push('\n');
        }

        // 최종 안내
        if result.passed && !pii_result.has_pii {
            output.push_str("✅ AI 기본법 준수 요건을 충족합니다.\n");
        } else {
            output.push_str(
                "자세한 준수 보고서를 원하시면 \"준수 보고서 생성해줘\"라고 말씀해주세요.\n",
            );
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
        let spec_dir = match assistant_spec_dir_path(spec_id) {
            Ok(path) => path,
            Err(message) => return ToolResult::Error { message },
        };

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
        let cr_path = spec_dir.join("change-requests.md");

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
        let tier = if req_lower.contains("보안")
            || req_lower.contains("인증")
            || req_lower.contains("otp")
        {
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
            let action = request
                .replace("추가해줘", "")
                .replace("추가해", "")
                .replace("해줘", "")
                .trim()
                .to_string();
            format!(
                "✅ **[G-SFR-NEW-001]** {}\nWHEN 사용자가 해당 기능을 요청하면,\n시스템은 {}을(를) **MUST** 제공한다",
                tier, action
            )
        } else if req_lower.contains("변경") || req_lower.contains("수정") {
            let target = request
                .replace("변경해줘", "")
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
        let Ok(reviews_path) = assistant_spec_file_path(spec_id, "reviews.json") else {
            return;
        };

        // 기존 데이터 읽기
        let mut data: serde_json::Value = if reviews_path.exists() {
            std::fs::read_to_string(&reviews_path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_else(|| {
                    serde_json::json!({
                        "current_status": "초안",
                        "reviews": [],
                        "change_requests": []
                    })
                })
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

        if let Some(arr) = data
            .get_mut("change_requests")
            .and_then(|v| v.as_array_mut())
        {
            arr.push(new_cr);
        }

        // 파일 저장
        let _ = std::fs::write(
            &reviews_path,
            serde_json::to_string_pretty(&data).unwrap_or_default(),
        );
    }

    /// 리뷰 상태 조회 (상세)
    fn get_review_status(&self, spec_id: &str) -> ToolResult {
        if let Err(message) = assistant_spec_dir_path(spec_id) {
            return ToolResult::Error { message };
        }
        let data = self.read_reviews_json(spec_id);
        let status = data
            .get("current_status")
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
                    let reviewer = review
                        .get("reviewer")
                        .and_then(|v| v.as_str())
                        .unwrap_or("-");
                    let action = review.get("action").and_then(|v| v.as_str()).unwrap_or("-");
                    let comment = review.get("comment").and_then(|v| v.as_str()).unwrap_or("");

                    let action_icon = match action {
                        "승인" => "✅",
                        "반려" => "❌",
                        "검토 시작" => "🔍",
                        _ => "📝",
                    };

                    output.push_str(&format!(
                        "- **{}** {} - {} {}\n",
                        date, action_icon, reviewer, action
                    ));
                    if !comment.is_empty() {
                        output.push_str(&format!("  > {}\n", comment));
                    }
                }
                output.push('\n');
            }
        }

        // 대기 중인 수정 요청
        if let Some(crs) = data.get("change_requests").and_then(|v| v.as_array()) {
            let pending: Vec<_> = crs
                .iter()
                .filter(|cr| cr.get("status").and_then(|v| v.as_str()) == Some("대기중"))
                .collect();

            if !pending.is_empty() {
                output.push_str(&format!(
                    "### 📋 대기 중인 수정 요청 ({}건)\n\n",
                    pending.len()
                ));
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
        if let Err(message) = assistant_spec_dir_path(spec_id) {
            return ToolResult::Error { message };
        }
        let mut data = self.read_reviews_json(spec_id);
        let current_status = data
            .get("current_status")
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
        if let Err(message) = assistant_spec_dir_path(spec_id) {
            return ToolResult::Error { message };
        }
        let mut data = self.read_reviews_json(spec_id);
        let current_status = data
            .get("current_status")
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
        if let Err(message) = assistant_spec_dir_path(spec_id) {
            return ToolResult::Error { message };
        }
        let mut data = self.read_reviews_json(spec_id);
        let current_status = data
            .get("current_status")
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
        let Ok(reviews_path) = assistant_spec_file_path(spec_id, "reviews.json") else {
            return serde_json::json!({
                "current_status": "초안",
                "reviews": [],
                "change_requests": []
            });
        };

        if reviews_path.exists() {
            std::fs::read_to_string(&reviews_path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_else(|| {
                    serde_json::json!({
                        "current_status": "초안",
                        "reviews": [],
                        "change_requests": []
                    })
                })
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
        let Ok(reviews_path) = assistant_spec_file_path(spec_id, "reviews.json") else {
            return;
        };

        let _ = std::fs::write(
            &reviews_path,
            serde_json::to_string_pretty(data).unwrap_or_default(),
        );
    }

    /// requirements.md에 리뷰 기록 추가
    fn append_review_to_spec(&self, spec_id: &str, action: &str, comment: &str) {
        let Ok(spec_path) = assistant_spec_file_path(spec_id, "requirements.md") else {
            return;
        };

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
        use super::hada::HadaThinkExecutor;

        // 스펙 파일 읽기 (제목 추출용)
        let spec_path = match assistant_spec_file_path(spec_id, "requirements.md") {
            Ok(path) => path,
            Err(message) => return ToolResult::Error { message },
        };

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

        // HADA Think 실행 (온라인/오프라인 자동 선택)
        match HadaThinkExecutor::execute(spec_id, &task) {
            Ok(result) => {
                let output = format!(
                    "## 🧩 HADA Think 완료\n\n**과제:** {}\n\n{}",
                    result.task,
                    result
                        .phases
                        .iter()
                        .map(|p| format!("### {} {}\n\n{}", p.icon, p.name, p.content))
                        .collect::<Vec<_>>()
                        .join("\n\n")
                );

                ToolResult::Success {
                    tool: "hada_think".to_string(),
                    output,
                    data: Some(serde_json::json!({
                        "spec_id": spec_id,
                        "task": result.task,
                        "report_path": result.report_path,
                        "is_online": result.is_online,
                        "phases": result.phases.iter().map(|p| p.name.clone()).collect::<Vec<_>>(),
                    })),
                }
            }
            Err(e) => ToolResult::Error { message: e },
        }
    }
}

impl Default for ToolExecutor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assistant_spec_dir_path_rejects_traversal_ids() {
        for spec_id in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(assistant_spec_dir_path(spec_id).is_err());
        }
    }

    #[test]
    fn assistant_spec_file_path_accepts_nested_ids() {
        let path = assistant_spec_file_path("product/auth", "requirements.md")
            .expect("nested spec id should be accepted");

        assert!(path.ends_with("product/auth/requirements.md"));
    }
}
