# WCAG Inspector Tasks

> Spec: wcag-inspector
> Version: 1.0.0
> Created: 2026-02-25

## Progress Summary

| Tier | Total | Done | Progress |
|------|-------|------|----------|
| MVP | 14 | 0 | 0% |
| Core | 16 | 0 | 0% |
| Product | 12 | 0 | 0% |
| RFP | 0 | 0 | 0% |
| **Total** | **42** | **0** | **0%** |

---

## MVP Tier

> Minimum Viable Product - Must ship first

### 1. Setup & Infrastructure

- [ ] **1.1** Project scaffolding (React 19 + Vite + TypeScript + Tailwind 4)
  - Requirement: G-COR-CONST-001~005
  - Est: 2h
  - Deps: None

- [ ] **1.2** Core type definitions (AnalysisResult, CriterionResult, Finding, ElementInfo)
  - Requirement: G-SFR-RPT-002
  - Est: 1h
  - Deps: 1.1

### 2. URL Input & Validation

- [ ] **2.1** URL_Validator implementation (format validation, SSRF prevention)
  - Requirement: G-SFR-URL-001, G-SFR-URL-002, G-SER-INPUT-001, G-SER-INPUT-002
  - Est: 3h
  - Deps: 1.2
  - TDD: Write test first

- [ ] **2.2** HTML_Parser implementation (Cheerio DOM parsing)
  - Requirement: G-SFR-PARSE-001, G-SFR-PARSE-002, G-SFR-PARSE-003
  - Est: 3h
  - Deps: 2.1
  - TDD: Write test first

### 3. Analysis Engine (axe-core)

- [ ] **3.1** Engine_Selector & Axe_Core_Engine integration
  - Requirement: G-SFR-EVAL-001, G-SFR-EVAL-002, G-SFR-EVAL-005, G-SFR-EVAL-010, G-SFR-EVAL-012, G-SFR-EVAL-013, G-SFR-EVAL-014
  - Est: 4h
  - Deps: 2.2
  - TDD: Write test first

- [ ] **3.2** Standard & Level selection (WCAG/KWCAG, A/AA/AAA)
  - Requirement: G-SFR-SEL-001, G-SFR-SEL-002, G-SFR-SEL-004, G-SFR-SEL-007, G-SFR-SEL-009
  - Est: 2h
  - Deps: 3.1

- [ ] **3.3** Score_Calculator (overall + per-criterion)
  - Requirement: G-SFR-SCORE-001, G-SFR-SCORE-002, G-SFR-SCORE-004
  - Est: 2h
  - Deps: 3.1
  - TDD: Write test first (boundary: 0%, 50%, 100%)

### 4. Report & Recommendations

- [ ] **4.1** Report_Generator (Analysis_Report object)
  - Requirement: G-SFR-RPT-001, G-SFR-RPT-002, G-SFR-RPT-003, G-SFR-RPT-004
  - Est: 3h
  - Deps: 3.3

- [ ] **4.2** Element_Locator (CSS selector, XPath, snippet)
  - Requirement: G-SFR-ELEM-001, G-SFR-ELEM-002, G-SFR-ELEM-003
  - Est: 2h
  - Deps: 3.1
  - TDD: Write test first

- [ ] **4.3** Recommendation_Engine (actionable steps)
  - Requirement: G-SFR-REC-001, G-SFR-REC-002
  - Est: 3h
  - Deps: 4.1

### 5. UI Layer (MVP)

- [ ] **5.1** Responsive layout (320px+, mobile/tablet/desktop)
  - Requirement: G-UIR-RESP-001, G-UIR-RESP-002, G-UIR-RESP-003
  - Est: 4h
  - Deps: 1.1

- [ ] **5.2** Keyboard accessibility & focus management
  - Requirement: G-UIR-KBD-001, G-UIR-KBD-002, G-UIR-KBD-003, G-UIR-KBD-004, G-UIR-KBD-005
  - Est: 3h
  - Deps: 5.1

- [ ] **5.3** Progress indicator & analysis status
  - Requirement: G-UIR-PROG-001, G-UIR-PROG-002, G-UIR-PROG-003, G-UIR-PROG-004
  - Est: 2h
  - Deps: 5.1

- [ ] **5.4** Error handling UI (messages, retry)
  - Requirement: G-QUR-ERR-001, G-QUR-ERR-002, G-QUR-ERR-003, G-QUR-ERR-004
  - Est: 2h
  - Deps: 5.1

### 6. MVP Testing

