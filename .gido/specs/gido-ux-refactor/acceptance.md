# GIDO Web UX Refactoring — Acceptance Criteria

> Given-When-Then 형식. 본 인수 조건은 [requirements.md](./requirements.md)의 요구사항을 검증 가능한 시나리오로 변환한다.

## AC-1: 5뷰 IA (G-SFR-IA-001, 002)

**Given** GIDO 웹이 새 IA로 빌드된 상태에서
**When** 사용자가 사이드바를 확인하면
**Then** 정확히 5개 아이템(`Overview`, `Workflow`, `Quality & Compliance`, `AI Engines`, `Projects`)만 보여야 한다
**And** 기존 31개 페이지 직접 링크는 사이드바에 노출되지 않는다

**Given** 사용자가 기존 URL `/specs`, `/quality`, `/muse` 등에 접속할 때
**When** 페이지가 로드되면
**Then** 308 리다이렉트로 새 라우트(`/workflow`, `/quality-compliance`, `/engines`)로 이동되어야 한다

## AC-2: 9단계 워크플로우 (G-UIR-WF-001~003)

**Given** `Overview` 뷰에서
**When** 페이지가 렌더링되면
**Then** 9개 단계 카드가 가로로 배치된 진행 띠가 화면 중앙 영역에 보여야 한다

**Given** 현재 프로젝트가 `Code Create` 단계를 실행 중일 때
**When** Overview를 열면
**Then** 해당 단계 카드만 강조 스타일(테두리/배경)이 적용되어야 한다

**Given** 사용자가 `Validate` 단계 카드를 클릭하면
**When** 클릭 이벤트가 발생하면
**Then** URL은 `/workflow/validate`로 변경되어야 한다

## AC-3: 이중 모드 (G-UIR-MODE-001~005)

**Given** 사용자가 Operator 모드로 Overview를 보고 있을 때
**When** 헤더의 모드 토글을 Developer로 변경하면
**Then** 페이지 리로드 없이 위젯이 디테일 표현(테이블/diff)으로 갱신되어야 한다
**And** URL 경로는 변경되지 않아야 한다
**And** 갱신은 100ms 이내에 완료되어야 한다 (G-PER-MODE-001)

**Given** 사용자가 Developer 모드로 선택한 뒤 브라우저를 닫고
**When** 다음 방문 시 GIDO 웹을 열면
**Then** Developer 모드가 자동 복원되어야 한다

## AC-4: 컴포넌트 시스템 (G-STR-COMP-001~003)

**Given** 프로젝트 빌드 시
**When** `GIDO/web/src/components/ui/` 디렉토리를 확인하면
**Then** Card, Tabs, Table, Dialog, DropdownMenu, Toast, Tooltip, Badge, Button, Input 컴포넌트 파일이 소스 형태로 존재해야 한다
**And** `package.json`에 `shadcn-ui` 런타임 의존성이 없어야 한다

## AC-5: 5계층 디자인 토큰 (G-DAR-TOKEN-001~003, 007)

**Given** `GIDO/web/src/styles/tokens/` 디렉토리 구조에서
**When** 파일 목록을 확인하면
**Then** `1-primitive.css`, `2-reference.css`, `3-system.css`, `4-component.css`, `5-variant.css` 5개 파일이 존재해야 한다

**Given** 사용자가 처음 GIDO 웹에 접속할 때
**When** 페이지가 로드되면
**Then** 다크 모드가 기본 적용되어야 한다

**Given** PR에서 Primitive 토큰을 추가하는 변경이 발생할 때
**When** CI가 실행되면
**Then** PR에 `design-system-owner` 라벨이 없으면 차단되어야 한다

## AC-6: Overview 콘텐츠 (G-UIR-OV-001~004)

**Given** Overview 뷰가 로드되면
**When** 상단 영역을 확인하면
**Then** 8개 KPI 카드(스펙 커버리지, TDD 패스율, 컴플라이언스, 품질 게이트, 진행 중 실험, 보안 이슈, 빌드 안정성, 요구사항 드리프트)가 보여야 한다

**Given** Overview 우측 영역에서
**When** AI 엔진 상태 위젯을 확인하면
**Then** Sponte/MUSE/Copula/FDE 4개 엔진의 상태가 실시간으로 표시되어야 한다

## AC-7: 개별 프로젝트 뷰 (G-UIR-PROJ-001)

**Given** Projects 뷰에서 특정 프로젝트를 선택할 때
**When** 프로젝트 페이지가 로드되면
**Then** KPI 카드는 보이지 않아야 한다
**And** 상단에 해당 프로젝트의 9단계 진행 타임라인이 보여야 한다
**And** 하단에 현재 단계의 작업면이 전체 폭으로 보여야 한다

## AC-8: 성능 (G-PER-OV-001, G-PER-MODE-001)

**Given** Lighthouse 성능 측정에서
**When** Overview 페이지를 측정하면
**Then** First Contentful Paint ≤ 1.5초, Largest Contentful Paint ≤ 2.5초여야 한다

## AC-9: 마이그레이션 (G-SFR-MIG-001~003)

**Given** 본 리팩토링 작업에서
**When** git 로그를 확인하면
**Then** 모든 작업 커밋은 `feature/ux-v2` 브랜치에 있어야 한다
**And** `main`으로의 머지는 단 1개의 PR로 발생해야 한다

**Given** 머지 직전 CI에서
**When** E2E 회귀 테스트를 실행하면
**Then** 스펙 작성·코드 생성·품질 확인 3개 동선이 모두 통과해야 한다

## AC-10: 헌법 준수 (G-COR-CONST-001~006)

**Given** 신규 컴포넌트 PR에서
**When** 파일 변경 목록을 확인하면
**Then** `*.test.tsx` 파일이 동일 PR에 포함되어야 한다 (K-TDD-001)

**Given** 코드 변경 PR에서
**When** ESLint 검사를 실행하면
**Then** Tailwind 임의 색(`bg-[#xxx]`) 또는 인라인 hex 값 사용 시 에러를 발생시켜야 한다 (K-INV-001)

**Given** AI가 생성한 코드/문서가 UI에 표시될 때
**When** 해당 영역을 확인하면
**Then** "AI 생성" 라벨이 보여야 한다 (K-LAW_004)

## AC-11: 접근성 (G-STR-A11Y-002)

**Given** Overview 페이지에서
**When** Tab 키만으로 모든 인터랙티브 요소를 순회하면
**Then** 모든 버튼/링크/토글에 포커스가 도달 가능해야 한다
**And** 포커스 표시(focus ring)가 시각적으로 명확해야 한다

## 검증 자동화

```bash
# 스펙 형식 검증
gido check spec gido-ux-refactor

# 갭 분석 (스펙 vs 구현)
gido analyze gap gido-ux-refactor

# 품질 게이트
gido check gate

# E2E (Phase 8 완료 후)
cd GIDO/web && bun run test:e2e
```
