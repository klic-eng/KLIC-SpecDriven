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

# 영향 분석용 관련 파일 (Impact Analysis)
related_files:
  - "src/commands/{name}/mod.rs"
  - "src/commands/{name}/handlers.rs"
  - "web/src/pages/{name}/index.tsx"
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

    // EARS + RFC 2119 형식 가이드 추가
    md.push_str("---\n\n## EARS + RFC 2119 형식 가이드\n\n");
    md.push_str("| 패턴 | 구조 | 예시 |\n");
    md.push_str("|------|------|------|\n");
    md.push_str("| **When** (이벤트) | When <이벤트>, the <시스템> **SHALL** <반응> | When 사용자가 로그인하면, 시스템은 **SHALL** 토큰을 발급해야 한다 |\n");
    md.push_str("| **While** (상태) | While <상태>, the <시스템> **SHALL** <반응> | While 세션이 활성 상태일 때, 시스템은 **SHALL** 하트비트를 유지해야 한다 |\n");
    md.push_str("| **Where** (옵션) | Where <옵션>, the <시스템> **MAY** <반응> | Where OAuth가 설정된 경우, 시스템은 **MAY** SSO를 지원할 수 있다 |\n\n");

    // 헌법 준수 섹션 추가
    md.push_str("---\n\n## 0. 헌법 준수 (G-COR-CONST)\n\n");
    md.push_str("### 0.1 GIDO 개발 규칙\n\n");
    md.push_str("✅ **[G-COR-CONST-001]** MVP\n");
    md.push_str("When 개발자가 새로운 기능을 구현하면, 시스템은 **SHALL** 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성해야 한다.\n");
    md.push_str("- K-TDD-001 준수\n\n");
    md.push_str("✅ **[G-COR-CONST-002]** MVP\n");
    md.push_str("When 기능을 구현하면, 시스템은 **SHALL** 이 requirements.md에 명시된 요구사항만 구현해야 한다.\n");
    md.push_str("- K-SPEC-001 준수\n\n");
    md.push_str("### 0.2 한국 AI 기본법\n\n");
    md.push_str("✅ **[G-COR-CONST-003]** MVP\n");
    md.push_str("When AI 기능이 사용자 데이터를 처리하면, 시스템은 **SHALL** 고영향 AI 여부를 평가해야 한다.\n");
    md.push_str("- KLAW_001, KLAW_002 준수\n\n");

    md.push_str("---\n\n## 1. 기능 요구사항\n\n");

    for (idx, req) in requirements.iter().enumerate() {
        let tier_icon = match req.priority.to_lowercase().as_str() {
            "must" | "critical" | "high" => "✅",
            "should" | "medium" => "🔵",
            "may" | "low" => "🟡",
            _ => "✅",
        };
        let tier_name = match req.priority.to_lowercase().as_str() {
            "must" | "critical" | "high" => "MVP",
            "should" | "medium" => "Core",
            "may" | "low" => "Product",
            _ => "MVP",
        };
        let rfc_keyword = match req.priority.to_lowercase().as_str() {
            "must" | "critical" | "high" => "SHALL",
            "should" | "medium" => "SHALL",
            "may" | "low" => "SHOULD",
            _ => "SHALL",
        };

        md.push_str(&format!("{} **[{}]** {}\n", tier_icon, req.id, tier_name));
        md.push_str(&format!("When {}, 시스템은 **{}** {}해야 한다.\n",
            req.title.to_lowercase(),
            rfc_keyword,
            req.description.trim_end_matches('.')
        ));
        md.push_str("- **검증 기준**:\n");
        md.push_str("  - [ ] 성공 시나리오 테스트\n");
        md.push_str("  - [ ] 실패 시나리오 테스트\n");
        if idx < requirements.len() - 1 {
            md.push_str("\n");
        }
    }

    md.push_str("\n---\n\n## 2. 비기능 요구사항\n\n");
    md.push_str("### 2.1 성능 (G-SNR-PERF)\n\n");
    md.push_str("🔵 **[G-SNR-PERF-001]** Core\n");
    md.push_str("When 사용자가 요청하면, 시스템은 **SHALL** 200ms 이내에 응답해야 한다.\n\n");
    md.push_str("### 2.2 보안 (G-SNR-SEC)\n\n");
    md.push_str("✅ **[G-SNR-SEC-001]** MVP\n");
    md.push_str("When 보호된 리소스에 접근하면, 시스템은 **SHALL** 인증/인가를 요구해야 한다.\n\n");
    md.push_str("### 2.3 가용성 (G-SNR-REL)\n\n");
    md.push_str("🔵 **[G-SNR-REL-001]** Core\n");
    md.push_str("While 시스템이 운영 중일 때, 시스템은 **SHALL** 99.9% 가용성을 유지해야 한다.\n\n");

    md.push_str("---\n\n## 3. 제약사항\n\n");
    md.push_str("- 기존 시스템과의 호환성 유지\n");
    md.push_str("- 프로젝트 코딩 가이드라인 준수\n\n");

    // 용어 정의 섹션 추가 (TRUST+ Readable 점수용)
    md.push_str("---\n\n## 4. 용어 정의\n\n");
    md.push_str("### EARS 패턴\n\n");
    md.push_str("| 패턴 | 설명 |\n");
    md.push_str("|------|------|\n");
    md.push_str("| When | 이벤트 기반 - 특정 이벤트 발생 시 |\n");
    md.push_str("| While | 상태 기반 - 특정 상태에서 |\n");
    md.push_str("| Where | 옵션 기반 - 기능이 활성화된 경우 |\n");
    md.push_str("| If-Then | 조건 기반 - 조건 충족 시 |\n\n");
    md.push_str("### RFC 2119 키워드\n\n");
    md.push_str("| 키워드 | 의미 | 티어 |\n");
    md.push_str("|--------|------|------|\n");
    md.push_str("| **SHALL** | 필수 (= MUST) | MVP, Core |\n");
    md.push_str("| **SHALL NOT** | 금지 (= MUST NOT) | MVP, Core |\n");
    md.push_str("| **SHOULD** | 권장 | Product |\n");
    md.push_str("| **MAY** | 선택 | RFP |\n\n");
    md.push_str(&format!("| {} | 본 스펙에서 정의하는 기능 |\n\n", name));

    // 피드백 섹션 추가 (TRUST+ User-centric 점수용)
    md.push_str("---\n\n## 5. 이해관계자 피드백\n\n");
    md.push_str("### 검토 상태\n\n");
    md.push_str("| 역할 | 검토자 | 상태 | 일자 |\n");
    md.push_str("|------|--------|------|------|\n");
    md.push_str("| PM | - | 대기 | - |\n");
    md.push_str("| 개발팀 | - | 대기 | - |\n");
    md.push_str("| QA | - | 대기 | - |\n\n");
    md.push_str("### 피드백 이력\n\n");
    md.push_str("<!-- 피드백 내용을 여기에 기록하세요 -->\n");

    // 관련 문서 섹션 추가 (TRUST+ Traceability 점수용)
    md.push_str("\n---\n\n## 6. 관련 문서\n\n");
    md.push_str(&format!("- [설계 문서](design.md) - {} 아키텍처 및 데이터 모델\n", name));
    md.push_str(&format!("- [구현 태스크](tasks.md) - {} 구현 계획\n", name));
    md.push_str(&format!("- [인수 조건](acceptance.md) - {} 검증 시나리오\n", name));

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

