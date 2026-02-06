---
spec_id: "dark-mode-fix"
version: "1.0.0"
tier: "mvp"
status: "in_progress"

# 자동화용 테이블 (CLI가 파싱)
requirements:
  - { id: G-SFR-DARK-001, tier: MVP, status: implemented }
  - { id: G-SFR-DARK-002, tier: MVP, status: implemented }
  - { id: G-SFR-DARK-003, tier: Core, status: implemented }
  - { id: G-UIR-DARK-001, tier: MVP, status: pending }
  - { id: G-UIR-DARK-002, tier: Core, status: implemented }

quality_gates:
  test_coverage: 80
  visual_regression: pass
---

# 웹 대시보드 다크모드 수정 요구사항

> Spec: dark-mode-fix
> Version: 1.0.0
> Created: 2026-02-05
> Status: Draft

## Overview

### Purpose

웹 대시보드의 다크모드 기능이 Tailwind CSS 4에서 올바르게 작동하지 않는 문제를 해결합니다. 현재 `dark:` 클래스가 적용되지 않아 사용자가 테마를 전환해도 스타일이 변경되지 않습니다.

### Scope

- **In Scope**:
  - Tailwind CSS 4에서의 다크모드 설정 (`class` 전략)
  - 초기 렌더링 시 플래시(Flash) 방지
  - 테마 상태 지속성 (localStorage)
  - 시스템 테마 설정 감지 (prefers-color-scheme)

- **Out of Scope**:
  - 다크모드 색상 톤 변경 (기존 색상 유지)
  - 테마별 커스텀 색상 팔레트 추가

### Stakeholders

| Role | Name | Responsibility |
|------|------|----------------|
| Product Owner | | Approval |
| Tech Lead | | Architecture Review |
| Frontend Developer | | Implementation |

---

## 0. 헌법 준수 (G-COR-CONST)

### 0.1 GIDO 개발 규칙

✅ **[G-COR-CONST-001]** MVP
When 개발자가 다크모드 수정 기능을 구현하면, 시스템은 **SHALL** 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성해야 한다.
- K-TDD-001 준수

✅ **[G-COR-CONST-002]** MVP
When 코드가 머지 요청되면, 시스템은 **SHALL** 해당 기능에 대한 테스트 존재 여부를 검증해야 한다.
- K-TDD-002 준수

✅ **[G-COR-CONST-003]** MVP
When 기능을 구현하면, 시스템은 **SHALL** 이 requirements.md에 명시된 요구사항만 구현해야 한다.
- K-SPEC-001 준수

---

## 1. Functional Requirements

### 1.1 다크모드 설정 (G-SFR-DARK)

✅ **[G-SFR-DARK-001]** MVP: Tailwind CSS 4 다크모드 전략 설정
When 웹 애플리케이션이 초기화되면, 시스템은 **SHALL** Tailwind CSS 4의 `class` 기반 다크모드 전략을 사용해야 한다.
- **Acceptance Criteria**:
  - [ ] `index.css`에 `@variant dark (&:where(.dark, .dark *))`가 정의되어 있다
  - [ ] `.dark` 클래스가 `<html>` 또는 `<body>` 요소에 적용되면 다크모드 스타일이 활성화된다
  - [ ] 모든 `dark:` 프리픽스가 있는 Tailwind 클래스가 올바르게 동작한다

✅ **[G-SFR-DARK-002]** MVP: 테마 전환 기능
When 사용자가 테마 토글 버튼을 클릭하면, 시스템은 **SHALL** 라이트/다크 모드를 전환하고 상태를 localStorage에 저장해야 한다.
- **Acceptance Criteria**:
  - [ ] 토글 버튼 클릭 시 `theme` 상태가 즉시 변경된다
  - [ ] `gido-theme` 키로 localStorage에 현재 테마가 저장된다
  - [ ] 페이지 새로고침 시 이전 테마가 복원된다

🔵 **[G-SFR-DARK-003]** Core: 시스템 테마 감지
When 사용자가 이전에 테마를 설정하지 않았으면, 시스템은 **SHALL** 운영체제의 `prefers-color-scheme` 설정을 따라야 한다.
- **Acceptance Criteria**:
  - [ ] localStorage에 저장된 테마가 없을 때 시스템 설정을 확인한다
  - [ ] 시스템이 다크모드이면 앱이 다크모드로 시작한다
  - [ ] 시스템이 라이트모드이면 앱이 라이트모드로 시작한다

### 1.2 UI 컴포넌트 (G-UIR-DARK)

✅ **[G-UIR-DARK-001]** MVP: 테마 토글 버튼
When 헤더가 렌더링되면, 시스템은 **SHALL** 현재 테마에 따른 아이콘(☀️/🌙)을 표시하는 토글 버튼을 제공해야 한다.
- **Acceptance Criteria**:
  - [ ] 다크모드에서는 Sun(태양) 아이콘이 표시된다
  - [ ] 라이트모드에서는 Moon(달) 아이콘이 표시된다
  - [ ] 버튼에 `aria-label`이 제공된다
  - [ ] 호버 시 배경색이 변경된다

