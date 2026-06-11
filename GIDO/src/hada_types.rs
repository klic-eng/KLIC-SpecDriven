//! HADA 3단계 검토 워크플로우 데이터 구조 (수정본)

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// HADA 검토 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HadaReview {
    pub target: ReviewTarget,
    pub phases: Vec<PhaseResult>,
    pub final_selection: Option<Selection>,
    pub guardrail: Option<GuardrailResult>,
    pub timestamp: DateTime<Utc>,
    pub retry_count: u32,
    pub id: String, // UUID (파일명 충돌 방지)
    #[serde(default)]
    pub review_mode: ReviewMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_audit: Option<SelfAuditResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realist_check: Option<RealistCheckResult>,
}

/// 검토 대상
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReviewTarget {
    #[serde(rename = "spec")]
    Spec(String),
    #[serde(rename = "code")]
    Code(Vec<String>),
}

/// 단계별 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseResult {
    #[serde(rename = "phase")]
    pub phase: u8,
    #[serde(rename = "agents")]
    pub agents: Vec<String>,
    #[serde(rename = "options")]
    pub options: Vec<ReviewOption>,
}

/// 검토 선택지
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewOption {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "title")]
    pub title: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "pros")]
    pub pros: Vec<String>,
    #[serde(rename = "cons")]
    pub cons: Vec<String>,
    #[serde(rename = "from_agent")]
    pub from_agent: String,
}

/// 최종 선택
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Selection {
    #[serde(rename = "option_id")]
    pub option_id: String,
    #[serde(rename = "reason")]
    pub reason: String,
    #[serde(rename = "confidence")]
    pub confidence: f64,
}

/// Guardrail 판정 결과 (수정본)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardrailResult {
    #[serde(rename = "passed")]
    pub passed: bool,
    #[serde(rename = "score")]
    pub score: f64,
    #[serde(rename = "blockers")]
    pub blockers: Vec<String>, // Changed from Vec<Blocker> for JSON compatibility
    #[serde(rename = "recommendations")]
    pub recommendations: Vec<String>,
    #[serde(rename = "principle_scores")]
    pub principle_scores: Vec<(String, f64)>,
}

/// 구체적 위반 내용
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Blocker {
    #[serde(rename = "principle")]
    pub principle: String,
    #[serde(rename = "violation")]
    pub violation: String,
    #[serde(rename = "severity")]
    pub severity: Severity,
}

/// 심각도
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Severity {
    #[serde(rename = "critical")]
    Critical,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "medium")]
    Medium,
}

impl Severity {
    pub fn is_permanent(&self) -> bool {
        matches!(self, Severity::Critical)
    }
}

/// Review mode — determines review depth.
/// OMC Critic Adaptive Harshness pattern.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ReviewMode {
    #[default]
    Thorough,
    Adversarial,
}

/// Count blockers by severity. Returns (critical, high, medium).
pub fn count_by_severity(blockers: &[Blocker]) -> (usize, usize, usize) {
    let (mut c, mut h, mut m) = (0, 0, 0);
    for b in blockers {
        match b.severity {
            Severity::Critical => c += 1,
            Severity::High => h += 1,
            Severity::Medium => m += 1,
        }
    }
    (c, h, m)
}

/// OMC rule: CRITICAL >= 1 OR HIGH >= 3 → Adversarial
pub fn should_escalate(blockers: &[Blocker]) -> bool {
    let (critical, high, _) = count_by_severity(blockers);
    critical >= 1 || high >= 3
}

/// Self-Audit result: re-examine own findings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfAuditResult {
    pub confirmed_blockers: Vec<Blocker>,
    pub downgraded: Vec<(Blocker, String)>,
    pub open_questions: Vec<String>,
}

/// Realist Check result: re-calibrate severity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealistCheckResult {
    pub recalibrated_blockers: Vec<Blocker>,
    pub severity_changes: Vec<(Severity, Severity, String)>,
    pub permanent_blocks: Vec<Blocker>,
}

/// 원칙 정의
#[derive(Debug, Clone)]
pub struct Principle {
    pub name: String,
    pub description: String,
    pub check_prompt: String,
}

