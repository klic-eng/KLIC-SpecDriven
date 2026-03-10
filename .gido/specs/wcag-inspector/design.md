# WCAG Inspector Design

> Spec: wcag-inspector
> Version: 1.0.0
> Created: 2026-02-25

## Architecture Overview

### System Context (Mermaid)

```mermaid
graph LR
    subgraph System["WCAG Inspector"]
        UI[Web UI - React 19]
        ENGINE[Engine Layer]
        REPORT[Report Layer]
        EXPORT[Export Layer]
    end

    User((User)) --> UI
    UI --> ENGINE
    ENGINE --> AXE[axe-core]
    ENGINE --> PA11Y[Pa11y]
    ENGINE --> KWCAG[KWCAG Analyzer]
    ENGINE --> REPORT
    REPORT --> EXPORT
    EXPORT --> PDF[PDF]
    EXPORT --> CSV[CSV]

    DEV((Developer)) --> CLI[CLI / CI/CD]
    CLI --> ENGINE

    TAURI[Tauri Desktop] --> UI
```

### Component Diagram (Mermaid)

```mermaid
graph TB
    subgraph Presentation["Presentation Layer"]
        WEB[Web App - React 19]
        TAURI[Tauri Desktop Shell]
        CLI[CLI - Node.js]
    end

    subgraph Core["Core Engine Layer"]
        URL_VAL[URL_Validator]
        HTML_PARSE[HTML_Parser - Cheerio]
        ENG_SEL[Engine_Selector]
        SCORE[Score_Calculator]
        ELEM[Element_Locator]
        REC[Recommendation_Engine]
    end

    subgraph Engines["Analysis Engines"]
        AXE[Axe_Core_Engine]
        PA11Y[Pa11y_Engine]
        KWCAG[KWCAG_Analyzer]
    end

    subgraph Output["Output Layer"]
        RPT[Report_Generator]
        FMT[Output_Formatter]
        PDF[PDF Export]
        CSV_EXP[CSV Export]
    end

    subgraph Integration["Integration Layer"]
        CI[CI_CD_Integration]
        HOOK[Pre_Commit_Hook]
        SCAN[Code_Scanner]
        CFG[Configuration_Manager]
    end

    WEB --> URL_VAL
    TAURI --> URL_VAL
    CLI --> URL_VAL
    URL_VAL --> HTML_PARSE
    HTML_PARSE --> ENG_SEL
    ENG_SEL --> AXE
    ENG_SEL --> PA11Y
    ENG_SEL --> KWCAG
    AXE --> SCORE
    PA11Y --> SCORE
    KWCAG --> SCORE
    SCORE --> RPT
    RPT --> FMT
    RPT --> PDF
    RPT --> CSV_EXP
    RPT --> ELEM
    RPT --> REC
    CI --> SCAN
    HOOK --> SCAN
    SCAN --> CFG
```

---

## Data Model

### Core Types (TypeScript)

```typescript
interface AnalysisResult {
  url: string;
  timestamp: string;
  engine: 'axe-core' | 'pa11y';
  standard: 'WCAG' | 'KWCAG';
  wcagVersion?: '2.0' | '2.1' | '2.2';
  level?: 'A' | 'AA' | 'AAA';
  score: number; // 0-100
  principleScores: PrincipleScore[];
  criterionResults: CriterionResult[];
  findings: Finding[];
}

interface CriterionResult {
  id: string;           // e.g. "1.1.1"
  name: string;
  status: 'pass' | 'fail' | 'incomplete' | 'inapplicable';
  score: number;
  findings: Finding[];
}

interface Finding {
  criterion: string;
  severity: 'critical' | 'serious' | 'moderate' | 'minor';
  element: ElementInfo;
  description: string;
  recommendation: string;
  codeExample?: string;
}

interface ElementInfo {
  selector: string;     // CSS selector
  xpath: string;
  snippet: string;      // max 200 chars
  context: string;      // surrounding HTML
}
```

---

## Sequence Diagrams

### URL Analysis Flow (Mermaid)

```mermaid
sequenceDiagram
    participant U as User
    participant UI as Web UI
    participant V as URL_Validator
    participant P as HTML_Parser
    participant E as Engine_Selector
    participant A as axe-core
    participant S as Score_Calculator
    participant R as Report_Generator

    U->>UI: Enter URL + Click Analyze
    UI->>V: validate(url)
    V-->>UI: { valid: true }
    UI->>P: fetch & parse(url)
    P-->>UI: DOM tree
    UI->>E: select engine
    E->>A: analyze(dom, options)
    A-->>E: raw results
    E->>S: calculate(results)
    S-->>R: scores
    R-->>UI: AnalysisReport
    UI-->>U: Display results
```

### CI/CD Flow (Mermaid)