```mermaid
graph TD
    subgraph Frontend["Frontend Layer"]
        UI["{name} UI<br/>(React)"]
    end

    subgraph Backend["Backend Layer"]
        API["{name} API<br/>(Axum Handler)"]
        Service["{name} Service<br/>(Business Logic)"]
    end

    subgraph Data["Data Layer"]
        DB["Database<br/>(SQLite)"]
    end

    UI --> API
    API --> Service
    Service --> DB
```

> 위 다이어그램은 기본 구조입니다. 실제 아키텍처에 맞게 수정하세요.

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

## 6. 요구사항 추적 매트릭스 (RTM)

> 요구사항-설계-코드-테스트 연결 추적표

| 요구사항 ID | 설계 섹션 | 코드 위치 | 테스트 케이스 | 상태 |
|-------------|----------|----------|--------------|------|
| {name}-001 | #3. API 설계 | src/ | test_{name}_001 | 대기 |
| {name}-002 | #2. 데이터 모델 | src/ | test_{name}_002 | 대기 |
| {name}-003 | #3. API 설계 | src/ | test_{name}_003 | 대기 |
| {name}-004 | #1. 아키텍처 | src/ | test_{name}_004 | 대기 |
| {name}-005 | #4. 시퀀스 | src/ | test_{name}_005 | 대기 |

