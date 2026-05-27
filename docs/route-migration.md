# Route Migration — GIDO Web UX Refactor

> Spec: [`gido-ux-refactor`](../.gido/specs/gido-ux-refactor/requirements.md) — G-SFR-IA-001~003, G-SFR-MIG-002
> ADR: [2026-001](./adr/2026-001-web-ux-refactor.md)
> Status: Current V2 IA + legacy redirect source
> Last updated: 2026-05-26

본 문서는 GIDO Web의 현재 정보 구조와 v1 레거시 경로 리다이렉트의 정규소스입니다. 구현 위치는 `GIDO/web/src/AppRouter.tsx`와 `GIDO/web/src/redirects.ts`입니다.

---

## 1. 현재 V2 라우트

| 경로 | 화면 | 책임 |
|------|------|------|
| `/`, `/dashboard` | Overview | KPI, 워크플로우 스트립, 최근 스펙, 엔진 상태 |
| `/specs`, `/specs/:id` | SpecManagement | 스펙 목록, 품질/요구사항 요약, 상세 진입 |
| `/workflow`, `/workflow/:stage` | Workflow | 9단계 파이프라인과 단계별 패널 |
| `/web-analysis`, `/analyze` | WebAnalysis | IA, 화면, WCAG, 디자인 시스템, 이슈, 리포트 |
| `/quality` | QualityCompliance | 품질 내부 탭 |
| `/engines`, `/engines/:engine` | AiEngines | Sponte, MUSE, FDE 등 엔진 상태 |
| `/engines/copula`, `/copula` | CopulaGraph | Copula 지식 그래프 |
| `/projects`, `/projects/:id`, `/projects/:id/:tab` | Projects | 프로젝트 포트폴리오와 상세 |
| `/settings` | Settings | 시스템 상태와 환경 설정 |

## 2. 사이드바 IA

| 그룹 | 사이드바 항목 | 경로 |
|------|---------------|------|
| Dashboard | Dashboard | `/` |
| Core Workflow | Spec | `/specs` |
| Core Workflow | Workflow | `/workflow` |
| Core Workflow | Code | `/workflow/code-create` |
| Core Workflow | Review | `/workflow/code-review` |
| Analysis & Check | Web | `/web-analysis` |
| Analysis & Check | Quality | `/quality` |
| Analysis & Check | Gate | `/workflow/gate-check` |
| AI Engines | Sponte | `/engines/sponte` |
| AI Engines | MUSE | `/engines/muse` |
| AI Engines | Copula | `/engines/copula` |
| AI Engines | FDE UI/UX | `/engines/fde` |
| Management | Projects | `/projects` |
| Management | Settings | `/settings` |
| Management | System Status | `/settings?panel=system` |
| Management | Docs | `/projects?tab=guide` |

`컴플라이언스`, `보안`, `갭 분석`, `영향 분석`, `동기화`는 사이드바 메뉴가 아니라 `/quality` 내부 탭입니다.

## 3. Quality 내부 탭

| 탭 | URL |
|----|-----|
| 품질 | `/quality` |
| 컴플라이언스 | `/quality?tab=compliance` |
| 보안 | `/quality?tab=security` |
| 갭 분석 | `/quality?tab=gap-analysis` |
| 영향 분석 | `/quality?tab=impact` |
| 동기화 | `/quality?tab=sync-status` |

직접 탭 URL로 진입해도 사이드바 active 상태는 `Quality`에만 표시되어야 합니다.

---

## 4. Legacy v1 → V2 리다이렉트

`GIDO/web/src/redirects.ts`의 `V1_TO_V2`와 1:1로 맞아야 합니다. SPA 내부에서는 `<Navigate replace>`로 처리합니다.

```text
/specs              → /workflow?stage=spec
/specs/:id          → /projects/:id
/specs/:id/:phase   → /projects/:id?phase=:phase
/specs/:id/steering → /projects/:id/steering
/constitution       → /quality?tab=compliance
/compliance         → /quality?tab=compliance
/sync               → /quality?tab=sync-status
/impact             → /quality?tab=impact
/code-review        → /workflow?stage=code-review
/security-audit     → /workflow?stage=security-audit
/quality-gate       → /workflow/gate-check
/search             → /projects
/diff/:id           → /projects/:id/diff
/impact/:id         → /projects/:id/impact
/impact/:id/:phase  → /projects/:id/impact?phase=:phase
/amen               → /engines/muse
/fde                → /engines/fde
/muse               → /engines/muse
/muse/patterns      → /engines/muse?tab=patterns
/muse/instincts     → /engines/muse?tab=instincts
/muse/search        → /engines/muse?tab=search
/muse/memory        → /engines/muse?tab=memory
/copula             → /engines/copula
/context            → /projects
/guide              → /projects?tab=guide
```

주의:

- `/specs`와 `/specs/:id`는 현재 V2 네이티브 라우트로도 존재합니다. AppRouter에서는 네이티브 라우트가 먼저 매칭됩니다.
- `/sync`의 현재 목적지는 `sync-status` 탭입니다. 예전 `tab=sync`는 유효 탭이 아닙니다.
- `/quality-gate`는 Quality 탭이 아니라 Workflow의 Gate 화면(`/workflow/gate-check`)으로 이동합니다.

## 5. 검증

```bash
cd GIDO/web
bun run test:run src/redirects.test.ts
bun run test:run src/components/layout/Sidebar.test.tsx
```

문서/구현 동기화 체크:

- `docs/route-migration.md` §4의 경로 목록과 `V1_TO_V2`가 동일해야 합니다.
- `/quality?tab=*` 하위 탭은 사이드바에 별도 링크로 노출하지 않습니다.
- 품질 하위 탭 URL에서는 `Quality` 사이드바 항목만 active입니다.

## 6. 변경 로그

| 날짜 | 변경 |
|------|------|
| 2026-05-23 | 최초 작성 |
| 2026-05-26 | 현재 V2 IA, Quality 내부 탭, 실제 redirect target 기준으로 갱신 |
