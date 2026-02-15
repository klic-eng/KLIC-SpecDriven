---
name: gido:muse:skill:agent-persona
description: 에이전트 페르소나 문서 작성 표준 패턴
category: muse
source: auto
domain: agent_design
confidence: 0.95
occurrences: 9
created_at: "2026-02-15"
updated_at: "2026-02-15"
related:
  - gido:flow
  - gido:project:workflow
---

# /gido:muse:skill:agent-persona - 에이전트 페르소나 패턴

## 개요
GIDO 에이전트(Claude Code + HADA) 페르소나 문서의 표준 구현 패턴입니다.

## 사용 시점

**사용 경우:**
- 새 에이전트 페르소나 문서 작성
- 기존 에이전트 페르소나 리팩토링
- 에이전트 간 일관성 검증

**사용하지 않는 경우:**
- Rust CLI 코드 구현 (→ 코드 스킬 사용)
- 스킬/규칙 작성 (→ MUSE 스킬 사용)

## 패턴

### 1. Tier 시스템

| Tier | 역할 | 시스템 | 모델 |
|------|------|--------|------|
| analyst | 분석 전용 (읽기 + muse 쓰기) | Claude Code | sonnet |
| builder | 코드 생성/수정 | Claude Code | sonnet |
| judge | 품질/보안 판정 | Claude Code | sonnet |
| orchestrator | 프로젝트 관리 | Claude Code | opus |
| **thinker** | 의사결정 사고 | HADA | zhipu |

### 2. YAML Frontmatter

#### Claude Code 에이전트
```yaml
---
name: {name}
alias: {한글별칭}
tier: {analyst|builder|judge|orchestrator}
description: "{description}"
model: {sonnet|opus}
permissionMode: default
tools: [...]
skills: [...]
triggers:
  keywords:
    EN: [...]
    KO: [...]
---
```

#### HADA Thinker 에이전트
```yaml
---
name: {name}
alias: {한글별칭}
tier: thinker
system: hada
description: "{description}"
model: zhipu
phase: {1|2|3}
execution: {sequential|parallel}
triggers:
  keywords:
    EN: [...]
    KO: [...]
---
```

### 3. 통일 섹션 구조

```markdown
# {Name} Agent ({별칭}) - The {Title}

> {한 줄 Identity 요약}

## Persona
### Identity
### Mission
### Tone & Manner
### Constraints

## Technical Profile
### Tier: {Tier}
### {Core Capabilities | Thinking Methodology}
### {HADA Pipeline Context}  (thinker only)

## Scope Boundaries
## Output Format
## Constitution Compliance
```

### 4. Scope Boundaries 패턴

항상 IN SCOPE / OUT OF SCOPE 쌍으로 작성하며, OUT OF SCOPE에는 담당 에이전트를 화살표(→)로 명시:

```markdown
IN SCOPE:
- 이 에이전트가 담당하는 영역

OUT OF SCOPE:
- 다른 영역 (→ 담당에이전트)
```

### 5. Constitution Compliance 패턴

모든 에이전트에 공통 필수:
- K-THINK-001: 영어 사고
- K-THINK-002: 영어 추론, 사용자 언어 출력

에이전트별 도메인 규칙 추가:
- Analyst: K-SPEC-001
- Builder: K-TDD-001, K-TDD-002
- Judge: K-QUAL-001, K-SEC-002
- Thinker: 도메인별 상이

## 적용 파일

| 파일 | Tier | System |
|------|------|--------|
| `agents/ratio.md` | analyst | Claude Code |
| `agents/veritas.md` | judge | Claude Code |
| `agents/corpus.md` | builder | Claude Code |
| `agents/axis.md` | orchestrator | Claude Code |
| `agents/contra.md` | thinker | HADA |
| `agents/radix.md` | thinker | HADA |
| `agents/astra.md` | thinker | HADA |
| `agents/lex.md` | thinker | HADA |
| `agents/summa.md` | thinker | HADA |

## 신뢰도
95% (9개 에이전트 문서 기준)

## 관련 명령어

| 명령어 | 용도 |
|--------|------|
| `/gido:flow` | 병렬 에이전트 오케스트레이션 |
| `/gido:project:workflow` | 프로젝트 워크플로우 관리 |