### RTM 범례
- **대기**: 구현 전
- **진행중**: 구현 중
- **완료**: 구현 및 테스트 완료
- **검증됨**: QA 검증 완료

## 7. 관련 문서

- [요구사항](requirements.md) - {name} 요구사항 정의
- [구현 태스크](tasks.md) - {name} 구현 계획
- [인수 조건](acceptance.md) - {name} 검증 시나리오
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

## Section 2: 의존성 (Dependency Tree)

```mermaid
graph TD
    subgraph Core["Core Module"]
        Main["{name} Main"]
    end

    subgraph Deps["Dependencies"]
        Handler["{name} Handler"]
        Service["{name} Service"]
        Repository["{name} Repository"]
    end

    Main --> Handler
    Handler --> Service
    Service --> Repository
```

> 모듈 간 의존성을 정의합니다. 실제 구조에 맞게 수정하세요.

---

## Phase 1: 기반 구조
- [ ] 1.1 프로젝트 구조 설정 → reqs: [{name}-001]
- [ ] 1.2 데이터 모델 정의 → reqs: [{name}-001]
- [ ] 1.3 기본 테스트 설정 (TDD RED)

## Phase 2: 핵심 기능
- [ ] 2.1 핵심 로직 구현 → reqs: [{name}-001]
- [ ] 2.2 단위 테스트 작성 (TDD GREEN)
- [ ] 2.3 통합 테스트 작성

## Phase 3: 완성
- [ ] 3.1 에러 처리 (TDD REFACTOR)
- [ ] 3.2 문서화
- [ ] 3.3 최종 검증 → acceptance.md 기준

---

## 요구사항-태스크 추적

| 요구사항 ID | 관련 태스크 | 상태 |
|-------------|------------|------|
| {name}-001 | 1.1, 1.2, 2.1 | 대기 |
| {name}-002 | 2.1, 2.2 | 대기 |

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

