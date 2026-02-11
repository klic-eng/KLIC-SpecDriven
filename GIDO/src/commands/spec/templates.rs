//! 스펙 템플릿 생성 함수
//!
//! 마켓플레이스 템플릿 파일을 컴파일 타임에 임베드(`include_str!`)하여 사용합니다.
//! 템플릿 위치: `marketplace/plugins/gido/templates/gido/`

use crate::utils::{TaskSize, PdcaLevel, LanguageTier};
use super::helpers::Requirement;
use super::scan::ScanResult;

// ─── 컴파일 타임 임베드 ────────────────────────────────────────────────────
const TPL_REQUIREMENTS: &str = include_str!("../../../marketplace/plugins/gido/templates/gido/requirements.md");
const TPL_DESIGN:       &str = include_str!("../../../marketplace/plugins/gido/templates/gido/design.md");
const TPL_TASKS:        &str = include_str!("../../../marketplace/plugins/gido/templates/gido/tasks.md");
const TPL_ACCEPTANCE:   &str = include_str!("../../../marketplace/plugins/gido/templates/gido/acceptance.md");
const TPL_CONSTITUTION: &str = include_str!("../../../marketplace/plugins/gido/templates/gido/constitution.md");
const TPL_STEERING:     &str = include_str!("../../../marketplace/plugins/gido/templates/gido/steering.md");

// ─── 헬퍼 함수 ────────────────────────────────────────────────────────────

/// 템플릿 파일 상단의 YAML frontmatter(`---...---`)를 제거하고 본문만 반환합니다.
/// frontmatter가 없으면 전체 내용을 그대로 반환합니다.
fn strip_template_frontmatter(content: &str) -> &str {
    let lines: Vec<&str> = content.lines().collect();
    // 첫 줄이 `---`이면 닫는 `---`를 찾아 본문 시작 위치를 결정
    if lines.first().map(|l| l.trim() == "---").unwrap_or(false) {
        for (i, line) in lines.iter().enumerate().skip(1) {
            if line.trim() == "---" {
                // i+1 번째 줄부터가 본문
                let body_start = lines[..=i].iter().map(|l| l.len() + 1).sum::<usize>();
                return content[body_start..].trim_start_matches('\n');
            }
        }
    }
    content
}

/// `{{variable}}` 형태의 플레이스홀더를 치환합니다.
fn render(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (key, val) in vars {
        let placeholder = format!("{{{{{}}}}}", key);
        out = out.replace(&placeholder, val);
    }
    out
}