- [ ] **6.1** Unit tests (URL_Validator, Score_Calculator, HTML_Parser)
  - Requirement: G-TER-UNIT-001, G-TER-UNIT-002, G-TER-COV-001
  - Coverage: 80%+
  - Est: 4h
  - Deps: 2.1, 2.2, 3.3

---

## Core Tier

> Essential features for production use

### 7. Additional Engines

- [ ] **7.1** Pa11y_Engine integration
  - Requirement: G-SFR-EVAL-003, G-SFR-EVAL-011
  - Est: 3h
  - Deps: MVP complete

- [ ] **7.2** KWCAG_Analyzer (33 checkpoints)
  - Requirement: G-SFR-EVAL-004, G-SFR-EVAL-006, G-SFR-EVAL-008, G-SFR-SEL-003, G-SFR-SEL-006, G-SFR-SEL-008, G-SFR-SEL-011
  - Est: 4h
  - Deps: 7.1

- [ ] **7.3** WCAG version selection (2.0/2.1/2.2)
  - Requirement: G-SFR-EVAL-009, G-SFR-RPT-005, G-SFR-SEL-005, G-SFR-SEL-010
  - Est: 2h
  - Deps: 7.1

- [ ] **7.4** Principle-level scoring
  - Requirement: G-SFR-SCORE-003
  - Est: 2h
  - Deps: 7.1

### 8. Export

- [ ] **8.1** PDF Export (jsPDF)
  - Requirement: G-SFR-PDF-001, G-SFR-PDF-002, G-SFR-PDF-003, G-SFR-PDF-004
  - Est: 4h
  - Deps: MVP complete

- [ ] **8.2** CSV Export (UTF-8)
  - Requirement: G-SFR-CSV-001, G-SFR-CSV-002, G-SFR-CSV-003, G-SFR-CSV-004
  - Est: 2h
  - Deps: MVP complete

### 9. CI/CD & Hooks

- [ ] **9.1** GitHub Actions workflow
  - Requirement: G-SFR-CI-001, G-SFR-CI-002, G-SFR-CI-003, G-SFR-CI-004, G-SFR-CI-005, G-SFR-CI-006
  - Est: 3h
  - Deps: MVP complete

- [ ] **9.2** Pre-commit hook
  - Requirement: G-SFR-HOOK-001, G-SFR-HOOK-002, G-SFR-HOOK-003, G-SFR-HOOK-004, G-SFR-HOOK-005
  - Est: 3h
  - Deps: 9.1

### 10. Code Scanning

- [ ] **10.1** Code_Scanner (HTML/CSS/JSX/TSX)
  - Requirement: G-SFR-SCAN-001, G-SFR-SCAN-002, G-SFR-SCAN-003, G-SFR-SCAN-004, G-SFR-SCAN-005
  - Est: 4h
  - Deps: MVP complete

- [ ] **10.2** Configuration_Manager (checker.config.json)
  - Requirement: G-SFR-CFG-001, G-SFR-CFG-002, G-SFR-CFG-003, G-SFR-CFG-004, G-SFR-CFG-005, G-SFR-CFG-006
  - Est: 2h
  - Deps: 10.1

### 11. UI Enhancements (Core)

- [ ] **11.1** Dark mode toggle
  - Requirement: G-UIR-DARK-001, G-UIR-DARK-002, G-UIR-DARK-003, G-UIR-DARK-004
  - Est: 2h
  - Deps: MVP complete

- [ ] **11.2** Output format switcher (table/list)
  - Requirement: G-SFR-FMT-001, G-SFR-FMT-002, G-SFR-FMT-003, G-SFR-FMT-004, G-SFR-FMT-005
  - Est: 2h
  - Deps: MVP complete

- [ ] **11.3** Element context expansion (200 chars)
  - Requirement: G-SFR-ELEM-004, G-SFR-REC-003, G-SFR-REC-004
  - Est: 2h
  - Deps: MVP complete

### 12. Core Security & Testing

- [ ] **12.1** TLS enforcement & dependency audit
  - Requirement: G-SER-DATA-001, G-SER-DEP-001
  - Est: 2h
  - Deps: MVP complete

- [ ] **12.2** Integration tests (axe-core, Pa11y, PDF/CSV)
  - Requirement: G-TER-INT-001, G-TER-INT-002
  - Coverage: 80%+
  - Est: 4h
  - Deps: 7.1, 8.1, 8.2

---

## Product Tier

> Polish and user experience

### 13. AI Fix Suggestions