```mermaid
sequenceDiagram
    participant D as Developer
    participant GH as GitHub Actions
    participant CI as CI_CD_Integration
    participant S as Code_Scanner
    participant E as Engine

    D->>GH: git push
    GH->>CI: trigger workflow
    CI->>S: scan changed files
    S-->>CI: file list
    CI->>E: analyze files
    E-->>CI: results
    alt Score >= threshold
        CI-->>GH: PASS
    else Score < threshold
        CI-->>GH: FAIL + comment
    end
```

---

## Security Design

### Input Validation (G-SER-INPUT-001~003)

- **SSRF Prevention**: 내부 IP 대역 차단 (10.x, 172.16-31.x, 192.168.x, 127.x)
- **Protocol Restriction**: http/https만 허용, javascript:/data: 차단
- **Path Traversal**: 설정 파일 경로 검증

### Data Protection (G-SER-DATA-001~003)

- **Transport**: TLS 1.2+ 강제
- **AI API**: 민감 데이터 마스킹 후 전송
- **File Access**: Tauri에서 프로젝트 디렉토리 제한

---

## Technology Stack

| Layer | Technology | Rationale |
|-------|-----------|-----------|
| Frontend | React 19 + TypeScript | 컴포넌트 기반 UI, 타입 안전성 |
| Styling | Tailwind CSS 4 | 유틸리티 기반, 반응형 |
| State | Zustand | 경량 상태 관리 |
| Engine | axe-core 4.x | 업계 표준, 57%+ 자동 감지율 |
| Engine (alt) | Pa11y 7.x | CLI/CI 최적화 |
| Parser | Cheerio 1.x | 서버사이드 HTML 파싱 |
| PDF | jsPDF | 클라이언트 사이드 PDF 생성 |
| Desktop | Tauri 2.x | 경량 크로스 플랫폼 (< 100MB) |
| Test | Vitest + Playwright | 단위/E2E 테스트 |
| CI | GitHub Actions | CI/CD 자동화 |

---

## Traceability

| Requirement | Design Component | Source File | Test File |
|-------------|-----------------|-------------|-----------|
| G-SFR-URL-001~004 | URL_Validator | `src/validators/url-validator.ts` | `tests/validators/url-validator.test.ts` |
| G-SFR-PARSE-001~005 | HTML_Parser | `src/parsers/html-parser.ts` | `tests/parsers/html-parser.test.ts` |
| G-SFR-EVAL-001~014 | Engine_Selector, Engines | `src/engines/*.ts` | `tests/engines/*.test.ts` |
| G-SFR-SCORE-001~004 | Score_Calculator | `src/scoring/calculator.ts` | `tests/scoring/calculator.test.ts` |
| G-SFR-RPT-001~005 | Report_Generator | `src/reports/generator.ts` | `tests/reports/generator.test.ts` |
| G-SFR-ELEM-001~004 | Element_Locator | `src/locators/element-locator.ts` | `tests/locators/element-locator.test.ts` |
| G-SFR-REC-001~004 | Recommendation_Engine | `src/recommendations/engine.ts` | `tests/recommendations/engine.test.ts` |
| G-SFR-PDF-001~003 | Export_Module (PDF) | `src/exports/pdf.ts` | `tests/exports/pdf.test.ts` |
| G-SFR-CSV-001~003 | Export_Module (CSV) | `src/exports/csv.ts` | `tests/exports/csv.test.ts` |
| G-SFR-SEL-001~011 | Standard_Selector, Level_Selector | `src/selectors/*.ts` | `tests/selectors/*.test.ts` |
| G-SFR-CI-001~006 | CI_CD_Integration | `src/ci/github-actions.ts` | `tests/ci/github-actions.test.ts` |
| G-SFR-HOOK-001~005 | Pre_Commit_Hook | `src/hooks/pre-commit.ts` | `tests/hooks/pre-commit.test.ts` |
| G-SFR-SCAN-001~005 | Code_Scanner | `src/scanners/code-scanner.ts` | `tests/scanners/code-scanner.test.ts` |
| G-SFR-CFG-001~006 | Configuration_Manager | `src/config/manager.ts` | `tests/config/manager.test.ts` |
| G-SER-INPUT-001~003 | URL_Validator | `src/validators/url-validator.ts` | `tests/validators/security.test.ts` |
| G-SER-DATA-001~003 | Data Protection | `src/security/*.ts` | `tests/security/*.test.ts` |

---

## Open Questions

- [ ] axe-core vs Pa11y 기본 엔진 선택: axe-core (정확도 우선) vs Pa11y (속도 우선)
- [ ] Tauri 2.x 오프라인 모드에서 엔진 번들링 방식

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | 2026-02-25 | GIDO Axis | Initial design |
