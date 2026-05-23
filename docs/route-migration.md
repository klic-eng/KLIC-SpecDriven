# Route Migration — GIDO Web UX Refactor (v1 → v2)

> Spec: [`gido-ux-refactor`](../.gido/specs/gido-ux-refactor/requirements.md) — G-SFR-IA-001~003, G-SFR-MIG-002
> ADR: [2026-001](./adr/2026-001-web-ux-refactor.md)
> Status: Phase 1 (T1-1) — 라우트 매핑 표 (정규소스)
> Last updated: 2026-05-23

본 문서는 GIDO 웹 v1(현재 25개 라우트, 28개 페이지)을 v2(5뷰 IA)로 통폐합하는 정규 라우트 매핑이다. **본 문서가 진실의 단일 출처**이며, 모든 308 리다이렉트와 회귀 테스트는 이 매핑에 근거한다.

---

## 1. v2 최상위 라우트 (5뷰)

| v2 라우트 | 뷰 | 책임 |
|---|---|---|
| `/` | Overview | 관제센터 (KPI · 9단계 워크플로우 · AI 엔진 · 프로젝트 · 로그) |
| `/workflow` | Workflow | 스펙 → 코드 → 리뷰 (9단계 작업면) |
| `/workflow/:stage` | Workflow Stage | 9단계 중 특정 단계 작업면 |
| `/quality` | Quality & Compliance | 품질·보안·규제·드리프트 |
| `/engines` | AI Engines | Sponte/MUSE/Copula/FDE 통합 |
| `/projects` | Projects | 프로젝트 목록 |
| `/projects/:id` | Project Detail | 개별 프로젝트 (9단계 타임라인 + 현재 단계 작업면) |

비로그인 경로(`/login`)는 유지.

---

## 2. v1 → v2 매핑 표 (25 라우트)

| # | v1 경로 | v1 페이지 | v2 경로 | v2 뷰 | 비고 |
|---|---|---|---|---|---|
| 1 | `/login` | Login | `/login` | (인증) | 변경 없음 |
| 2 | `/` | Dashboard | `/` | Overview | 정보 밀도 대폭 상향 (관제센터) |
| 3 | `/specs` | SpecList | `/workflow?stage=spec` | Workflow | Workflow 내부 탭/필터 |
| 4 | `/specs/:id` | SpecDetail | `/projects/:id` | Project Detail | 프로젝트 컨텍스트로 이동 |
| 5 | `/specs/:id/:phase` | SpecDetail | `/projects/:id?phase=:phase` | Project Detail | 쿼리 파라미터화 |
| 6 | `/specs/:id/steering` | SteeringPage | `/projects/:id/steering` | Project Detail (탭) | 프로젝트 내부 탭 |
| 7 | `/constitution` | Constitution | `/quality?tab=constitution` | Quality & Compliance | Compliance 탭 |
| 8 | `/sync` | SyncStatus | `/quality?tab=sync` | Quality & Compliance | Compliance 탭 |
| 9 | `/quality` | Quality | `/quality` | Quality & Compliance | 기본 탭 |
| 10 | `/search` | Search | `/projects?q=:query` | Projects | 전역 검색은 Projects 필터로 |
| 11 | `/diff/:id` | Diff | `/projects/:id/diff` | Project Detail (탭) | 프로젝트 내부 |
| 12 | `/impact` | ImpactList | `/quality?tab=impact` | Quality & Compliance | Impact 탭 |
| 13 | `/impact/:id` | Impact | `/projects/:id/impact` | Project Detail (탭) | 프로젝트 내부 |
| 14 | `/impact/:id/:phase` | Impact | `/projects/:id/impact?phase=:phase` | Project Detail | 쿼리 파라미터화 |
| 15 | `/amen` | (Navigate→/muse) | `/engines/muse` | AI Engines | 기존 리다이렉트 유지 |
| 16 | `/fde` | FdePage | `/engines/fde` | AI Engines | 엔진 통합 |
| 17 | `/muse` | MuseDashboard | `/engines/muse` | AI Engines | 엔진 통합 |
| 18 | `/muse/patterns` | MusePatterns | `/engines/muse?tab=patterns` | AI Engines | 엔진 내부 탭 |
| 19 | `/muse/instincts` | MuseInstincts | `/engines/muse?tab=instincts` | AI Engines | 엔진 내부 탭 |
| 20 | `/muse/search` | MuseSearch | `/engines/muse?tab=search` | AI Engines | 엔진 내부 탭 |
| 21 | `/muse/memory` | MuseMemory | `/engines/muse?tab=memory` | AI Engines | 엔진 내부 탭 |
| 22 | `/copula` | CopulaPage | `/engines/copula` | AI Engines | 엔진 통합 |
| 23 | `/context` | ProjectContextPage | `/projects` | Projects | 프로젝트 목록 진입점 |
| 24 | `/guide` | Guide | `/projects?tab=guide` | Projects | 보조 탭 |

---

## 3. v1 라우팅 안 된 페이지 (7) — 신규 진입점 부여

기존 코드에 페이지 컴포넌트는 존재하나 App.tsx에 라우팅되지 않은 페이지들.
v2에서는 각 뷰의 탭/섹션으로 정식 통합한다.