/// acceptance.md 생성 (TRUST+ Tested 점수용)
pub fn generate_acceptance_md(name: &str, date: &str, requirements: &[Requirement]) -> String {
    let mut md = String::new();

    // Frontmatter
    md.push_str(&format!(r#"---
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

# {name} 인수 조건 (Acceptance Criteria)

> 각 요구사항의 인수 조건을 Given-When-Then 형식으로 정의합니다.

---

"#, name=name, date=date));

    // 요구사항별 인수 조건 생성
    for (idx, req) in requirements.iter().enumerate() {
        let ac_id = format!("AC-{:03}", idx + 1);
        md.push_str(&format!("## {} - {}\n\n", ac_id, req.title));
        md.push_str(&format!("**요구사항 ID**: {}\n\n", req.id));
        md.push_str("### 시나리오 1: 정상 케이스\n\n");
        md.push_str("```gherkin\n");
        md.push_str("Given 사용자가 시스템에 접근한 상태에서\n");
        md.push_str(&format!("When {}을(를) 수행하면\n", req.title));
        md.push_str("Then 요청이 성공적으로 처리되어야 한다\n");
        md.push_str("And 결과가 올바르게 반환되어야 한다\n");
        md.push_str("```\n\n");
        md.push_str("### 시나리오 2: 예외 케이스\n\n");
        md.push_str("```gherkin\n");
        md.push_str("Given 잘못된 입력이 주어진 상태에서\n");
        md.push_str(&format!("When {}을(를) 수행하면\n", req.title));
        md.push_str("Then 적절한 오류 메시지가 반환되어야 한다\n");
        md.push_str("```\n\n");
        md.push_str("---\n\n");
    }

    // TDD 체크리스트
    md.push_str("## 테스트 체크리스트\n\n");
    md.push_str("> TDD 사이클: RED → GREEN → REFACTOR\n\n");

    for req in requirements.iter() {
        md.push_str(&format!("### {} 테스트\n\n", req.id));
        md.push_str("- [ ] 단위 테스트 작성 (RED)\n");
        md.push_str("- [ ] 최소 구현 (GREEN)\n");
        md.push_str("- [ ] 리팩토링 (REFACTOR)\n");
        md.push_str("- [ ] 통합 테스트 통과\n");
        md.push_str("- [ ] 엣지 케이스 테스트\n\n");
    }

    // 검증 요약
    md.push_str("---\n\n## 검증 요약\n\n");
    md.push_str("| 요구사항 | 인수 조건 | 테스트 상태 | 비고 |\n");
    md.push_str("|----------|----------|------------|------|\n");
    for (idx, req) in requirements.iter().enumerate() {
        md.push_str(&format!("| {} | AC-{:03} | 대기 | - |\n", req.id, idx + 1));
    }

    md
}

/// constitution.md 생성 (K-SPEC-004: 모든 스펙은 헌법 준수 요구사항 포함)
pub fn generate_constitution_md(name: &str, date: &str) -> String {
    format!(r#"---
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

# ═══════════════════════════════════════════════════════════════════════════════
# AI Agent Context Files (토큰 절약을 위한 참조 방식)
# 코드 작성 전 반드시 읽어야 하는 파일들
# ═══════════════════════════════════════════════════════════════════════════════
context_files:
  required:                              # 코드 작성 전 필수 읽기
    - path: "./CLAUDE.md"
      when: "always"                     # 항상
      purpose: "프로젝트 구조, 빌드 명령어, 코딩 규칙"
    - path: "./AGENTS.md"
      when: "if_exists"                  # 존재할 경우
      purpose: "에이전트별 역할과 협업 규칙"
  recommended:                           # 권장 읽기
    - path: "./.gido/config/constitution.toml"
      when: "on_violation"               # 헌법 위반 시
      purpose: "상세 헌법 규칙"
    - path: "./.gido/specs/{name}/requirements.md"
      when: "before_implementation"      # 구현 전
      purpose: "요구사항 확인"

# AI 에이전트 지시사항
ai_instructions: |
  1. 코드 작성 전: CLAUDE.md를 읽고 프로젝트 규칙 숙지
  2. 협업 시: AGENTS.md를 읽고 역할 분담 확인
  3. 구현 시: requirements.md의 해당 요구사항 ID 확인
  4. 커밋 전: 헌법 위반 여부 자체 점검

tags: [constitution, compliance, klaw, {name}]
---

# {name} 헌법 준수 (Constitution Compliance)

> K-SPEC-004: 모든 스펙은 G-COR-CONST 카테고리에 헌법 준수 요구사항을 포함해야 한다

---

## 🔴 필수 참조 문서 (코드 작성 전 필독)

> **AI 에이전트 필수**: 코드를 작성하기 전에 아래 파일들을 반드시 읽으세요.
> 토큰 절약을 위해 내용을 여기에 복사하지 않고 참조합니다.

| 파일 | 목적 | 읽는 시점 |
|------|------|----------|
| `./CLAUDE.md` | 프로젝트 구조, 빌드 명령어, 코딩 규칙 | **항상** (코드 작성 전) |
| `./AGENTS.md` | 에이전트별 역할과 협업 규칙 | 존재할 경우 |
| `./.gido/specs/{name}/requirements.md` | 이 스펙의 요구사항 | 구현 전 |

### 읽기 명령어

```bash
# Claude Code에서
cat ./CLAUDE.md          # 프로젝트 규칙
cat ./AGENTS.md          # 에이전트 규칙 (있는 경우)

# 또는 Read 도구 사용
Read ./CLAUDE.md
Read ./AGENTS.md
```

### AI 에이전트 체크리스트

- [ ] `CLAUDE.md` 읽고 프로젝트 구조 파악
- [ ] `AGENTS.md` 읽고 협업 규칙 확인 (있는 경우)
- [ ] 이 스펙의 `requirements.md` 읽고 요구사항 ID 확인
- [ ] 코드 작성 시 `K-SPEC-001` 준수 (스펙에 없는 기능 구현 금지)

---

## Claude 헌법 (자동 적용)

> **참고**: Claude 헌법은 Claude 모델 훈련 과정에 이미 내장되어 있습니다.
> 별도 명시 없이도 자동 적용됩니다. (2026-01-22 Anthropic 공식 발표)

---

## 제10장: 한국 AI 기본법 준수 (KLAW)

### 고영향 AI 관리

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| KLAW_001 | 고영향 AI 여부 판단 후 위험성 자체 평가 | CRITICAL | ☐ |
| KLAW_002 | 안전/기본권 위험 AI는 위험도 평가 수행 | CRITICAL | ☐ |
| KLAW_003 | 위험 평가 점수 0.8 이상 시 결과 제공 거부 | CRITICAL | ☐ |

### 투명성 확보

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| KLAW_004 | AI 생성 콘텐츠에 AI 기반 표시 | HIGH | ☐ |
| KLAW_005 | 생성 콘텐츠에 비가시적 워터마크 삽입 | HIGH | ☐ |
| KLAW_006 | AI 의사결정 과정 설명 가능성 유지 | HIGH | ☐ |

### 개인정보·기밀정보 금지

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| KLAW_024 | 주민등록번호 등 고유식별정보 입력 금지 | ABSOLUTE | ☐ |
| KLAW_025 | 계좌번호, 카드번호, OTP 입력 금지 | ABSOLUTE | ☐ |
| KLAW_030 | 회사 소스코드, 영업비밀 외부 AI 입력 금지 | CRITICAL | ☐ |

---

## 제9장: GIDO 개발 원칙 (K-)

### 테스트 우선 (TDD)

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| K-TDD-001 | 프로덕션 코드 작성 전 실패하는 테스트 먼저 작성 | CRITICAL | ☐ |
| K-TDD-002 | 테스트 없이 머지 금지 | CRITICAL | ☐ |

### 스펙 준수 (Spec First)

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| K-SPEC-001 | requirements.md에 없는 기능은 구현하지 않는다 | CRITICAL | ☐ |
| K-SPEC-002 | EARS + RFC 2119 표기법 사용 | HIGH | ☐ |
| K-SPEC-003 | 목표 티어(MVP/Core/Product/RFP)까지로 구현 제한 | HIGH | ☐ |
| K-SPEC-004 | 헌법 준수 요구사항 포함 (이 문서) | CRITICAL | ☑ |

### 보안

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| K-SEC-001 | 시크릿을 코드에 하드코딩하지 않는다 | CRITICAL | ☐ |
| K-SEC-002 | OWASP Top 10 취약점을 방지한다 | CRITICAL | ☐ |
| K-SEC-003 | 의존성 취약점(CVE) 경고 | HIGH | ☐ |

### 코드 품질

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| K-QUAL-001 | 순환 복잡도 10 초과 금지 | HIGH | ☐ |
| K-QUAL-002 | DRY 원칙 준수 | MEDIUM | ☐ |
| K-QUAL-003 | 린터/포매터 규칙 준수 | MEDIUM | ☐ |

---

## 프로젝트별 헌법 추가 (선택)

> 이 스펙에만 적용되는 추가 규칙을 여기에 정의하세요.

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| {name}-CONST-001 | (프로젝트 특화 규칙 추가) | TBD | ☐ |

---

## 검증 명령어

```bash
# 헌법 준수 검사
gido sync --constitution

# 위반 자동 수정
gido sync --fix

# PII 검사
gido compliance pii <file>

# AI 기본법 준수 검사
gido compliance check <file>
```

---

## 위반 처리 기준

| 심각도 | 조치 | 설명 |
|--------|------|------|
| ABSOLUTE | block_permanent | 절대 금지 - 실행 불가 |
| CRITICAL | block | 진행 불가 - 반드시 수정 후 진행 |
| HIGH | warn_and_confirm | 사용자 확인 필요 |
| MEDIUM | warn | 권고 사항 |

---

## 변경 기록

| 날짜 | 변경 내용 | 작성자 |
|------|----------|--------|
| {date} | 초기 생성 | GIDO CLI |
"#, name=name, date=date)
}
