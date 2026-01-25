---
name: plan
description: Socrates 21개 질문 기반 기획. 비개발자/초보자를 위한 프로젝트 기획 도구.
disable-model-invocation: true
argument-hint: "[--analyze]"
---

# GIDO Plan - 21개 질문 기획

비개발자/초보자를 위한 소크라테스식 질문 기반 프로젝트 기획 도구입니다.

## 사용법

```
/gido:plan              # 신규 프로젝트 기획
/gido:plan --analyze    # 레거시 프로젝트 분석
```

## 21개 질문 구조

### Phase 1: 핵심 정의 (Q1-Q7)

| # | 질문 | 목적 |
|---|------|------|
| Q1 | 프로젝트 이름은? | 식별자 |
| Q2 | 한 문장으로 설명하면? | 핵심 가치 |
| Q3 | 주요 사용자는? | 타겟 정의 |
| Q4 | 핵심 기능 3가지? | 범위 정의 |
| Q5 | 성공 지표는? | KPI 설정 |
| Q6 | 기존 솔루션 대비 차별점? | 경쟁력 |
| Q7 | MVP 범위는? | 우선순위 |

→ Q7 완료 후 **hada** (세렌디피티) 단계 실행

### Phase 2: 세부 요구사항 (Q8-Q18)

기술적 요구사항, UI/UX, 데이터 모델, API 등

### Phase 3: 기술 스택 (Q19-Q21)

프레임워크, 인프라, 배포 전략

## 출력 문서 (6개)

```
.specs/{project}/
├── 01-prd.md              # 제품 요구사항
├── 02-trd.md              # 기술 요구사항
├── 03-user-flow.md        # 사용자 흐름
├── 04-database-design.md  # DB 설계
├── 05-design-system.md    # 디자인 시스템
└── 06-tasks.md            # 태스크 목록
```

## 참조

- [references/questions.md](../onboarding/socrates/references/questions.md)
- [references/serendipity-domains.md](../onboarding/socrates/references/serendipity-domains.md)