- [ ] **13.1** AI_Fix_Suggester (LLM integration)
  - Requirement: G-SFR-AI-001, G-SFR-AI-002, G-SFR-AI-003, G-SFR-AI-004
  - Est: 6h
  - Deps: Core complete

- [ ] **13.2** Data masking for AI API
  - Requirement: G-SER-DATA-002, G-COR-CONST-006, G-COR-CONST-007
  - Est: 2h
  - Deps: 13.1

### 14. Accessibility Tree & Viewport

- [ ] **14.1** Accessibility_Tree_Inspector
  - Requirement: G-SFR-TREE-001~007
  - Est: 6h
  - Deps: Core complete

- [ ] **14.2** Multi-viewport rendering (375/768/1920px)
  - Requirement: G-SFR-VP-001~010, G-SFR-PARSE-005
  - Est: 6h
  - Deps: Core complete

### 15. Project Management & Crawling

- [ ] **15.1** Project_Manager (CRUD, recent list)
  - Requirement: G-SFR-PROJ-001~010
  - Est: 4h
  - Deps: Core complete

- [ ] **15.2** Crawler (auto page collection)
  - Requirement: G-SFR-CRAWL-001~011
  - Est: 6h
  - Deps: 15.1

- [ ] **15.3** Exclusion & priority settings
  - Requirement: G-SFR-PRIO-001~007
  - Est: 3h
  - Deps: 15.2

- [ ] **15.4** URL/file evaluation modes
  - Requirement: G-SFR-EVAL-MODE-001~006
  - Est: 3h
  - Deps: 15.1

### 16. Inspection Settings & Reports

- [ ] **16.1** Inspection settings (encoding, DTD, JS)
  - Requirement: G-SFR-SET-001~006
  - Est: 3h
  - Deps: Core complete

- [ ] **16.2** Project compliance rate & reports
  - Requirement: G-SFR-COMP-001~008
  - Est: 4h
  - Deps: 15.1

### 17. Tauri Desktop

- [ ] **17.1** Tauri 2.x application shell
  - Requirement: G-SFR-TAURI-001~011
  - Est: 8h
  - Deps: Core complete

- [ ] **17.2** Tauri security (file system restriction)
  - Requirement: G-SER-DATA-003
  - Est: 2h
  - Deps: 17.1

---

## RFP Tier (Future)

> Request for Proposal - Future consideration

(향후 고려 사항 없음)

---

## Task Dependencies

```
1.1 ──▶ 1.2 ──▶ 2.1 ──▶ 2.2 ──▶ 3.1 ──▶ 3.2
                                   │       │
                                   ├──▶ 3.3 ──▶ 4.1 ──▶ 4.3
                                   └──▶ 4.2
         1.1 ──▶ 5.1 ──▶ 5.2
                  │
                  ├──▶ 5.3
                  └──▶ 5.4
         MVP ──▶ 7.1 ──▶ 7.2
                  │       │
                  ├──▶ 7.3
                  └──▶ 7.4
         MVP ──▶ 8.1
         MVP ──▶ 8.2
         MVP ──▶ 9.1 ──▶ 9.2
         MVP ──▶ 10.1 ──▶ 10.2
         Core ──▶ 13.1 ──▶ 13.2
         Core ──▶ 14.1
         Core ──▶ 14.2
         Core ──▶ 15.1 ──▶ 15.2 ──▶ 15.3
                  │
                  └──▶ 15.4
         Core ──▶ 17.1 ──▶ 17.2
```

---

## TDD Checklist

For each implementation task:

1. [ ] Read requirement from requirements.md
2. [ ] Write failing test (RED)
3. [ ] Write minimum code to pass (GREEN)
4. [ ] Refactor if needed (REFACTOR)
5. [ ] Update task status

---

## Blockers & Risks

| Issue | Impact | Mitigation | Status |
|-------|--------|------------|--------|
| axe-core 브라우저 환경 필요 | 서버사이드 테스트 불가 | Puppeteer/Playwright headless 사용 | Open |
| KWCAG 2.2 공식 규격 접근 | 평가 기준 불확실 | NIA 가이드라인 확보 | Open |
| LLM API 외부 의존성 | 오프라인 미작동 | fallback 규칙 기반 제안 구현 | Open |
| Tauri Rust 툴체인 | 빌드 환경 복잡 | CI에서 자동 설정 | Open |

---

## Work Log

| Date | Task | Status | Notes |
|------|------|--------|-------|
| 2026-02-25 | Initial planning | 🟢 | |

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | 2026-02-25 | GIDO Axis | Initial tasks |