/// HADA 에이전트 Enum (타입 안전성)
///
/// 3-Phase 파이프라인:
/// - Phase 1 (Sequential): Contra → Radix
/// - Phase 2 (Parallel): Astra ‖ Lex
/// - Phase 3 (Sequential): Summa
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Agent {
    /// Phase 1: 악마의 변호인 - 리스크 식별 (구: Inverter)
    Contra,
    /// Phase 1: 제1원리 탐구자 - 보수적 선택지 (구: Reducer)
    Radix,
    /// Phase 2: 별을 향하는 비전가 - 혁신적 선택지 (구: Moonshoter)
    Astra,
    /// Phase 2: 원칙의 수호자 - 거버넌스 검증 (구: Governor)
    Lex,
    /// Phase 3: 변증법적 통합자 - 최종 합성 (구: Paradox)
    Summa,
}

impl Agent {
    pub fn name(&self) -> &'static str {
        match self {
            Agent::Contra => "gido:hada-contra",
            Agent::Radix => "gido:hada-radix",
            Agent::Astra => "gido:hada-astra",
            Agent::Lex => "gido:hada-lex",
            Agent::Summa => "gido:hada-summa",
        }
    }

    pub fn emoji(&self) -> &'static str {
        match self {
            Agent::Contra => "🛡️",
            Agent::Radix => "🔬",
            Agent::Astra => "🚀",
            Agent::Lex => "📜",
            Agent::Summa => "🧩",
        }
    }

    pub fn alias(&self) -> &'static str {
        match self {
            Agent::Contra => "반대",
            Agent::Radix => "근원",
            Agent::Astra => "이상",
            Agent::Lex => "법칙",
            Agent::Summa => "총합",
        }
    }

    pub fn phase(&self) -> u8 {
        match self {
            Agent::Contra | Agent::Radix => 1,
            Agent::Astra | Agent::Lex => 2,
            Agent::Summa => 3,
        }
    }
}

/// 에이전트 요청 (LLM 연동용)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRequest {
    pub agent: Agent,
    pub task: String,
    pub context: String,
    pub input_options: Vec<ReviewOption>, // Radix/Summa용
}

/// 에이전트 응답 (LLM 연동용)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResponse {
    pub agent: Agent,
    pub analysis: String,
    pub options: Vec<ReviewOption>,
}

/// 원칙 준수 검사 결과
#[derive(Debug, Clone)]
pub struct PrincipleCheck {
    pub principle: String,
    pub score: f64,
    pub violation: Option<String>,
    pub severity: Severity,
}

/// 에이전트 실행 요약 (Phase 3용)
#[derive(Debug, Clone)]
pub struct PhaseSummary {
    pub phase: u8,
    pub options: Vec<ReviewOption>,
    pub conflicts: Vec<String>, // Conflict Map
}

/// 원칙별 준수 검사
pub async fn check_principle_compliance(
    selection: &ReviewOption,
    principle: &Principle,
    context: &str,
) -> Result<PrincipleCheck, String> {
    let review_text = format!(
        "{} {} {} {}",
        selection.title, selection.description, selection.from_agent, context
    );
    let review_text = review_text.to_lowercase();

    let (score, violation, severity) = match principle.name.as_str() {
        "사용자 가치 최우선" => {
            if contains_any(&review_text, &["사용자 경험 저해", "user impact unknown"]) {
                (
                    0.65,
                    Some("사용자 영향이 명확하지 않음".to_string()),
                    Severity::High,
                )
            } else if selection.from_agent.contains("moonshoter") {
                (
                    0.7,
                    Some("혁신적 접근은 사용자 경험을 저해할 수 있음".to_string()),
                    Severity::Medium,
                )
            } else if selection.from_agent.contains("inverter") {
                (0.8, None, Severity::Medium)
            } else {
                (0.95, None, Severity::Medium)
            }
        }
        "기술적 탁월성 추구" => {
            if contains_any(&review_text, &["기술 부채", "technical debt", "임시 우회"])
                || selection.title.contains("빠른")
            {
                (
                    0.6,
                    Some("기술적 부채 초래 가능".to_string()),
                    Severity::High,
                )
            } else {
                (0.87, None, Severity::Medium)
            }
        }
        "투명한 의사결정" => {
            if contains_any(&review_text, &["근거 없음", "근거 불충분", "unjustified"])
                || selection.description.len() < 20
            {
                (0.75, Some("근거가 불충분함".to_string()), Severity::Medium)
            } else {
                (0.92, None, Severity::Medium)
            }
        }
        // Phase 3: 품질 게이트 준수
        "품질 게이트 준수" => {
            if contains_any(
                &review_text,
                &["품질 게이트 실패", "quality gate failed", "ci failed"],
            ) {
                (0.6, Some("품질 게이트 실패는 CI/CD 파이프라인을 차단함. 실패 원인을 해결하거나 예외 처리 필요".to_string()), Severity::High)
            } else if selection.title.contains("품질 게이트")
                || selection.title.contains("Quality Gate")
            {
                if selection.description.contains("통과") {
                    (0.95, None, Severity::Medium)
                } else {
                    (0.6, Some("품질 게이트 실패는 CI/CD 파이프라인을 차단함. 실패 원인을 해결하거나 예외 처리 필요".to_string()), Severity::High)
                }
            } else {
                (0.9, None, Severity::Medium)
            }
        }
        // Phase 3: 주기 스캔 효율성
        "주기 스캔 효율성" => {
            if contains_any(&review_text, &["hourly", "매시"]) {
                (
                    0.5,
                    Some("매시 스캔은 시스템 부하를 유발할 수 있음".to_string()),
                    Severity::High,
                )
            } else if review_text.contains("daily") {
                (0.85, None, Severity::Medium)
            } else if review_text.contains("weekly") {
                (0.9, None, Severity::Medium)
            } else {
                (0.8, None, Severity::Medium)
            }
        }
        // Phase 3: 스펙-코드 매핑 완결도
        "스펙-코드 매핑 완결도" => {
            if review_text.contains("0%") || review_text.contains("매핑되지 않음") {
                (
                    0.3,
                    Some("매핑되지 않은 코드는 품질 추적이 불가능함".to_string()),
                    Severity::Critical,
                )
            } else if review_text.contains("50% 미만") {
                (
                    0.6,
                    Some("매핑률이 낮아 품질 관리가 어려움".to_string()),
                    Severity::High,
                )
            } else if review_text.contains("80% 이상") {
                (0.95, None, Severity::Medium)
            } else {
                (0.75, None, Severity::Medium)
            }
        }
        _ => (0.8, None, Severity::Medium),
    };

    Ok(PrincipleCheck {
        principle: principle.name.clone(),
        score,
        violation,
        severity,
    })
}

