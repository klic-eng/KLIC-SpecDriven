# CLI Reduction Phase 2: Skills 강화

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Skills에 대화형 질문 기능을 추가하여 CLI 없이도 스펙 작성이 가능하게 함

**Architecture:** AI가 steering.md 템플릿 기반으로 질문하고 사용자 응답을 문서에 반영

**Tech Stack:** Claude Code Skills (Markdown), steering.md template

---

## Task 1: Create Interactive Question Set for Steering

**Files:**
- Create: `.gido/plugins/gido/skills/gido:spec:questions.md`

**Step 1: Create questions skill file**

Create a new skill that contains the interactive question flow based on steering.md:

```markdown
---
name: gido:spec:questions
description: 대화형 스펙 질문 (steering 기반)
cli_command: None (Skill only)
category: spec
arguments:
  - name: 스펙명
    description: Spec name in kebab-case
    required: true
    type: string
---

# /gido:spec:questions - 대화형 스펙 질문

## 개요

steering.md 3축(제품/기술/구조) 기반으로 대화형 질문을 통해 스펙을 작성합니다.

## 질문 순서

### Stage 1: 제품(Product) 축

**A-1. 제품 목적**
1. "이 기능이 해결하려는 문제는 무엇인가요?" (한 문장)
2. "기대하는 결과는 무엇인가요?" (한 문장)
3. "한 줄로 표현한 제품 목적은?" (형식: "우리는 [누구]가 [문제]를 해결하도록 [어떻게] 돕는다")

**A-2. 타깃 사용자**
4. "주 사용자(P0)는 누구인가요?" (이 제품이 없으면 목표 달성 불가능한 사용자)
5. "보조 사용자(P1)가 있나요?"
6. "핵심 이해관계자(P2)는 누구인가요?"

**A-3. 핵심 사용자 여정**
7. "가장 중요한 사용자 여정 하나를 설명해주세요" (입력 → 처리 → 결과)

**A-4. 범위 정의**
8. "이번 스펙에서 포함할 기능 3가지는?"
9. "이번 스펙에서 제외할 것 5가지는?" (범위 관리를 위해 중요)

**A-5. 성공 지표**
10. "성공을 어떻게 측정하나요?" (KPI 1-3개)

### Stage 2: 기술(Tech) 축

**B-1. 기술 스택**
11. "사용할 프로그래밍 언어는?"
12. "프레임워크는?"
13. "데이터베이스는?"

**B-3. 품질 기준**
14. "테스트 커버리지 목표는?" (기본값: 80%)

**B-5. 보안**
15. "특별한 보안 요구사항이 있나요?"

### Stage 3: 구조(Structure) 축

**C-1. 폴더 구조**
16. "선호하는 프로젝트 구조가 있나요?" (기본값: 도메인 기반)

**C-3. 네이밍 규칙**
17. "네이밍 컨벤션은?" (기본값: 언어 표준)

## 사용 예시

```
User: /gido:spec:questions user-auth

AI: 안녕하세요! user-auth 스펙을 작성해보겠습니다.

    Stage 1: 제품 축

    1. 이 기능이 해결하려는 문제는 무엇인가요?

User: 사용자가 안전하게 로그인할 수 없는 문제

AI: 알겠습니다. 문제: "사용자가 안전하게 로그인할 수 없는 문제"

    2. 기대하는 결과는 무엇인가요?
...
```

## 관련 Skills

| Skill | 용도 |
|-------|------|
| `/gido:spec` | 스펙 파일 관리 |
| `/gido:check:spec` | 스펙 검증 |
| `/gido:project:plan` | 구현 계획 |
```

**Step 2: Commit**

```bash
git add .gido/plugins/gido/skills/gido:spec:questions.md
git commit -m "feat(skills): add interactive spec questions skill

Based on steering.md 3-axis template (Product/Tech/Structure)"
```

---

## Task 2: Update gido:spec Skill to Reference Questions

**Files:**
- Modify: `.gido/plugins/gido/skills/spec.md`

**Step 1: Add questions skill reference**

Add to the related skills section and usage examples:

```markdown
## Interactive Spec Creation

For interactive spec creation with AI-guided questions:

1. **사용자**: `/gido:spec:questions user-auth`
2. **AI**: steering.md 기반 질문 시작 (제품 → 기술 → 구조)
3. **사용자**: 질문에 답변
4. **AI**: 답변을 기반으로 steering.md 생성
5. **사용자**: `gido spec new user-auth` 실행
6. **AI**: steering.md 내용을 바탕으로 requirements.md 작성 안내
```

**Step 2: Commit**

```bash
git add .gido/plugins/gido/skills/spec.md
git commit -m "docs(skills): update gido:spec to reference questions skill"
```

---

## Task 3: Update CLI Reduction Plan

**Files:**
- Modify: `docs/plans/2026-02-15-cli-reduction-plan.md`

**Step 1: Mark Phase 2 tasks as in progress/completed**

Update the Phase 2 section to track progress.

**Step 2: Commit**

```bash
git add docs/plans/2026-02-15-cli-reduction-plan.md
git commit -m "docs: update CLI reduction plan with Phase 2 progress"
```

---

## Summary

| Task | Files Changed | Description |
|------|---------------|-------------|
| 1. Create questions skill | 1 new | Interactive steering-based questions |
| 2. Update spec skill | 1 modified | Reference to questions skill |
| 3. Update plan | 1 modified | Track Phase 2 progress |

## Verification

```bash
# Test questions skill
# In Claude Code:
> /gido:spec:questions test-feature

# Should start asking questions based on steering.md
```