/// spec 이름을 Title Case 형태로 변환합니다. (`my-feature` → `My Feature`)
fn to_feature_name(name: &str) -> String {
    name.replace(['-', '_'], " ")
        .split_whitespace()
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// ─── requirements.md ──────────────────────────────────────────────────────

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
    // 1. 자동 분류 정보 (spec frontmatter YAML 내부에 삽입)
    let classification_section = build_classification_section(task_size, pdca_level, scan_result);

    // 2. spec frontmatter 생성
    let frontmatter = format!(r#"---
# ═══════════════════════════════════════════════════════════════════════════════
# GIDO Spec Frontmatter - Multi-Platform Compatible
# Template: marketplace/plugins/gido/templates/gido/requirements.md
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

# 영향 분석용 관련 파일
related_files:
  - "src/commands/{name}/mod.rs"
  - "web/src/pages/{name}/index.tsx"
{classification_section}
# 플랫폼 설정
platforms:
  claude: {{ enabled: true, model: sonnet }}
  gemini: {{ enabled: true, model: auto }}
  codex: {{ enabled: true, model: codex }}

# AI 어시스턴트 지시사항
instructions:
  language: ko
  style: concise
  format: ears
  tdd: true

tags: [gido, spec-driven, {name}]
refs: []

---

"#, name=name, date=date, classification_section=classification_section);

    // 3. 템플릿 본문 (frontmatter 제거 후 변수 치환)
    let feature_name = to_feature_name(name);
    let body_raw = strip_template_frontmatter(TPL_REQUIREMENTS);
    let body = render(body_raw, &[
        ("스펙명",      name),
        ("기능명",     &feature_name),
        ("날짜",       date),
    ]);

    // 4. PDCA 가이드라인 배너 (있을 경우)
    let pdca_banner = build_pdca_banner(pdca_level);

    // 5. 사용자가 입력한 description + requirements 섹션 추가
    let user_section = build_user_requirements_section(description, requirements, name);

    format!("{frontmatter}{pdca_banner}{body}{user_section}")
}

fn build_classification_section(
    task_size: Option<&TaskSize>,
    pdca_level: Option<&PdcaLevel>,
    scan_result: Option<&ScanResult>,
) -> String {
    if let (Some(ts), Some(pl)) = (task_size, pdca_level) {
        if let Some(r) = scan_result {
            format!(r#"
# 자동 분류 결과 (--auto-classify)
auto_classification:
  enabled: true
  task_size: {}
  pdca_level: {}
  scan_stats:
    files: {}
    lines: {}
  tier_breakdown:
    tier1: {}
    tier2: {}
    tier3: {}
    tier4: {}
    experimental: {}
"#,
                ts.name(), pl.name(),
                r.file_count, r.total_lines,
                r.tier_breakdown.tier1, r.tier_breakdown.tier2,
                r.tier_breakdown.tier3, r.tier_breakdown.tier4,
                r.tier_breakdown.experimental,
            )
        } else {
            format!(r#"
# 자동 분류 결과 (--auto-classify)
auto_classification:
  enabled: true
  task_size: {}
  pdca_level: {}
"#, ts.name(), pl.name())
        }
    } else {
        r#"
# 자동 분류 (--auto-classify 미사용)
auto_classification:
  enabled: false
"#.to_string()
    }
}

fn build_pdca_banner(pdca_level: Option<&PdcaLevel>) -> String {
    match pdca_level {
        Some(PdcaLevel::Light)       => "> 💡 **PDCA 가이드**: Minor Change - PDCA 선택적. 바로 구현 가능.\n\n".to_string(),
        Some(PdcaLevel::Recommended) => "> ⚠️ **PDCA 가이드**: Feature 수준 - design.md 작성 권장.\n\n".to_string(),
        Some(PdcaLevel::Required)    => "> 🔴 **PDCA 가이드**: Major Feature - design.md 작성 필수.\n\n".to_string(),
        _ => String::new(),
    }
}

fn build_user_requirements_section(description: &str, requirements: &[Requirement], name: &str) -> String {
    if description.is_empty() && requirements.is_empty() {
        return String::new();
    }

    let mut section = "\n---\n\n## 초기 요구사항 (생성 시 입력)\n\n".to_string();

    if !description.is_empty() {
        section.push_str(&format!("> {}\n\n", description));
    }

    for (idx, req) in requirements.iter().enumerate() {
        let (icon, tier, rfc) = match req.priority.to_lowercase().as_str() {
            "must" | "critical" | "high" => ("🟢", "MVP",     "SHALL"),
            "should" | "medium"          => ("🔵", "Core",    "SHALL"),
            _                            => ("🟡", "Product", "SHOULD"),
        };

        section.push_str(&format!("{} **[{}]** {}\n", icon, req.id, tier));
        section.push_str(&format!(
            "When {}, 시스템은 **{}** {}해야 한다.\n",
            req.title.to_lowercase(),
            rfc,
            req.description.trim_end_matches('.'),
        ));
        section.push_str("- **검증 기준**:\n");
        section.push_str("  - [ ] 성공 시나리오 테스트\n");
        section.push_str("  - [ ] 실패 시나리오 테스트\n");
        if idx < requirements.len() - 1 {
            section.push('\n');
        }
    }

    section.push_str(&format!("\n---\n\n## 관련 문서\n\n"));
    section.push_str(&format!("- [설계 문서](design.md) - {} 아키텍처\n", name));
    section.push_str(&format!("- [구현 태스크](tasks.md) - {} 구현 계획\n", name));
    section.push_str(&format!("- [인수 조건](acceptance.md) - {} 검증 시나리오\n", name));

    section
}

// ─── design.md ────────────────────────────────────────────────────────────

/// design.md 생성 (마켓플레이스 템플릿 기반)
pub fn generate_design_md(name: &str, date: &str) -> String {
    let frontmatter = format!(r#"---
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

"#, name=name, date=date);

    let feature_name = to_feature_name(name);
    let body = render(
        strip_template_frontmatter(TPL_DESIGN),
        &[
            ("스펙명",      name),
            ("기능명",     &feature_name),
            ("날짜",       date),
        ],
    );

    format!("{frontmatter}{body}")
}

// ─── tasks.md ─────────────────────────────────────────────────────────────

/// tasks.md 생성 (TDD 가이드라인 포함, 마켓플레이스 템플릿 기반)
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

    let frontmatter = format!(r#"---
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

"#, name=name, date=date, tdd_config=tdd_config);

    let feature_name = to_feature_name(name);
    let body = render(
        strip_template_frontmatter(TPL_TASKS),
        &[
            ("스펙명",      name),
            ("기능명",     &feature_name),
            ("날짜",       date),
        ],
    );

    // TDD 가이드라인 배너를 본문 앞에 삽입
    let tdd_banner = format!(
        "> 💡 **{}** - {}\n\n{}\n\n",
        tdd_guideline.level.description(),
        tdd_guideline.notes,
        tdd_guideline.to_checklist(),
    );

    format!("{frontmatter}{tdd_banner}{body}")
}

// ─── acceptance.md ────────────────────────────────────────────────────────

/// acceptance.md 생성 (마켓플레이스 템플릿 기반 + 요구사항별 시나리오)
pub fn generate_acceptance_md(name: &str, date: &str, requirements: &[Requirement]) -> String {
    let frontmatter = format!(r#"---
id: {name}-acceptance
title: "{name} 인수 조건"
version: "1.0.0"
type: acceptance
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
  format: gherkin
tags: [acceptance, testing, {name}]
---

"#, name=name, date=date);

    let feature_name = to_feature_name(name);
    let body = render(
        strip_template_frontmatter(TPL_ACCEPTANCE),
        &[
            ("spec_id",      name),
            ("스펙명",      name),
            ("기능명",     &feature_name),
            ("날짜",       date),
            ("author",       "GIDO CLI"),
        ],
    );

    // 사용자가 입력한 요구사항에 대한 시나리오를 본문 뒤에 추가
    let scenarios = build_acceptance_scenarios(name, requirements);

    format!("{frontmatter}{body}{scenarios}")
}

fn build_acceptance_scenarios(name: &str, requirements: &[Requirement]) -> String {
    if requirements.is_empty() {
        return String::new();
    }

    let mut out = "\n---\n\n## 초기 요구사항별 인수 시나리오\n\n".to_string();

    for (idx, req) in requirements.iter().enumerate() {
        let ac_id = format!("AC-{:03}", idx + 1);
        out.push_str(&format!("### {} - {}\n\n", ac_id, req.title));
        out.push_str(&format!("**요구사항 ID**: {}\n\n", req.id));
        out.push_str("```gherkin\n");
        out.push_str("Given 사용자가 시스템에 접근한 상태에서\n");
        out.push_str(&format!("When {}을(를) 수행하면\n", req.title));
        out.push_str("Then 요청이 성공적으로 처리되어야 한다\n");
        out.push_str("And 결과가 올바르게 반환되어야 한다\n");
        out.push_str("```\n\n");
    }

    out.push_str("---\n\n## 검증 요약\n\n");
    out.push_str("| 요구사항 | 인수 조건 | 테스트 상태 | 비고 |\n");
    out.push_str("|----------|----------|------------|------|\n");
    for (idx, req) in requirements.iter().enumerate() {
        out.push_str(&format!("| {} | AC-{:03} | 대기 | - |\n", req.id, idx + 1));
    }
    out.push_str(&format!("\n> 추가 시나리오는 [{}/acceptance.md]에서 계속 작성하세요.\n", name));

    out
}

// ─── constitution.md ──────────────────────────────────────────────────────

/// constitution.md 생성 (K-SPEC-004: 모든 스펙은 헌법 준수 요구사항 포함)
pub fn generate_constitution_md(name: &str, date: &str) -> String {
    let frontmatter = format!(r#"---
id: {name}-constitution
title: "{name} 헌법 준수"
version: "1.0.0"
type: constitution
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
  enforcement: strict

context_files:
  required:
    - path: "./CLAUDE.md"
      when: "always"
      purpose: "프로젝트 구조, 빌드 명령어, 코딩 규칙"
    - path: "./AGENTS.md"
      when: "if_exists"
      purpose: "에이전트별 역할과 협업 규칙"
  recommended:
    - path: "./.gido/config/constitution.toml"
      when: "on_violation"
      purpose: "상세 헌법 규칙"
    - path: "./.gido/specs/{name}/requirements.md"
      when: "before_implementation"
      purpose: "요구사항 확인"

ai_instructions: |
  1. 코드 작성 전: CLAUDE.md를 읽고 프로젝트 규칙 숙지
  2. 협업 시: AGENTS.md를 읽고 역할 분담 확인
  3. 구현 시: requirements.md의 해당 요구사항 ID 확인
  4. 커밋 전: 헌법 위반 여부 자체 점검

tags: [constitution, compliance, klaw, {name}]
---

"#, name=name, date=date);

    let body = render(
        strip_template_frontmatter(TPL_CONSTITUTION),
        &[
            ("프로젝트명",      name),
            ("날짜",           date),
            ("스펙명",         name),
        ],
    );

    format!("{frontmatter}{body}")
}

// ─── steering.md ──────────────────────────────────────────────────────────

/// steering.md 생성 (Product/Tech/Structure 3축 방향 정의 문서)
pub fn generate_steering_md(name: &str, date: &str) -> String {
    let frontmatter = format!(r#"---
id: {name}-steering
title: "{name} Steering Document"
version: "1.0.0"
type: steering
status: draft
created: {date}
updated: {date}
spec_id: {name}
depends: []
platforms:
  claude: {{ enabled: true, model: sonnet }}
  gemini: {{ enabled: true, model: auto }}
  codex: {{ enabled: true, model: codex }}
instructions:
  language: ko
  axes: [product, tech, structure]
  fill_before: requirements
tags: [steering, product, tech, structure, {name}]
---

"#, name=name, date=date);

    let feature_name = to_feature_name(name);
    let body = render(
        strip_template_frontmatter(TPL_STEERING),
        &[
            ("스펙명",      name),
            ("기능명",     &feature_name),
            ("날짜",       date),
        ],
    );

    format!("{frontmatter}{body}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_template_frontmatter_removes_yaml_header() {
        let input = "---\nkey: value\nother: x\n---\n\n# Title\n\nBody";
        let body = strip_template_frontmatter(input);
        assert!(body.starts_with("# Title"), "body: {}", body);
        assert!(!body.contains("key: value"));
    }

    #[test]
    fn test_render_substitutes_all_vars() {
        let tpl = "Hello {{name}}, date: {{date}}";
        let out = render(tpl, &[("name", "world"), ("date", "2026-02-10")]);
        assert_eq!(out, "Hello world, date: 2026-02-10");
    }

    #[test]
    fn test_to_feature_name_converts_hyphen_and_underscore() {
        assert_eq!(to_feature_name("my-cool-feature"), "My Cool Feature");
        assert_eq!(to_feature_name("user_auth"), "User Auth");
        assert_eq!(to_feature_name("simple"), "Simple");
    }

    #[test]
    fn test_generate_requirements_md_contains_template_content() {
        let md = generate_requirements_md_with_classification(
            "test-spec", "2026-02-10", "Test feature", &[], "default",
            None, None, None,
        );
        assert!(md.contains("---"), "should have spec frontmatter");
        assert!(md.contains("id: test-spec"), "should have spec id");
        assert!(md.contains("Test Spec"), "feature name substituted");
        assert!(md.contains("test-spec"), "spec-name substituted");
        assert!(md.contains("2026-02-10"), "date substituted");
        assert!(md.contains("EARS + RFC 2119"), "template content present");
    }

    #[test]
    fn test_generate_design_md_contains_template_content() {
        let md = generate_design_md("my-feature", "2026-02-10");
        assert!(md.contains("id: my-feature-design"));
        assert!(md.contains("My Feature Design"), "feature name substituted");
        assert!(md.contains("mermaid"), "template mermaid content present");
    }

    #[test]
    fn test_generate_tasks_md_with_tdd_ok() {
        let md = generate_tasks_md_with_tdd("auth-service", "2026-02-10", None);
        assert!(md.contains("id: auth-service-tasks"));
        assert!(md.contains("Auth Service Tasks"), "feature name substituted");
        assert!(md.contains("TDD"), "TDD content present");
    }

    #[test]
    fn test_generate_constitution_md_substitutes_project_name() {
        let md = generate_constitution_md("my-project", "2026-02-10");
        assert!(md.contains("id: my-project-constitution"));
        assert!(md.contains("my-project"), "PROJECT_NAME substituted");
        assert!(md.contains("K-SPEC-004"), "constitution content present");
    }
}

// ─── metadata.json ─────────────────────────────────────────────────────────

/// metadata.json 생성 (스펙 메타데이터)
pub fn generate_metadata_json(
    name: &str,
    date: &str,
    description: &str,
    task_size: Option<&TaskSize>,
    pdca_level: Option<&PdcaLevel>,
) -> String {
    let feature_name = to_feature_name(name);
    let size = task_size.map(|t| t.name()).unwrap_or("unknown");
    let pdca = pdca_level.map(|p| p.name()).unwrap_or("none");

    format!(r##"{{
  "id": "{name}",
  "name": "{feature_name}",
  "description": "{description}",
  "version": "1.0.0",
  "status": "draft",
  "tier": "mvp",
  "created": "{date}",
  "updated": "{date}",
  "classification": {{
    "task_size": "{size}",
    "pdca_level": "{pdca}"
  }},
  "authors": [],
  "reviewers": [],
  "stakeholders": [],
  "tags": [],
  "dependencies": [],
  "related_specs": []
}}"##)
}

// ─── Interactive Template Generation ───────────────────────────────────────────

/// steering.md 생성 (인터랙티브 모드)
pub fn generate_steering_md_custom(
    name: &str,
    date: &str,
    product_users: &str,
    product_goal: &str,
    tech_architecture: &str,
    tech_stack: &str,
    team_structure: &str,
    development_process: &str,
) -> String {
    format!(r##"---
id: {name}-steering
title: "{name} Steering"
type: steering
status: draft
created: {date}
updated: {date}
---

# 🧭 {name} Steering Document

## Overview

Steering document defines the 3-axis strategic direction for **{name}**:

- **Product**: What are we building and why?
- **Tech**: How are we building it?
- **Structure**: Who is building it and how?

---

## Product Axis

### Target Users
{product_users}

### Product Goal
{product_goal}

---

## Tech Axis

### Architecture Style
**{tech_architecture}**

### Tech Stack
{tech_stack}

---

## Structure Axis

### Team Structure
**{team_structure}**

### Development Process
{development_process}

---

*Last Updated: {date}*
"##)
}

/// requirements.md 생성 (인터랙티브 모드)
pub fn generate_requirements_md_interactive(
    name: &str,
    date: &str,
    purpose: &str,
    scope: &str,
    requirements: &[crate::commands::spec::interactive::RequirementEntry],
    task_size: Option<&TaskSize>,
    pdca_level: Option<&PdcaLevel>,
) -> String {
    let feature_name = to_feature_name(name);

    // 요구사항 섹션 생성
    let mut requirements_md = String::new();
    for req in requirements {
        requirements_md.push_str(&format!("{}\n\n", req.full_text()));
    }

    // 분류 섹션 생성
    let classification_section = build_interactive_classification_section(task_size, pdca_level);

    format!(r##"---
id: {name}
title: "{feature_name} Requirements"
version: "1.0.0"
tier: mvp
status: draft
created: {date}
updated: {date}
type: requirements
---

# 📄 {feature_name} Requirements

## Overview

### Purpose
{purpose}

### Scope
{scope}

---

## Functional Requirements

{requirements_md}

---

## Classification

{classification_section}

---

*Last Updated: {date}*
"##)
}

fn build_interactive_classification_section(
    task_size: Option<&TaskSize>,
    pdca_level: Option<&PdcaLevel>,
) -> String {
    let mut section = String::new();

    if let Some(ts) = task_size {
        section.push_str(&format!("**Task Size**: {}\n", ts.name()));
        section.push_str(&format!("**Description**: {}\n\n", ts.description()));
    }

    if let Some(pl) = pdca_level {
        section.push_str(&format!("**PDCA Level**: {}\n", pl.name()));
        section.push_str(&format!("**Guidance**: {}\n\n", pl.guidance(1000)));
    }

    if section.trim().is_empty() {
        "미분류 (Classification 정보 없음)".to_string()
    } else {
        section
    }
}

/// design.md 생성 (인터랙티브 모드)
pub fn generate_design_md_interactive(
    name: &str,
    date: &str,
    architecture: &str,
    components: &str,
    data_models: &str,
    api_style: &str,
    database: &str,
) -> String {
    let feature_name = to_feature_name(name);

    format!(r##"---
id: {name}-design
title: "{feature_name} Design"
type: design
status: draft
created: {date}
updated: {date}
---

# 📐 {feature_name} Technical Design

## Overview

Technical design document for **{name}** feature.

---

## Architecture

### Architecture Pattern
**{architecture}**

### Components
{components}

---

## Data Model

{data_models}

---

## API Design

### API Style
**{api_style}**

### Endpoints
(TBD - 구현 시 확정)

---

## Database

### Database Selection
**{database}**

### Schema Design
(TBD - 구현 시 확정)

---

## Security

- Authentication: (TBD)
- Authorization: (TBD)
- Data Encryption: (TBD)

---

*Last Updated: {date}*
"##)
}

/// tasks.md 생성 (인터랙티브 모드)
pub fn generate_tasks_md_interactive(
    name: &str,
    date: &str,
    task_list: &str,
) -> String {
    let feature_name = to_feature_name(name);

    format!(r##"---
id: {name}-tasks
title: "{feature_name} Tasks"
type: tasks
status: draft
created: {date}
updated: {date}
---

# ✅ {feature_name} Implementation Tasks

## Overview

Implementation tasks for **{name}** feature.

---

## Task List

{task_list}

---

## TDD Guidelines

1. **RED**: 실패하는 테스트 먼저 작성
2. **GREEN**: 테스트 통과하는 최소 구현
3. **REFACTOR**: 코드 리팩토링

---

## Definition of Done

- [ ] All requirements implemented
- [ ] All tests passing
- [ ] Code reviewed
- [ ] Documentation updated

---

*Last Updated: {date}*
"##)
}

/// acceptance.md 생성 (인터랙티브 모드)
pub fn generate_acceptance_md_interactive(
    name: &str,
    date: &str,
    acceptance_criteria: &str,
) -> String {
    let feature_name = to_feature_name(name);

    format!(r##"---
id: {name}-acceptance
title: "{feature_name} Acceptance Criteria"
type: acceptance
status: draft
created: {date}
updated: {date}
---

# 🧪 {feature_name} Acceptance Criteria

## Overview

Acceptance criteria for **{name}** feature.

---

## Acceptance Criteria

{acceptance_criteria}

---

## Test Scenarios

### Scenario 1: Basic Flow
- **Given**: 사용자가 로그인 정보를 입력한다
- **When**: 로그인 버튼을 클릭한다
- **Then**: 메인 화면으로 이동한다

### Scenario 2: Error Handling
- **Given**: 사용자가 잘못된 비밀번호를 입력한다
- **When**: 로그인 버튼을 클릭한다
- **Then**: 에러 메시지가 표시된다

---

## Definition of Done

- [ ] All acceptance criteria met
- [ ] No critical bugs
- [ ] Performance requirements met
- [ ] Security requirements met

---

*Last Updated: {date}*
"##)
}
