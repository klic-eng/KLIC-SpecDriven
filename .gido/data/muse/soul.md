# MUSE Soul — GIDO-SpecDriven

> 이 프로젝트의 핵심 가치관과 철학. 모든 결정의 기준.

---

## Core Value

**품질은 협상 불가(Quality is non-negotiable)**

*Added: 2026-05-29*
*Tags: philosophy*

스펙이 코드를 이끌고, 테스트가 스펙을 증명한다. 증거 없는 "완료"는 없다.

---

## Design Principles

### 1. 최소 diff 우선 (K-CHANGE-002)
기능 추가 > 리팩터 > 포맷 변경 순으로 범위를 좁힌다. 요청된 것만 바꾼다.

*Added: 2026-05-29 | Tags: code-quality, change-management*

### 2. 팬텀 목적지 금지 (G-SFR-IA-004)
사이드바 항목은 독립 목적지여야 한다. stage/tab 딥링크는 호스트 페이지 내부 탭으로 강등한다.

*Added: 2026-05-29 | Tags: ux, ia, navigation*

### 3. 정규소스 단일성 (K-INV-001)
같은 데이터(스타일 토큰, 라우트 규칙, 스펙)는 한 곳에만 존재한다. 정규소스를 두 번 쓰면 불일치가 생긴다.

*Added: 2026-05-29 | Tags: architecture, data-integrity*

### 4. 관제센터 패러다임
Overview는 전사 KPI·추이·분포를 한 화면에서 조망한다. 스펙 상세, 워크플로우 작업큐와 혼합하지 않는다.

*Added: 2026-05-29 | Tags: ux, overview, information-architecture*

---

## Tech DNA

| 레이어 | 결정 | 이유 |
|--------|------|------|
| 언어 | Rust (backend) + TypeScript (frontend) | 안전성 + 생태계 |
| CSS | Tailwind v4 + 5-tier 디자인 토큰 | 멀티브랜드·다크모드 |
| 컴포넌트 | shadcn/ui (Radix 기반) | 접근성·코드 소유 |
| 상태 | TanStack Query v5 + URL state | 서버 상태 분리 |
| 테스트 | Vitest + Testing Library | DOM 단위 격리 |

*Added: 2026-05-29 | Source: ADR-2026-001*
