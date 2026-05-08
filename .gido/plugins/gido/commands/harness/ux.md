---
name: gido:harness:ux
description: GIDO harness UX - 스펙 기반 UI 구현 설계 또는 FDE 데모 프로토타입
cli_command: gido harness ux <brief>
category: harness
arguments:
  - name: brief
    description: UX 작업 요청 또는 스펙명
    required: true
    type: string
examples:
  - command: gido harness ux "hospital-reservation"
    description: Mode B — 스펙 기반 UI 구현 설계 → build 핸드오프
  - command: gido harness ux "병원 예약 시스템 고객 PT용 데모"
    description: Mode A — FDE HTML/CSS/JS 독립 프로토타입
related:
  - gido:harness:coord
  - gido:harness:build
  - gido:fde:brainstorm
---

# GIDO harness UX

## 두 모드

| 모드 | 언제 | 기술 스택 | 출력 |
|------|------|---------|------|
| **A: FDE Prototype** | 고객 시연/데모 | FDE HTML/CSS/JS 고정 | `.gido/prototypes/` |
| **B: Spec-Driven** | 스펙 기반 실제 구현 | 프로젝트 스택 + CSS 프레임워크 | build 핸드오프 |

---

## 0단계 — 브레인스톰 출력 확인 (항상 먼저, 두 모드 공통)

**아무것도 하기 전에** 기존 브레인스톰 결과가 있는지 확인한다.
이전에 `gido:fde:brainstorm`이 실행됐다면 CSS/스타일 결정이 이미 거기 있다.

```bash
# 관련 프로토타입 및 브레인스톰 결과 확인
ls .gido/prototypes/ 2>/dev/null
find .gido/prototypes -name "BRIEF.md" -o -name "GIDO-CSS-GUIDE.md" 2>/dev/null | head -10

# 스펙에 CSS 프레임워크 정의됐는지 확인
grep -i "css\|tailwind\|bootstrap\|framework\|프레임워크" .gido/specs/<spec>/requirements.md 2>/dev/null | head -5
grep -i "css\|tailwind\|bootstrap\|framework\|프레임워크" .gido/specs/<spec>/design.md 2>/dev/null | head -5
```

결과에 따라 분기:

| 상황 | 처리 |
|------|------|
| 브레인스톰 BRIEF.md 또는 GIDO-CSS-GUIDE.md 존재 | **그 결정을 사용한다.** CSS 프레임워크, 스타일 방향, 컴포넌트 패턴을 로드 |
| 스펙에 CSS 프레임워크 명시됨 | 스펙 정의를 사용한다 |
| 둘 다 없음 | **→ CSS 결정 단계 실행** (아래) |

```
[UX Phase 0] 브레인스톰 출력 확인
- BRIEF.md: <경로 또는 "없음">
- GIDO-CSS-GUIDE.md: <경로 또는 "없음">
- 스펙 CSS 정의: <있으면 내용, 없으면 "없음">
- CSS 결정 소스: brainstorm | spec | 신규 결정 필요
```

---

## CSS 결정 단계 (브레인스톰/스펙에 CSS 정보 없을 때)

**`gido:fde:brainstorm --quick`을 실행하여 스타일/CSS 방향을 결정한다.**

`--quick` 모드는 질문 없이 자동 결정하고 Brief만 확인한다. CSS 프레임워크 선택에 집중한다.

브레인스톰 없이 직접 물어야 할 경우 아래 항목을 확인한다:

| 항목 | 옵션 |
|------|------|
| **CSS 프레임워크** | Tailwind CSS v4, Bootstrap 5, shadcn/ui + Tailwind, Ant Design, MUI/Material UI, Vuetify, 전자정부 공통 CSS, CSS Modules, Vanilla CSS/SCSS |
| **컴포넌트 스타일** | utility-first (Tailwind), 컴포넌트 라이브러리 (shadcn/Ant/MUI), BEM, 없음 |
| **디자인 토큰** | 있음 (브랜드 가이드라인 따름), 없음 (자유) |

> **공공/행정 프로젝트** → 전자정부 공통 CSS 또는 KRDS 기본 제안
> **React + 신규 프로젝트** → Tailwind CSS v4 + shadcn/ui 기본 제안
> **Vue + 신규 프로젝트** → Tailwind CSS v4 + Vuetify 기본 제안

결정된 CSS 프레임워크는 **스펙 design.md에 기록**한다:
```bash
# design.md의 기술스택 섹션에 CSS 프레임워크 추가
echo "- CSS Framework: <선택된 프레임워크>" >> .gido/specs/<spec>/design.md
```

---

## Mode A — FDE Prototype

`gido:fde:brainstorm` 스킬을 실행한다.

0단계에서 기존 브레인스톰 결과가 있으면 해당 결과를 기반으로 `gido:fde:generate`를 바로 실행한다. 없으면 `gido:fde:brainstorm`부터 실행한다.

```
[기존 BRIEF 있음]: gido:fde:generate → 프로토타입 생성
[BRIEF 없음]:      gido:fde:brainstorm → (승인) → gido:fde:generate
```

출력: `.gido/prototypes/<name>/` HTML/CSS/JS 프로토타입

---

## Mode B — Spec-Driven

스펙 요구사항 기반으로 실제 구현 UI를 설계하고 build에 핸드오프한다.

### 1. 기술 스택 확정

0단계에서 수집한 CSS 결정을 포함하여 전체 스택을 확정한다:

```bash
# 프로젝트 기술 스택 파악
cat .gido/specs/<spec>/design.md
cat package.json 2>/dev/null | grep -E '"react"|"vue"|"tailwind"|"bootstrap"'
cat Cargo.toml 2>/dev/null | grep -E 'axum|actix'
```

확정된 스택 (반드시 CSS 프레임워크 포함):
```
- 프론트엔드: <React | Vue | Svelte | ...>
- CSS 프레임워크: <Tailwind v4 | Bootstrap 5 | shadcn/ui | ...>  ← 필수
- 백엔드: <Rust/Axum | Spring Boot | ...>
- 컴포넌트 패턴: <utility-first | BEM | 컴포넌트 라이브러리>
```

### 2. UI 구조 설계

스펙의 요구사항을 화면 단위로 분해한다:
- 화면 목록 (스펙 요구사항 → 화면 매핑)
- 컴포넌트 트리 (재사용 컴포넌트 식별)
- 데이터 흐름 (API → 컴포넌트 → 사용자)
- 반응형 브레이크포인트

### 3. build 핸드오프

설계 결과를 build가 소비할 수 있는 형식으로 정리한다:

```
## UX Handoff

### 확정 스택
- 프론트엔드: <framework>
- CSS 프레임워크: <framework + version>  ← 반드시 포함
- 컴포넌트 패턴: <pattern>
- CSS 소스: brainstorm BRIEF | spec design.md | 신규 결정

### 화면 목록
- <화면명>: <스펙 요구사항 ID> → <컴포넌트 경로>

### 공유 컴포넌트
- <컴포넌트명>: <역할>

### 구현 순서 (우선순위)
1. <화면명> — 이유
2. <화면명>
```
