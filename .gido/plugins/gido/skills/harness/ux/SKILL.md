---
name: gido:harness:ux
description: GIDO harness UX - 스펙 기반 UI 구현 설계 및 build 핸드오프
cli_command: gido harness ux <brief>
category: harness
arguments:
  - name: brief
    description: UX 작업 요청 또는 스펙명
    required: true
    type: string
examples:
  - command: gido harness ux "hospital-reservation"
    description: 스펙 기반 UI 구현 설계 → build 핸드오프
related:
  - gido:harness:coord
  - gido:harness:build
---

# GIDO harness UX

스펙 요구사항 기반으로 실제 구현 UI를 설계하고 build에 핸드오프한다.

> 고객 시연/데모 목업이 필요하면 `/gido:fde:brainstorm`을 직접 실행한다. 이 트랙은 관여하지 않는다.

---

## 0단계 — UI 스택 확인 (항상 먼저)

**아무것도 하기 전에** 스펙에 UI 스택이 정의됐는지 확인한다.

```bash
grep "CSS Framework:"          .gido/specs/<spec>/design.md 2>/dev/null
grep "Design Token Strategy:"  .gido/specs/<spec>/design.md 2>/dev/null
grep "Dark Mode:"              .gido/specs/<spec>/design.md 2>/dev/null
grep "Multi-brand:"            .gido/specs/<spec>/design.md 2>/dev/null
```

| 상황 | 처리 |
|------|------|
| `CSS Framework:` + `Design Token Strategy:` 모두 존재 | 스펙 정의를 사용한다 |
| `CSS Framework:`만 존재 | CSS 그대로 사용, Design Token Strategy는 결정 단계 실행 |
| 둘 다 없음 | **→ CSS/토큰 결정 단계 실행** (아래) |

```
[UX Phase 0] UI 스택 확인
- CSS Framework: <있으면 내용, 없으면 "없음">
- Design Token Strategy: <있으면 내용, 없으면 "없음">
- Dark Mode: <yes|no|없음>
- Multi-brand: <yes|no|없음>
- 결정 소스: spec | 신규 결정 필요
```

---

## CSS/토큰 결정 단계 (스펙에 정보 없을 때)

아래 항목을 순서대로 결정한다:

| 항목 | 옵션 |
|------|------|
| **CSS 프레임워크** | Tailwind CSS v4, Bootstrap 5, shadcn/ui + Tailwind, Ant Design, MUI/Material UI, Vuetify, 전자정부 공통 CSS, Vanilla CSS/SCSS |
| **컴포넌트 스타일** | utility-first (Tailwind), 컴포넌트 라이브러리 (shadcn/Ant/MUI), BEM, 없음 |
| **Design Token 전략** | `none` (MVP), `basic` (단일 브랜드), `3-tier` (다크모드 포함), `5-tier` (멀티브랜드/크로스플랫폼) |
| **다크모드** | yes, no |
| **멀티브랜드** | yes, no |

> **공공/행정 프로젝트** → 전자정부 공통 CSS 또는 KRDS + `3-tier` 이상 기본 제안
> **React + 신규 프로젝트** → Tailwind CSS v4 + shadcn/ui + `basic` 기본 제안
> **Enterprise + 멀티브랜드** → `5-tier` 필수

결정된 값을 **스펙 design.md에 기록**한다:
```bash
echo "- CSS Framework: <선택된 프레임워크>" >> .gido/specs/<spec>/design.md
echo "- Design Token Strategy: <none|basic|3-tier|5-tier>" >> .gido/specs/<spec>/design.md
echo "- Dark Mode: <yes|no>" >> .gido/specs/<spec>/design.md
echo "- Multi-brand: <yes|no>" >> .gido/specs/<spec>/design.md
```

---

## 1. 기술 스택 확정

0단계에서 수집한 CSS 결정을 포함하여 전체 스택을 확정한다:

```bash
cat .gido/specs/<spec>/design.md
cat package.json 2>/dev/null | grep -E '"react"|"vue"|"tailwind"|"bootstrap"'
cat Cargo.toml 2>/dev/null | grep -E 'axum|actix'
```

확정된 스택 (CSS + 토큰 전략 반드시 포함):
```
- 프론트엔드: <React | Vue | Svelte | ...>
- CSS 프레임워크: <Tailwind v4 | Bootstrap 5 | shadcn/ui | ...>  ← 필수
- Design Token Strategy: <none | basic | 3-tier | 5-tier>         ← 필수
- Dark Mode: <yes | no>
- Multi-brand: <yes | no>
- 백엔드: <Rust/Axum | Spring Boot | ...>
- 컴포넌트 패턴: <utility-first | BEM | 컴포넌트 라이브러리>
```

## 2. UI 구조 설계

스펙의 요구사항을 화면 단위로 분해한다:
- 화면 목록 (스펙 요구사항 → 화면 매핑)
- 컴포넌트 트리 (재사용 컴포넌트 식별)
- 데이터 흐름 (API → 컴포넌트 → 사용자)
- 반응형 브레이크포인트

## 3. build 핸드오프

설계 결과를 build가 소비할 수 있는 형식으로 정리한다:

```
## UX Handoff

### 확정 스택
- 프론트엔드: <framework>
- CSS 프레임워크: <framework + version>        ← 반드시 포함
- Design Token Strategy: <none|basic|3-tier|5-tier>  ← 반드시 포함
- Dark Mode: <yes|no>
- Multi-brand: <yes|no>
- 컴포넌트 패턴: <pattern>

### 화면 목록
- <화면명>: <스펙 요구사항 ID> → <컴포넌트 경로>

### 공유 컴포넌트
- <컴포넌트명>: <역할>

### 구현 순서 (우선순위)
1. <화면명> — 이유
2. <화면명>
```
