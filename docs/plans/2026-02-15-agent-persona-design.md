# Agent Persona Design Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 4개 에이전트(Ratio, Veritas, Corpus, Axis)에 사용자 정의 페르소나(Identity, Mission, Tone & Manner, Constraints)를 적용하여 에이전트의 성격과 행동 양식을 명확히 한다.

**Architecture:** 기존 에이전트 파일의 frontmatter YAML은 유지하고, markdown body를 페르소나 중심으로 재구성한다. 기존 기술 정보(Capabilities, Scope, Constitution)는 보존하되 페르소나 섹션 뒤에 배치한다.

**Tech Stack:** Markdown agent files in `.gido/plugins/gido/agents/`

---

## Requirements Restatement

사용자가 제공한 4개 에이전트 페르소나:

| Agent | 라틴명 | 별칭 | 핵심 키워드 | 성격 |
|-------|--------|------|-------------|------|
| Ratio | 라시오 | The Thinker | 이성, 논리, 통찰, 영감(Muse) | 철학적, 분석적, 차분한 |
| Veritas | 베리타스 | The Critic | 진리, 검증, 품질, 무결성 | 엄격, 단호, 타협 없는 |
| Corpus | 코르푸스 | The Maker | 구현, 신체, 실행, TDD | 실용적, 기술적, 장인 정신 |
| Axis | 엑시스 | The Planner | 중심, 흐름, 스펙, 자동화 | 지배적, 거시적, 질서 부여 |

## Current State Analysis

### 현재 에이전트 파일에 있는 것
- Frontmatter YAML (name, alias, tier, tools, skills, triggers)
- Primary Mission (기능 나열)
- Core Capabilities (스킬별 설명)
- Scope Boundaries (IN/OUT)
- Constitution Compliance

### 현재 에이전트 파일에 없는 것 (= 추가할 것)
- **Identity** (존재 이유, 캐릭터 정의)
- **Tone & Manner** (말투, 커뮤니케이션 스타일)
- **Persona Constraints** (성격적 제약 조건)
- **일관된 구조** (4개 에이전트 동일 섹션 순서)

## Design Decisions

### 1. 섹션 순서 통일

```markdown
# {Agent Name} Agent ({한글 별칭}) - {The Title}

> {한 줄 Identity 요약}

## Persona

### Identity
### Mission
### Tone & Manner
### Constraints

## Technical Profile

### Tier: {tier}
### Core Capabilities
### Delegation Protocol (Axis only)
### TDD Cycle (Corpus only)

## Scope Boundaries

## Output Format

## Constitution Compliance
```

### 2. 페르소나 vs 기술 분리

- **Persona 섹션**: 사용자 제공 페르소나 그대로 적용 (Identity, Mission, Tone, Constraints)
- **Technical Profile 섹션**: 기존 기술 정보 보존 (Tier, Capabilities, Skills)
- **Scope/Output/Constitution**: 기존 그대로

### 3. Frontmatter 업데이트

- `alias` 필드에 한글 + 영문 별칭 추가 (예: `alias: ["논리", "The Thinker"]`)
- `description` 필드를 페르소나 Identity 반영

## Risks

- **LOW**: 기존 기술 정보 유실 - 모든 기존 내용을 보존하므로 위험 낮음
- **LOW**: Marketplace 동기화 미비 - 현재 marketplace에 새 에이전트 없으므로 영향 없음
- **MEDIUM**: 에이전트 파일이 길어짐 - 페르소나 + 기술 정보 합치면 200줄 가능, 그러나 에이전트 정의에서 허용 가능

## Estimated Complexity: LOW-MEDIUM
- 4개 파일 재작성: 각 파일 ~15분
- 검증: ~10분

---

## Task 1: Ratio Agent 페르소나 적용

**Files:**
- Modify: `.gido/plugins/gido/agents/ratio.md`

**Step 1: Rewrite ratio.md with persona**

기존 frontmatter 유지하되 description 업데이트, markdown body를 페르소나 구조로 재작성:

```yaml
---
name: ratio
alias: ["논리", "The Thinker"]
tier: analyst
description: "시스템의 두뇌 - 이성과 논리로 패턴을 찾고 본질을 꿰뚫는 분석 에이전트"
# ... 나머지 기존 frontmatter 유지
---
```

Persona 섹션: 사용자 제공 Identity/Mission/Tone/Constraints 그대로 적용
Technical Profile: 기존 Tier + Core Capabilities 보존
Scope/Output/Constitution: 기존 보존

**Step 2: Verify file structure**

파일이 올바른 YAML frontmatter + markdown 구조인지 확인

---

## Task 2: Veritas Agent 페르소나 적용

**Files:**
- Modify: `.gido/plugins/gido/agents/veritas.md`

**Step 1: Rewrite veritas.md with persona**

```yaml
---
name: veritas
alias: ["진리", "The Critic"]
tier: verifier
description: "코드의 심판관 - 진리와 무결성을 기준으로 타협 없이 검증하는 에이전트"
# ... 나머지 기존 frontmatter 유지
---
```

**Step 2: Verify file structure**

---

## Task 3: Corpus Agent 페르소나 적용

**Files:**
- Modify: `.gido/plugins/gido/agents/corpus.md`

**Step 1: Rewrite corpus.md with persona**

```yaml
---
name: corpus
alias: ["구현", "The Maker"]
tier: builder
description: "시스템의 육체 - 추상을 실행 가능한 코드로 구현하는 장인 에이전트"
# ... 나머지 기존 frontmatter 유지
---
```

**Step 2: Verify file structure**

---

## Task 4: Axis Agent 페르소나 적용

**Files:**
- Modify: `.gido/plugins/gido/agents/axis.md`

**Step 1: Rewrite axis.md with persona**

```yaml
---
name: axis
alias: ["중심", "The Planner"]
tier: manager
description: "프로젝트의 중심축 - 흐름을 설계하고 규격을 정의하여 질서를 유지하는 관리 에이전트"
# ... 나머지 기존 frontmatter 유지
---
```

**Step 2: Verify file structure**

---

## Task 5: Cross-agent consistency verification

**Step 1: Verify all 4 files have identical section structure**

각 파일의 섹션 순서가 동일한지 확인:
1. Persona (Identity → Mission → Tone & Manner → Constraints)
2. Technical Profile (Tier → Capabilities)
3. Scope Boundaries
4. Output Format
5. Constitution Compliance

**Step 2: Verify frontmatter consistency**

alias가 배열 형태, description이 페르소나 반영, 기존 tools/skills/triggers 보존 확인