fn contains_any(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| text.contains(needle))
}

/// 개선 권장사항 생성
pub fn generate_improvements(blockers: &[Blocker], scores: &[(String, f64)]) -> Vec<String> {
    let mut recommendations = Vec::new();

    for blocker in blockers {
        match blocker.severity {
            Severity::Critical => {
                recommendations.push(format!(
                    "[CRITICAL] {}: {} - 즉시 수정 필요",
                    blocker.principle, blocker.violation
                ));
            }
            Severity::High => {
                recommendations.push(format!(
                    "[HIGH] {}: {} - 수정 권장",
                    blocker.principle, blocker.violation
                ));
            }
            Severity::Medium => {
                recommendations.push(format!(
                    "[MEDIUM] {}: {} - 개선 권장",
                    blocker.principle, blocker.violation
                ));
            }
        }
    }

    // 점수가 낮은 원칙 개선 권장
    for (principle, score) in scores {
        if *score < 0.8 {
            recommendations.push(format!(
                "[점수] {} {:.2}점 → 0.8 이상 목표",
                principle, score
            ));
        }
    }

    recommendations
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(title: &str, description: &str) -> ReviewOption {
        ReviewOption {
            id: "opt-1".to_string(),
            title: title.to_string(),
            description: description.to_string(),
            pros: Vec::new(),
            cons: Vec::new(),
            from_agent: Agent::Lex.name().to_string(),
        }
    }

    fn principle(name: &str) -> Principle {
        Principle {
            name: name.to_string(),
            description: String::new(),
            check_prompt: String::new(),
        }
    }

    #[tokio::test]
    async fn principle_compliance_uses_context_for_quality_gate_failures() {
        let selection = option("릴리스 유지", "릴리스 절차를 계속 진행한다");
        let check = check_principle_compliance(
            &selection,
            &principle("품질 게이트 준수"),
            "quality gate failed: clippy warnings remain",
        )
        .await
        .expect("quality gate context should be checked");

        assert_eq!(check.score, 0.6);
        assert_eq!(check.severity, Severity::High);
        assert!(check
            .violation
            .is_some_and(|violation| violation.contains("품질 게이트 실패")));
    }

    #[tokio::test]
    async fn principle_compliance_uses_context_for_mapping_completeness() {
        let selection = option("코드 변경 적용", "구현을 완료한다");
        let check = check_principle_compliance(
            &selection,
            &principle("스펙-코드 매핑 완결도"),
            "현재 매핑률 0%",
        )
        .await
        .expect("mapping context should be checked");

        assert_eq!(check.score, 0.3);
        assert_eq!(check.severity, Severity::Critical);
        assert!(check
            .violation
            .is_some_and(|violation| violation.contains("매핑되지 않은 코드")));
    }
}