| # | v1 페이지 | v1 진입 | v2 경로 | v2 뷰 | 처리 |
|---|---|---|---|---|---|
| 25 | AutoFix | 미라우팅 | `/quality?tab=autofix` | Quality & Compliance | Quality 탭으로 통합 |
| 26 | Compliance | 미라우팅 | `/quality?tab=compliance` | Quality & Compliance | Quality 탭으로 통합 |
| 27 | GapAnalysis | 미라우팅 | `/quality?tab=gap` | Quality & Compliance | Quality 탭으로 통합 |
| 28 | HadaReview | 미라우팅 | `/workflow/review?mode=hada` | Workflow | Code Review 단계 변형 |
| 29 | MappingPage | 미라우팅 | `/projects/:id/mapping` | Project Detail (탭) | 프로젝트 내부 탭 |
| 30 | Phases | 미라우팅 | `/workflow` | Workflow | Workflow 메인 뷰의 9단계 띠로 흡수 |
| 31 | Validation | 미라우팅 | `/workflow/validate` | Workflow Stage | 9단계 중 Validate 단계 |

---

## 4. 308 영구 리다이렉트 명세 (G-SFR-MIG-002)

다음 v1 경로는 v2 출시 시점에 308 리다이렉트로 처리한다. 쿼리 파라미터(`:id`, `:phase`)는 v2에서 보존한다.

```text
/specs              → /workflow?stage=spec                       (308)
/specs/:id          → /projects/:id                              (308)
/specs/:id/:phase   → /projects/:id?phase=:phase                 (308)
/specs/:id/steering → /projects/:id/steering                     (308)
/constitution       → /quality?tab=constitution                  (308)
/sync               → /quality?tab=sync                          (308)
/search             → /projects                                  (308, query 보존)
/diff/:id           → /projects/:id/diff                         (308)
/impact             → /quality?tab=impact                        (308)
/impact/:id         → /projects/:id/impact                       (308)
/impact/:id/:phase  → /projects/:id/impact?phase=:phase          (308)
/amen               → /engines/muse                              (308, 기존 동작 유지)
/fde                → /engines/fde                               (308)
/muse               → /engines/muse                              (308)
/muse/patterns      → /engines/muse?tab=patterns                 (308)
/muse/instincts     → /engines/muse?tab=instincts                (308)
/muse/search        → /engines/muse?tab=search                   (308)
/muse/memory        → /engines/muse?tab=memory                   (308)
/copula             → /engines/copula                            (308)
/context            → /projects                                  (308)
/guide              → /projects?tab=guide                        (308)
```

**구현 위치**: `GIDO/web/src/redirects.ts` (T1-3)
**테스트 위치**: `GIDO/web/src/redirects.test.ts`

---

## 5. 뷰별 흡수 페이지 카운트 (검증용)

| v2 뷰 | 흡수 v1 페이지 수 | 페이지 목록 |
|---|---|---|
| Overview | 1 | Dashboard |
| Workflow | 6 | SpecList, HadaReview, Phases, Validation, AutoFix(검토), Diff(부분) |
| Quality & Compliance | 7 | Quality, SyncStatus, Constitution, ImpactList, Compliance, AutoFix, GapAnalysis |
| AI Engines | 7 | FdePage, MuseDashboard, MusePatterns, MuseInstincts, MuseSearch, MuseMemory, CopulaPage |
| Projects | 6 | ProjectContextPage, SpecDetail, SteeringPage, Impact, MappingPage, Diff(상세) |
| (인증) | 1 | Login |

**총계**: 28 페이지 (일부는 2뷰에 동시 노출되나 정규소스는 한 곳)

---

## 6. 데이터 무결성 검증 (정규소스 단일성 — K-INV-001)

⚠️ AutoFix, Diff는 두 뷰에 동시 흡수되어 보이지만, **정규소스는 단일하게 유지**한다:

- AutoFix의 정규 위치: `Quality & Compliance > autofix 탭`
- AutoFix의 보조 노출: Workflow의 코드 리뷰 단계에서 "AutoFix 제안" 인라인 카드 (탭 진입은 정규 경로로)
- Diff의 정규 위치: `Project Detail > diff 탭`
- Diff의 보조 노출: Workflow의 코드 리뷰 단계에서 diff 미리보기

라우터의 컴포넌트 임포트는 **한 곳에서만** 발생해야 하며, ESLint 룰로 강제한다 (T4-2 연계).

---

## 7. 변경 로그

| 날짜 | 변경 | 작성자 |
|---|---|---|
| 2026-05-23 | 최초 작성 (28개 페이지 v1→v2 매핑 확정) | acc0mplish |

---

## 8. 검증 명령

```bash
# 매핑 무결성 (v1 라우트 누락 검사)
grep -E "<Route path=" GIDO/web/src/App.tsx | wc -l   # 기대값: 25
ls GIDO/web/src/pages/ | grep -v test | wc -l         # 기대값: 28

# 본 문서에 모든 페이지가 매핑되었는지
for p in $(ls GIDO/web/src/pages/ | grep -v test | sed 's/.tsx//'); do
  grep -q "$p" docs/route-migration.md || echo "MISSING: $p"
done
```
