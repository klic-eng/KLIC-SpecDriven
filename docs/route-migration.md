# Route Migration — GIDO Web UX Refactor

> Spec: [`gido-ux-refactor`](../.gido/specs/gido-ux-refactor/requirements.md) — G-SFR-IA-001~003, G-SFR-MIG-002
> ADR: [2026-001](./adr/2026-001-web-ux-refactor.md)
> Status: Current V2 IA + legacy redirect source
> Last updated: 2026-05-29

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

> **v0.2.0 변경 (2026-05-29)**: G-SFR-IA-004 팬텀 목적지 금지 적용. 최상위 항목 6개 상한(G-SFR-IA-005).
> Code·Review·Gate·System Status·Docs는 팬텀 목적지(stage/tab 딥링크)로 판정되어 최상위에서 제거됨.

| 그룹 | 사이드바 항목 | 경로 |
|------|---------------|------|
| — | Dashboard | `/` |
| Core Workflow | Spec | `/specs` |
| Core Workflow | Workflow | `/workflow` |
| Analysis & Check | Web | `/web-analysis` |
| Analysis & Check | Quality | `/quality` |
| AI Engines | Sponte | `/engines/sponte` |
| AI Engines | MUSE | `/engines/muse` |
| AI Engines | Copula | `/engines/copula` |
| AI Engines | FDE UI/UX | `/engines/fde` |
| Management | Projects | `/projects` |
| Management | Settings | `/settings` |

**팬텀 목적지 → 호스트 페이지 내부 탭으로 강등** (사이드바 미노출):

| 구 항목 | 실제 목적지 | 진입 방법 |
|---------|------------|-----------|
| Code | `/workflow/code-create` | Workflow 페이지 내 stage 탭 |
| Review | `/workflow/code-review` | Workflow 페이지 내 stage 탭 |
| Gate | `/workflow/gate-check` | Workflow 페이지 내 stage 탭 |
| System Status | `/settings?panel=system` | Settings 페이지 내 패널 |
| Docs | `/projects?tab=guide` | Projects 페이지 내 탭 |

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
# /specs, /specs/:id 는 Spec 뷰 정규 경로 — 리다이렉트 없음 (v0.2.0, G-SFR-IA-002)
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

- `/specs`, `/specs/:id`는 **Spec 뷰 정규 경로**이므로 리다이렉트 목록에 없습니다. v0.1.0에 있던 두 규칙은 v0.2.0(T12-2)에서 제거됐습니다.
- `/specs/:id/:phase`, `/specs/:id/steering`은 레거시 동적 서브경로이므로 리다이렉트를 유지합니다.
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
| 2026-05-29 | v0.2.0 T12-2: `/specs`·`/specs/:id` 리다이렉트 규칙 제거 (Spec 뷰 정규 경로로 전환). §2 사이드바 IA에서 팬텀 목적지 5개 제거 및 강등 내역 추가. |
