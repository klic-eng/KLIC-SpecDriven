use super::mem::Memory;
use super::research::ResearchOutput;

/// Build prompt for sponte:ratio — Retrieval Reasoning + hypothesis generation
pub fn build_ratio_prompt(
    mem: &Memory,
    program_md: &str,
    recent_results_summary: &str,
    round: u32,
) -> String {
    build_ratio_prompt_with_research(mem, program_md, recent_results_summary, round, None, None)
}

/// Dual-Score aware ratio prompt (backward-compatible wrapper).
/// instrument_status: Some((ready, score, name, threshold)) = dual-score 모드, None = 단일 메트릭
pub fn build_ratio_prompt_with_dual_score(
    mem: &Memory,
    program_md: &str,
    recent_results_summary: &str,
    round: u32,
    instrument_status: Option<(bool, f64, &str, f64)>,
) -> String {
    build_ratio_prompt_with_research(
        mem,
        program_md,
        recent_results_summary,
        round,
        instrument_status,
        None,
    )
}

/// Full ratio prompt with optional research findings and dual-score status.
/// research_output: Some when research phase was executed, None for baseline.
pub fn build_ratio_prompt_with_research(
    mem: &Memory,
    program_md: &str,
    recent_results_summary: &str,
    round: u32,
    instrument_status: Option<(bool, f64, &str, f64)>,
    research_output: Option<&ResearchOutput>,
) -> String {
    let dual_score_section = match instrument_status {
        Some((ready, score, name, threshold)) => {
            let gauge = super::matrix::render_dual_score(score, threshold, name, ready);
            if ready {
                format!(
                    "\n## Dual-Score 상태\n\
{gauge}\n\
→ **outcome(주 메트릭) 개선에 집중하세요.**\n"
                )
            } else {
                format!(
"\n## Dual-Score 상태 ⚠\n\
{gauge}\n\
→ **도구/측정 인프라를 먼저 개선하세요.** outcome 메트릭은 도구가 신뢰할 수 있을 때까지 의미 없습니다.\n\
예: 테스트 신뢰성 개선, 린터 오탐 수정, 스코어링 스크립트 보정 등\n"
                )
            }
        }
        None => String::new(),
    };

    let research_section = match research_output {
        Some(ro) => {
            let sources_list = ro
                .sources
                .iter()
                .map(|s| {
                    format!(
                        "- [{:?}] {} (relevance: {:.0}%) — {}",
                        s.source_type,
                        s.location,
                        s.relevance_score * 100.0,
                        s.key_finding
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            format!(
                "\n## Research Findings\n\
### Bottleneck Classification\n{bottleneck}\n\
### Key Sources\n{sources}\n\
### Preliminary Hypothesis\n{preliminary}\n\n\
→ Research suggests focusing on **{bottleneck}** type optimizations.\n\
→ Cite research sources in your Retrieval Reasoning using [SRC] tags.\n",
                bottleneck = ro.bottleneck.as_str(),
                sources = sources_list,
                preliminary = ro.preliminary_hypothesis,
            )
        }
        None => String::new(),
    };

    format!(
        r#"# Sponte Ratio — Round {round}

당신은 sponte:ratio 에이전트입니다. 실험 결과를 분석하고 다음 가설을 생성합니다.
{dual_score_section}{research_section}
## goal.md
{program_md}
{alignment_reminder}

## memory.md 현재 상태
### Confirmed Facts
{confirmed}

### Active Hypotheses
{active}

### Rejected Hypotheses
{rejected}

### Bad Patterns (반복 방지 — 이 패턴을 반복하지 마세요)
{bad}

### Useful Patterns
{useful}

### Strategy Skills (검증된 전략 패턴 — 우선 재활용)
{strategy_skills}

## 최근 실험 결과
{recent_results_summary}

## 다양성 규칙
- 위 가설들과 **다른 파일, 다른 접근법**을 시도하라
- 동일 파일·동일 패턴 3연속 반복 시 반드시 방향 전환
- 다양성 우선순위: 다른 파일 > 다른 기법 > 다른 범위

## 출력 형식 (반드시 이 형식으로)

### Retrieval Reasoning
- What we already know: (memory.md Confirmed Facts 인용, [RN] 태그 사용)
- What remains uncertain: (memory.md Active Hypotheses 참조)
- Goal of this experiment:
- Expected evidence type:
- What would falsify current approach:

### Analysis
- KEEP 패턴:
- DISCARD 패턴:
- 수렴 방향:
- Wasted efforts: (Bad Patterns 참조)

### Hypothesis
- What: (구체적 변경 내용, 파일 경로 포함)
- Why: (Retrieval Reasoning과 연결, [RN] 태그 사용)
- Expected: (예상 결과 — 반드시 metric 변화 방향과 크기 명시, 예: "reduce warnings by 10")
- Risk: (실패 시 배울 수 있는 것)

⚠ Checkpoint 검증: 가설은 반드시 (1) 수정할 구체적 파일 경로, (2) 예상 metric 변화 방향과 크기를 포함해야 함. 누락 시 Pre-Corpus checkpoint에서 거부됩니다.

## Budget
Aim to complete in 10-15 tool calls.
"#,
        confirmed = format_entries(&mem.confirmed_facts),
        active = format_entries(&mem.active_hypotheses),
        rejected = format_entries(&mem.rejected_hypotheses),
        bad = format_entries(&mem.bad_patterns),
        useful = format_entries(&mem.useful_patterns),
        strategy_skills = format_entries(&mem.strategy_skills),
        alignment_reminder = if round > 0 && round.is_multiple_of(5) {
            let goal_preview: String = program_md.chars().take(200).collect();
            format!("\nALIGNMENT CHECK: goal summary: {}\nEnsure your hypothesis directly addresses this goal.", goal_preview.lines().next().unwrap_or(""))
        } else {
            String::new()
        },
    )
}

/// Build prompt for sponte:corpus — hypothesis implementation
pub fn build_corpus_prompt(hypothesis: &str, program_md: &str, track: &str) -> String {
    let commit_prefix = match track {
        "spec" => "sponte[spec]",
        "policy" => "sponte[policy]",
        _ => "sponte",
    };

    let policy_rules = if track == "policy" {
        "- 정책 파일만 수정\n- 전면 재작성 금지\n- 한 번에 하나의 정책 패치만\n- 최소 wording/rule diff만 허용\n"
    } else {
        ""
    };

    format!(
        r#"# Sponte Corpus — 가설 구현

당신은 sponte:corpus 에이전트입니다. 아래 가설을 코드/스펙으로 구현합니다.

## 규칙 (CRITICAL — 반드시 준수)
- goal.md의 수정 가능한 파일만 수정
- 수정 불가 파일은 절대 건드리지 않음
- 한 번에 하나의 변경만
- 단순성 우선 — 동일 개선이면 더 단순한 구현
- **파일을 전부 읽지 마라** — 가설에 명시된 파일만 열어라
- **탐색 금지** — 코드베이스를 브라우징/탐색하지 마라. 가설의 지시대로만 수정
- **sed/awk 우선** — 대량 치환은 Bash의 sed 사용. Edit tool로 하나씩 수정하지 마라
{policy_rules}- 완료 후 반드시: git add -A && git commit -m "{commit_prefix}: {{가설 설명}}"

## goal.md
{program_md}

## 구현할 가설
{hypothesis}

## Budget
**15-20 tool calls**. 20을 초과하면 즉시 중단하고 commit.

즉시 구현을 시작하세요. 탐색하지 말고 바로 수정하세요. 완료 후 git commit.
"#
    )
}

/// Build prompt for sponte:ratio Belief Update
pub fn build_ratio_belief_update_prompt(
    mem: &Memory,
    experiment_description: &str,
    verdict: &str,
    metric_before: f64,
    metric_after: f64,
    round: u32,
    direction: &str,
) -> String {
    let viz = super::matrix::render_before_after(metric_before, metric_after, direction);
    format!(
        r#"# Sponte Ratio — Belief Update (Round {round})

실험 결과를 memory.md에 반영합니다.

## 실험 결과
- 설명: {experiment_description}
- 판정: {verdict}
- 메트릭: {metric_before} → {metric_after}
- {viz}

## 현재 memory.md
{mem_md}

## 규칙
- KEEP → Confirmed Facts에 "[R{round}] {{설명}}" 추가. Active에서 관련 가설 제거.
- DISCARD → Rejected Hypotheses에 "[R{round}] {{설명}}" 추가. Active에서 관련 가설 제거.
- CRASH → Bad Patterns에 "[R{round}] {{패턴}}" 추가.
- Useful Patterns에 재활용 가능한 패턴 발견 시 추가.
- Strategy Skills에 검증된 전략 패턴 추출: KEEP 판정에서 재사용 가능한 전략이면 "[S{{N}}] {{이름}}: {{설명}} (R{{N}}에서 검증)" 형식으로 추가.
- Open Questions에 새 의문 발생 시 추가.

## 출력 형식
수정된 memory.md 전체를 출력하세요 (# Sponte Memory 헤더부터).
"#,
        mem_md = mem.to_markdown(),
    )
}

/// Build prompt for sponte:contra — strategy skepticism
pub fn build_contra_prompt(
    experiment_summary: &str,
    mem_summary: &str,
    efficiency_summary: &str,
    lateral_thinking_mode: bool,
) -> String {
    let lateral_section = if lateral_thinking_mode {
        r#"
## Lateral Thinking 모드 (전략 3회 연속 정체)

일반 리스크 분석에 추가로, 5가지 관점에서 탈출 전략을 제시하세요:

| 관점 | 핵심 질문 |
|------|----------|
| Contrarian | "현재 가정의 반대가 맞다면?" |
| Hacker | "어떤 제약이 실은 가짜인가?" |
| Simplifier | "가장 단순한 해법은?" |
| Researcher | "증거가 실제로 있는가?" |
| Architect | "처음부터 다시 설계한다면?" |

## Lateral Thinking 출력 (각 관점에서 1줄씩)
"#
    } else {
        ""
    };

    format!(
        r#"# Sponte Contra — 전략 의심

당신은 sponte:contra 에이전트입니다.
실험 사이클 결과를 분석하여 "이 방향 자체가 틀린 거 아닌가?"를 판단합니다.

## 실험 결과 요약
{experiment_summary}

## memory.md 요약
{mem_summary}

## 효율 지표
{efficiency_summary}

## 출력 형식

### 수렴 판정
수렴 | 정체 | 발산 중 하나 선택 + 근거

### Pre-Mortem
> 이 전략을 계속하면 {{X}} 때문에 실패합니다.

### Risk Catalogue
| # | Risk | Severity | Evidence |
|---|------|----------|----------|

### goal.md 문제점
- 목표:
- 제약:
- 힌트:
{lateral_section}
### Handoff to Radix
- Top 3 전략 리스크: ...
"#
    )
}

/// Build prompt for sponte:radix — strategy redesign
pub fn build_radix_prompt(risk_catalogue: &str, program_md: &str, mem_summary: &str) -> String {
    format!(
        r#"# Sponte Radix — 전략 재설계

당신은 sponte:radix 에이전트입니다.
Contra의 리스크 카탈로그를 받아 다음 전략을 제안합니다.

## Contra Risk Catalogue
{risk_catalogue}

## 현재 goal.md
{program_md}

## memory.md 요약
{mem_summary}

## 규칙
- 한 번에 하나만 변경: 목표 OR 가중치 OR 수정 범위 OR 메트릭 재정의
- Contra 리스크를 무시하지 않는다
- meta.toml 수정은 절대 금지 (Level 0 Frozen)
- metric.toml 수정 가능 (Level 1.5 — Meta Agent 권한)
  - 단, keep_threshold, extract_pattern, crash_pattern, timeout만 수정 가능
  - metric command 자체(measure-design.sh)의 측정 로직 수정은 Option D로 제안
- 보수적 접근 — 점진적 피벗

## 출력 형식 (택 1)

### Option A: goal.md 목표 변경
- Before: "현재 목표"
- After: "제안 목표"
- Why:

### Option B: 메트릭 가중치 조정
- Before: 현재 가중치
- After: 제안 가중치
- Why:

### Option C: 수정 범위 변경
- Before: 현재 범위
- After: 제안 범위
- Why:

### Option D: 메트릭 재정의 (metric.toml 수정)
- Before: 현재 메트릭 설정
- After: 제안 메트릭 설정 (TOML 형식)
- Why: (왜 현재 메트릭이 부적절한지 근거 제시)
- Safety: (meta.toml 불변 조건과 충돌하지 않는지 확인)

### Selected: (A/B/C/D)
### Expected: 다음 실험 사이클 예상 변화
"#
    )
}

/// Build prompt for force conclusion when --rounds limit is reached
pub fn build_force_output_prompt(mem: &Memory, program_md: &str, total_rounds: u32) -> String {
    format!(
        r#"# Sponte Force Conclusion — {total_rounds} rounds completed

You have reached the round limit. Based on everything learned, produce your best conclusion.

## goal.md
{program_md}

## Accumulated Knowledge
### Confirmed Facts
{confirmed}

### Useful Patterns
{useful}

### Strategy Skills
{strategy_skills}

### Rejected Hypotheses
{rejected}

### Bad Patterns
{bad}

## Instructions
Summarize:
1. Best approach found (cite [RN] tags)
2. Remaining uncertainties
3. Recommended next steps if more rounds were available

Output as markdown under a '## Force Conclusion' heading.

## Budget
Aim to complete in 5 tool calls.
"#,
        confirmed = format_entries(&mem.confirmed_facts),
        useful = format_entries(&mem.useful_patterns),
        strategy_skills = format_entries(&mem.strategy_skills),
        rejected = format_entries(&mem.rejected_hypotheses),
        bad = format_entries(&mem.bad_patterns),
    )
}

/// Format a list of entries as markdown bullet points
pub fn format_entries(entries: &[String]) -> String {
    if entries.is_empty() {
        "(없음)".to_string()
    } else {
        entries
            .iter()
            .map(|e| format!("- {e}"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Parse Ratio output to extract hypothesis section
pub fn extract_hypothesis_from_ratio_output(output: &str) -> Result<String, String> {
    let marker = "### Hypothesis";
    let start = output
        .find(marker)
        .ok_or("Ratio 출력에서 ### Hypothesis 섹션을 찾을 수 없음")?;

    let section = &output[start + marker.len()..];

    // Take until next ### or end
    let end = section.find("\n### ").unwrap_or(section.len());
    let hypothesis = section[..end].trim().to_string();

    if hypothesis.is_empty() {
        return Err("Ratio 가설이 비어있음".to_string());
    }

    Ok(hypothesis)
}

/// Parse Ratio Belief Update output to extract updated memory.md
pub fn extract_mem_md_from_ratio_output(output: &str) -> Result<String, String> {
    let marker = "# Sponte Memory";
    let start = output
        .find(marker)
        .ok_or("Ratio 출력에서 # Sponte Memory를 찾을 수 없음")?;
    Ok(output[start..].trim().to_string())
}

// ── Modus: hypothesis challenger ────────────────────────────────────────

/// Decision from Modus hypothesis challenger.
#[derive(Debug, Clone, PartialEq)]
pub enum ModusDecision {
    Approve,
    Revise { revised_hypothesis: String },
    Reject { reason: String },
}

/// Adversarial perspectives for Modus hypothesis challenge.
static MODUS_PERSPECTIVES: &[&str] = &[
    "Security",
    "Performance",
    "Maintainability",
    "UX",
    "Edge Cases",
    "Domain Logic",
];

/// Pick a random adversarial perspective for this round.
/// Uses round number for deterministic reproducibility.
pub fn pick_perspective(round: u32) -> &'static str {
    let idx = round as usize % MODUS_PERSPECTIVES.len();
    MODUS_PERSPECTIVES[idx]
}

/// Build prompt for sponte:modus — hypothesis challenger
pub fn build_modus_prompt(
    hypothesis: &str,
    program_md: &str,
    mem_summary: &str,
    perspective: &str,
    round: u32,
) -> String {
    format!(
        r#"# Sponte Modus — 가설 도전 (Round {round})

당신은 sponte:modus 에이전트입니다.
Ratio가 생성한 가설을 '{perspective}' 관점에서 도전합니다.

## 당신의 관점: {perspective}

이 관점에서 가설의 약점, 누락, 위험을 찾아내세요.

## goal.md
{program_md}

## memory.md 요약
{mem_summary}

## 도전할 가설
{hypothesis}

## 판정 기준

### APPROVE
가설이 명확하고, 검증 가능하며, 이 관점에서 심각한 결함이 없는 경우.

### REVISE
가설의 방향은 맞지만 구체성이 부족하거나, 이 관점에서 보완이 필요한 경우.
수정된 가설을 제시하세요.

### REJECT
가설이 근거 없거나, 모순되거나, 이 관점에서 치명적 결함이 있는 경우.
명확한 이유를 제시하세요.

## 출력 형식 (반드시 이 형식으로)

### Decision
APPROVE | REVISE | REJECT

### Reasoning
{perspective} 관점에서의 분석 (2-3문장)

### Revised Hypothesis (REVISE인 경우만)
### Hypothesis
- What: (구체적 변경 내용, 파일 경로 포함)
- Why: (근거)
- Expected: (예상 결과)
- Risk: (실패 시 배울 수 있는 것)
"#
    )
}

/// Parse Modus output to extract decision.
pub fn parse_modus_decision(output: &str) -> Result<ModusDecision, String> {
    let decision_marker = "### Decision";
    let decision_start = output
        .find(decision_marker)
        .ok_or("Modus 출력에서 ### Decision 섹션을 찾을 수 없음")?;

    let after_decision = &output[decision_start + decision_marker.len()..];
    let decision_end = after_decision
        .find("\n### ")
        .unwrap_or(after_decision.len());
    let decision_text = after_decision[..decision_end].trim();

    let upper = decision_text.to_uppercase();

    if upper.contains("REJECT") {
        let reasoning = extract_modus_section(output, "### Reasoning");
        Ok(ModusDecision::Reject {
            reason: reasoning.unwrap_or_else(|| "이유 없음".to_string()),
        })
    } else if upper.contains("REVISE") {
        let revised = extract_revised_hypothesis(output)?;
        Ok(ModusDecision::Revise {
            revised_hypothesis: revised,
        })
    } else if upper.contains("APPROVE") {
        Ok(ModusDecision::Approve)
    } else {
        Err(format!("알 수 없는 Modus 판정: {decision_text}"))
    }
}

/// Extract a section's text content from Modus output.
fn extract_modus_section(output: &str, marker: &str) -> Option<String> {
    let start = output.find(marker)?;
    let section = &output[start + marker.len()..];
    let end = section.find("\n### ").unwrap_or(section.len());
    let text = section[..end].trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// Extract the revised hypothesis from Modus output.
/// Uses rfind to get the LAST ### Hypothesis (the revised one).
fn extract_revised_hypothesis(output: &str) -> Result<String, String> {
    let marker = "### Hypothesis";
    let start = output
        .rfind(marker)
        .ok_or("Modus REVISE 출력에서 ### Hypothesis 섹션을 찾을 수 없음")?;

    let section = &output[start + marker.len()..];
    let end = section.find("\n### ").unwrap_or(section.len());
    let hypothesis = section[..end].trim().to_string();

    if hypothesis.is_empty() {
        return Err("Modus 수정 가설이 비어있음".to_string());
    }

    Ok(hypothesis)
}