🔵 **[G-UIR-DARK-002]** Core: 플래시 방지
When 페이지가 로드되면, 시스템은 **SHALL** 테마 적용 전 백색 플래시(Flash of Unstyled Content)가 발생하지 않도록 해야 한다.
- **Acceptance Criteria**:
  - [ ] `index.html`에 인라인 스크립트로 초기 테마 설정이 적용된다
  - [ ] React hydration 전에 이미 올바른 테마 클래스가 적용된다
  - [ ] 페이지 로드 시 시각적 깜빡임이 없다

---

## 2. Non-Functional Requirements

### 2.1 Performance (G-SNR-PERF)

✅ **[G-SNR-PERF-001]** MVP
When 테마가 전환되면, 시스템은 **SHALL** 100ms 이내에 스타일 변경을 완료해야 한다.

### 2.2 Accessibility (G-SNR-A11Y)

✅ **[G-SNR-A11Y-001]** MVP
When 테마 토글 버튼이 렌더링되면, 시스템은 **SHALL** `aria-label`을 통해 현재 상태와 전환 동작을 설명해야 한다.

### 2.3 Browser Compatibility (G-SNR-BRW)

✅ **[G-SNR-BRW-001]** MVP
When 웹 애플리케이션이 실행되면, 시스템은 **SHALL** 최신 브라우저(Chrome 90+, Firefox 88+, Safari 14+, Edge 90+)에서 다크모드가 작동해야 한다.

---

## 3. Technical Design (개요)

### 3.1 수정 파일 목록

| 파일 | 변경 내용 |
|------|----------|
| `web/src/index.css` | `@variant dark` 지시문 추가 |
| `web/index.html` | 초기 테마 설정 인라인 스크립트 추가 |
| `web/src/hooks/useTheme.ts` | 플래시 방지 로직 개선 (필요시) |

### 3.2 구현 방법

1. **Tailwind CSS 4 다크모드 설정**
   ```css
   /* web/src/index.css */
   @import "tailwindcss";

   @variant dark (&:where(.dark, .dark *));
   ```

2. **초기 테마 방지 스크립트**
   ```html
   <!-- web/index.html -->
   <script>
     (function() {
       const theme = localStorage.getItem('gido-theme') ||
                    (window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
       if (theme === 'dark') {
         document.documentElement.classList.add('dark');
       }
     })();
   </script>
   ```

---

## 4. Constraints

### Technical Constraints

- Tailwind CSS 4.1.18 이상 사용 (`@tailwindcss/vite` 플러그인)
- React 19로 마이그레이션 완료된 상태
- 기존 `dark:` 프리픽스 클래스들은 그대로 유지

### Business Constraints

- 사용자 설정이 시스템 설정보다 우선한다
- 기본 테마는 다크모드

---

## 5. Assumptions

- 사용자 브라우저가 localStorage를 지원한다
- 사용자 브라우저가 CSS 변수와 `:where()` 선택자를 지원한다

---

## Tier Classification

| 아이콘 | 티어 | RFC 2119 | 설명 |
|--------|------|----------|------|
| ✅ | MVP | SHALL | 필수 구현 (다크모드 기본 기능) |
| 🔵 | Core | SHALL | 핵심 기능 (시스템 테마 감지, 플래시 방지) |
| 🟡 | Product | SHOULD | 권장 기능 |
| 🔴 | RFP | MAY | 선택 기능 |

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | 2026-02-05 | | Initial draft - Dark mode fix for Tailwind CSS 4 |
| 1.0.1 | 2026-02-05 | TDD Agent | Implementation: Added @variant dark, flash prevention script, useTheme tests (10/10 passing) |

---

## Implementation Status

### Completed (MVP Tier)

**G-SFR-DARK-001: Tailwind CSS 4 다크모드 전략 설정**
- Status: Implemented
- File: `web/src/index.css`
- Changes: Added `@variant dark (&:where(.dark, .dark *))`
- Tests: Passing (HTML class application test)

**G-SFR-DARK-002: 테마 전환 기능**
- Status: Implemented
- File: `web/src/hooks/useTheme.ts`
- Tests: 4 tests passing (toggle, localStorage persistence)
- Coverage: Theme toggle, localStorage save/load

**G-SFR-DARK-003: 시스템 테마 감지**
- Status: Implemented
- File: `web/src/hooks/useTheme.ts`
- Tests: 3 tests passing (system dark, system light, priority)
- Changes: Now respects system preference when no saved theme

**G-UIR-DARK-002: 플래시 방지**
- Status: Implemented
- File: `web/index.html`
- Changes: Added inline script for initial theme detection

### Pending

**G-UIR-DARK-001: 테마 토글 버튼**
- Status: Pending (requires manual verification)
- Note: Theme toggle component exists but needs manual testing verification
