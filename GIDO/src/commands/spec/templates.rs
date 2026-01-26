//! 스펙 템플릿 생성 함수

use crate::utils::{TaskSize, PdcaLevel, LanguageTier};
use super::helpers::Requirement;
use super::scan::ScanResult;

/// requirements.md 생성 (자동 분류 정보 포함)
pub fn generate_requirements_md_with_classification(
    name: &str,
    date: &str,
    description: &str,
    requirements: &[Requirement],
    _template: &str,
    task_size: Option<&TaskSize>,
    pdca_level: Option<&PdcaLevel>,
    scan_result: Option<&ScanResult>,
) -> String {
    let mut md = String::new();

    // 자동 분류 정보 섹션
    let classification_section = if let (Some(ts), Some(pl)) = (task_size, pdca_level) {
        let scan_info = scan_result.map(|r| format!(r#"
# 자동 분류 결과 (--auto-classify)
auto_classification:
  enabled: true
  task_size: {}              # quick_fix | minor_change | feature | major_feature
  pdca_level: {}             # none | light | recommended | required
  scan_stats:
    files: {}
    lines: {}
  tier_breakdown:
    tier1: {}                # AI-Native (py, ts, js)
    tier2: {}                # Mainstream (go, rs, dart)
    tier3: {}                # Domain (java, swift, c)
    tier4: {}                # Legacy (php, rb, cs)
    experimental: {}
"#,
            ts.name(),
            pl.name(),
            r.file_count,
            r.total_lines,
            r.tier_breakdown.tier1,
            r.tier_breakdown.tier2,
            r.tier_breakdown.tier3,
            r.tier_breakdown.tier4,
            r.tier_breakdown.experimental,
        )).unwrap_or_else(|| format!(r#"
# 자동 분류 결과 (--auto-classify)
auto_classification:
  enabled: true
  task_size: {}              # quick_fix | minor_change | feature | major_feature
  pdca_level: {}             # none | light | recommended | required
"#,
            ts.name(),
            pl.name(),
        ));
        scan_info
    } else {
        r#"
# 자동 분류 (--auto-classify 미사용)
auto_classification:
  enabled: false
"#.to_string()
    };

    // Frontmatter
    md.push_str(&format!(r#"---
# ═══════════════════════════════════════════════════════════════════════════════
# GIDO Spec Frontmatter - Multi-Platform Compatible
# Platforms: Claude Code, Gemini CLI, OpenAI Codex
# ═══════════════════════════════════════════════════════════════════════════════

# 기본 식별 정보
id: {name}
title: "{name}"
version: "1.0.0"

# 스펙 메타데이터
type: requirements
status: draft
priority: high

# 날짜 정보
created: {date}
updated: {date}

# 의존성
depends: []
{classification_section}
# 플랫폼 설정
platforms:
  claude:
    enabled: true
    model: sonnet
    features: [spec-driven, tdd, code-review]
  gemini:
    enabled: true
    model: auto
    features: [code-generation, analysis]
  codex:
    enabled: true
    model: codex
    features: [completion, edit]

# AI 어시스턴트 지시사항
instructions:
  language: ko
  style: concise
  format: ears
  tdd: true

# 태그
tags: [gido, spec-driven, {name}]

# 참조
refs: []

---

"#, name=name, date=date, classification_section=classification_section));

    // 헤더
    md.push_str(&format!("# {} 요구사항\n\n", name));
    md.push_str(&format!("> {}\n\n", description));

    // PDCA 가이드라인
    if let Some(pl) = pdca_level {
        let guidance = match pl {
            PdcaLevel::None => "",
            PdcaLevel::Light => "> 💡 **PDCA 가이드**: Minor Change - PDCA 선택적. 바로 구현 가능.\n\n",
            PdcaLevel::Recommended => "> ⚠️ **PDCA 가이드**: Feature 수준 - design.md 작성 권장.\n\n",
            PdcaLevel::Required => "> 🔴 **PDCA 가이드**: Major Feature - design.md 작성 필수.\n\n",
        };
        if !guidance.is_empty() {
            md.push_str(guidance);
        }
    }

    md.push_str("---\n\n");
    md.push_str("## 기능 요구사항\n\n");

    for req in requirements {
        md.push_str(&format!("### {}: {}\n\n", req.id, req.title));
        md.push_str(&format!("{} ({})\n\n", req.description, req.priority));
        md.push_str("**검증 기준:**\n");
        md.push_str("- [ ] 성공 시나리오 테스트\n");
        md.push_str("- [ ] 실패 시나리오 테스트\n");
        md.push_str("- [ ] 엣지 케이스 테스트\n\n");
    }

    md.push_str("---\n\n## 비기능 요구사항\n\n");
    md.push_str("- **성능**: 응답 시간 200ms 이내 (SHOULD)\n");
    md.push_str("- **보안**: 인증/인가 필수 (MUST)\n");
    md.push_str("- **가용성**: 99.9% uptime (SHOULD)\n\n");
    md.push_str("---\n\n## 제약사항\n\n");
    md.push_str("- 기존 시스템과의 호환성 유지\n");
    md.push_str("- 프로젝트 코딩 가이드라인 준수\n");

    md
}

/// design.md 생성
pub fn generate_design_md(name: &str, date: &str) -> String {
    format!(r#"---
id: {name}-design
title: "{name} 설계 문서"
version: "1.0.0"
type: design
status: draft
created: {date}
updated: {date}
spec_id: {name}
depends: [{name}]
platforms:
  claude: {{ enabled: true, model: sonnet }}
  gemini: {{ enabled: true, model: auto }}
  codex: {{ enabled: true, model: codex }}
instructions:
  language: ko
  diagram_tool: mermaid
tags: [design, architecture, {name}]
---

# {name} 설계 문서

## 1. 아키텍처
> 시스템 구조 설명

## 2. 데이터 모델
> 데이터 구조 정의

## 3. API 설계
> API 엔드포인트 정의

## 4. 시퀀스 다이어그램

```mermaid
sequenceDiagram
    participant User
    participant System
    User->>System: 요청
    System->>User: 응답
```

## 5. 기술 결정

| 항목 | 선택 | 근거 |
|------|------|------|
| | | |
"#, name=name, date=date)
}

/// tasks.md 생성 (TDD 가이드라인 포함)
pub fn generate_tasks_md_with_tdd(name: &str, date: &str, scan_result: Option<&ScanResult>) -> String {
    let (primary_tier, tdd_guideline) = if let Some(result) = scan_result {
        let tier = result.primary_tier;
        (tier, tier.tdd_guideline())
    } else {
        (LanguageTier::Unknown, LanguageTier::Unknown.tdd_guideline())
    };

    let frameworks = tdd_guideline.recommended_frameworks.join(", ");
    let tdd_config = format!(r#"
# TDD 설정
tdd:
  tier: {}
  level: {}
  test_first: {}
  coverage_target: {}
  recommended_frameworks: [{}]
  ai_assist_level: {}
"#,
        primary_tier.name(),
        tdd_guideline.level.name(),
        tdd_guideline.test_first,
        tdd_guideline.coverage_target,
        frameworks,
        tdd_guideline.ai_assist_level,
    );

    let tdd_checklist = tdd_guideline.to_checklist();

    format!(r#"---
id: {name}-tasks
title: "{name} 구현 태스크"
version: "1.0.0"
type: tasks
status: pending
created: {date}
updated: {date}
spec_id: {name}
design_id: {name}-design
depends: [{name}, {name}-design]
platforms:
  claude: {{ enabled: true, model: sonnet }}
  gemini: {{ enabled: true, model: auto }}
  codex: {{ enabled: true, model: codex }}
instructions:
  language: ko
  methodology: tdd
  test_framework: auto
  commit_style: conventional
{tdd_config}
progress:
  total_tasks: 9
  completed: 0
  percentage: 0
tags: [tasks, implementation, {name}]
---

# {name} 구현 태스크

## TDD 가이드라인

> 💡 **{tier_desc}** - {notes}

{tdd_checklist}

---

## Phase 1: 기반 구조
- [ ] 1.1 프로젝트 구조 설정
- [ ] 1.2 데이터 모델 정의
- [ ] 1.3 기본 테스트 설정

## Phase 2: 핵심 기능
- [ ] 2.1 핵심 로직 구현
- [ ] 2.2 단위 테스트 작성
- [ ] 2.3 통합 테스트 작성

## Phase 3: 완성
- [ ] 3.1 에러 처리
- [ ] 3.2 문서화
- [ ] 3.3 최종 검증

---

## 진행 상황

| Phase | 상태 | 완료율 |
|-------|------|--------|
| 1 | 대기 | 0% |
| 2 | 대기 | 0% |
| 3 | 대기 | 0% |
"#, name=name, date=date, tdd_config=tdd_config,
    tier_desc=tdd_guideline.level.description(),
    notes=tdd_guideline.notes,
    tdd_checklist=tdd_checklist)
}
