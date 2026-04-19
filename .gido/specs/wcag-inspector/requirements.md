---
spec_id: "wcag-inspector"
title: "WCAG Inspector - Web Accessibility Analysis Tool"
version: "1.0.0"
tier: "product"
status: "draft"
created: "2026-02-25"
author: "GIDO Axis"
tags: ["accessibility", "wcag", "kwcag", "tauri", "axe-core", "pa11y"]
---

# WCAG Inspector Requirements

> Spec: wcag-inspector
> Version: 1.0.0
> Created: 2026-02-25
> Status: Draft

## Context

### Current State

- **기존 코드**: 없음 (신규 프로젝트)
- **인프라**: 프론트엔드 웹 애플리케이션 + Tauri 데스크톱 앱
- **문제점**: 한국 웹 접근성(KWCAG 2.2)을 지원하는 통합 접근성 검사 도구 부재. 기존 도구(axe, Pa11y)는 KWCAG 미지원

### Dependencies

| Dependency | Version | Purpose |
|------------|---------|---------|
| axe-core | ^4.x | WCAG 자동 접근성 검사 엔진 |
| Pa11y | ^7.x | CLI/CI 최적화 접근성 검사 엔진 |
| Cheerio | ^1.x | 서버사이드 HTML DOM 파싱 |
| Tauri | ^2.x | 크로스 플랫폼 데스크톱 앱 프레임워크 |
| React | ^19.x | 프론트엔드 UI 프레임워크 |
| Puppeteer/Playwright | latest | 브라우저 자동화 (다중 뷰포트 렌더링) |
| jsPDF/pdfmake | latest | PDF 내보내기 |

### Related Files

> 추적가능성(RTM)을 위한 요구사항-코드 매핑

| File Path | Relationship | Notes |
|-----------|--------------|-------|
| `src/engines/axe-core.ts` | created | axe-core 엔진 통합 |
| `src/engines/pa11y.ts` | created | Pa11y 엔진 통합 |
| `src/analyzers/wcag.ts` | created | WCAG 평가 로직 |
| `src/analyzers/kwcag.ts` | created | KWCAG 2.2 평가 로직 |
| `src/parsers/html-parser.ts` | created | HTML DOM 파싱 |
| `src/scoring/calculator.ts` | created | 점수 계산 |
| `src/reports/generator.ts` | created | 보고서 생성 |
| `src/exports/pdf.ts` | created | PDF 내보내기 |
| `src/exports/csv.ts` | created | CSV 내보내기 |
| `src/ci/github-actions.yml` | created | CI/CD 통합 |
| `src-tauri/` | created | Tauri 데스크톱 앱 |
| `checker.config.json` | created | 파일 스캔 설정 |

### Stakeholders

| Role | Name | Responsibility |
|------|------|----------------|
| Product Owner | | 요구사항 승인, 우선순위 결정 |
| Tech Lead | | 아키텍처 설계, 기술 검토 |
| Developer | | 구현, 테스트 |
| QA | | 접근성 검증, 테스트 시나리오 |

## Overview

### Purpose

WCAG 2.0/2.1/2.2 및 KWCAG 2.2 기준으로 웹사이트 접근성을 평가하는 종합 분석 도구

### Scope

- **In Scope**: URL/파일 기반 접근성 분석, axe-core/Pa11y 엔진, 점수 계산, 보고서, PDF/CSV 내보내기, CI/CD 통합, 프로젝트 관리, 크롤링, Tauri 데스크톱 앱
- **Out of Scope**: 수동 접근성 검사 체크리스트, 접근성 교육 콘텐츠, 브라우저 확장 프로그램

## Glossary

| Term | Definition |
|------|-----------|
| WCAG_Analyzer | 웹사이트 HTML을 분석하여 WCAG 기준 준수 여부를 평가하는 시스템 |
| Axe_Core_Engine | Deque Systems의 axe-core 엔진을 통합한 WCAG 자동 검사 컴포넌트 |
| Pa11y_Engine | Pa11y 엔진을 통합한 CLI/CI 최적화 검사 컴포넌트 |
| Engine_Selector | 접근성 검사 엔진(axe-core/Pa11y) 선택 컴포넌트 |
| KWCAG_Analyzer | KWCAG 2.2 기준 평가 컴포넌트 |
| Standard_Selector | 평가 표준(WCAG/KWCAG) 선택 컴포넌트 |
| Success_Criterion | WCAG 표준의 개별 접근성 평가 기준 (27개) |
| KWCAG_Checkpoint | KWCAG 2.2의 개별 접근성 평가 항목 (33개) |
| Compliance_Level | WCAG 준수 수준 (A, AA, AAA) |
| Analysis_Report | 분석 결과 종합 보고서 객체 |
| Score_Calculator | 전체 및 개별 기준 점수 계산 컴포넌트 |
| HTML_Parser | Cheerio 기반 HTML DOM 파싱 컴포넌트 |
| Export_Module | PDF/CSV 내보내기 모듈 |
| URL_Validator | URL 유효성 검증 컴포넌트 |
| Recommendation_Engine | 문제 해결 권장사항 생성 엔진 |
| Element_Locator | 접근성 문제 HTML 요소 식별 컴포넌트 |
| AI_Fix_Suggester | LLM 기반 AI 수정 제안 컴포넌트 |
| Level_Selector | WCAG 준수 수준 선택 컴포넌트 |
| Output_Formatter | 다중 형식 결과 포맷 모듈 |
| CI_CD_Integration | GitHub Actions/CI/CD 통합 모듈 |
| Pre_Commit_Hook | 커밋 전 접근성 검사 훅 시스템 |
| Code_Scanner | HTML/CSS/JSX/TSX 파일 스캔 및 줄 번호 추적 컴포넌트 |
| Configuration_Manager | 파일 스캔/점검 설정 관리 컴포넌트 |
| Accessibility_Tree_Inspector | 접근성 트리 검사/시각화 컴포넌트 |
| Viewport_Renderer | 다중 뷰포트 렌더링/추출 컴포넌트 |
| Project_Manager | 프로젝트 CRUD 관리 컴포넌트 |
| Crawler | 자동 페이지 탐색/수집 컴포넌트 |
| Compliance_Rate_Calculator | 프로젝트 전체 준수율 계산 컴포넌트 |
| Tauri_Desktop_App | Tauri 크로스 플랫폼 데스크톱 애플리케이션 |
| Project_File | 프로젝트 정보/URL/결과 포함 파일 |
| Crawl_Configuration | 크롤링 깊이/수집 수/제외 URL 설정 |
| Inspection_Settings | 인코딩/DTD/JS 처리 점검 환경 설정 |

## 0. Constitution Compliance (G-COR-CONST)

### 0.1 GIDO Development Rules

🟢 **[G-COR-CONST-001]** MVP
When 개발자가 새로운 기능을 구현하면, 시스템은 **SHALL** 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성해야 한다.
- K-TDD-001 준수

🟢 **[G-COR-CONST-002]** MVP
When 코드가 머지 요청되면, 시스템은 **SHALL** 해당 기능에 대한 테스트 존재 여부를 검증해야 한다.
- K-TDD-002 준수

🟢 **[G-COR-CONST-003]** MVP
When 기능을 구현하면, 시스템은 **SHALL** 이 requirements.md에 명시된 요구사항만 구현해야 한다.
- K-SPEC-001 준수

🟢 **[G-COR-CONST-004]** MVP
When 시스템이 시크릿이나 API 키를 사용하면, 시스템은 **SHALL NOT** 코드에 하드코딩해야 한다.
- K-SEC-001 준수

🟢 **[G-COR-CONST-005]** MVP
When 시스템이 웹 입력을 처리하면, 시스템은 **SHALL** OWASP Top 10 취약점을 방지해야 한다.
- K-SEC-002 준수

### 0.2 Korean AI Basic Act

🟢 **[G-COR-CONST-006]** MVP
When AI_Fix_Suggester가 수정 제안을 생성하면, 시스템은 **SHALL** AI 생성 콘텐츠임을 명시해야 한다.
- K-LAW_004 준수

🟢 **[G-COR-CONST-007]** MVP
When AI_Fix_Suggester가 코드를 분석하면, 시스템은 **SHALL NOT** 개인정보(주민등록번호, 카드번호 등) 및 기밀정보를 외부 AI에 전달해야 한다.
- K-LAW_024-030 준수

---

## 1. Functional Requirements (G-SFR)

---

### 1.1 URL Input & Validation

🟢 **[G-SFR-URL-001]** MVP
WHEN 사용자가 URL을 입력하면,
URL_Validator는 URL 형식의 유효성을 **MUST** 검증한다

🟢 **[G-SFR-URL-002]** MVP
WHEN 유효하지 않은 URL이 입력되면,
URL_Validator는 설명적인 오류 메시지를 **MUST** 반환한다

🟢 **[G-SFR-URL-003]** MVP
WHEN 유효한 URL이 제출되면,
WCAG_Analyzer는 해당 URL의 웹사이트를 **MUST** 가져온다

🟢 **[G-SFR-URL-004]** MVP
IF 웹사이트를 가져오는 데 실패하면,
THEN WCAG_Analyzer는 네트워크 오류 메시지를 사용자에게 **MUST** 표시한다

---

### 1.2 HTML Parsing & DOM Analysis

🟢 **[G-SFR-PARSE-001]** MVP
WHEN 웹사이트 HTML이 수신되면,
HTML_Parser는 HTML을 DOM 트리로 **MUST** 파싱한다

🟢 **[G-SFR-PARSE-002]** MVP
HTML_Parser는 모든 HTML 요소, 속성, 텍스트 콘텐츠를 **MUST** 추출한다

🟢 **[G-SFR-PARSE-003]** MVP
IF HTML이 잘못된 형식이면,
THEN HTML_Parser는 파싱 오류를 기록하고 가능한 한 분석을 **MUST** 계속한다

🔵 **[G-SFR-PARSE-004]** Core
HTML_Parser는 인라인 스타일, 외부 스타일시트 참조, ARIA 속성을 **MUST** 보존한다

🟡 **[G-SFR-PARSE-005]** Product
WHERE 다중 뷰포트 분석이 선택되면,
HTML_Parser는 각 선택된 뷰포트 크기에 대해 HTML 파싱을 **MUST** 수행한다

---

### 1.3 WCAG & KWCAG Criteria Evaluation

🟢 **[G-SFR-EVAL-001]** MVP
Engine_Selector는 사용자가 WCAG 검사 엔진(axe-core 또는 Pa11y)을 **MUST** 선택할 수 있어야 한다

🟢 **[G-SFR-EVAL-002]** MVP
WHERE axe-core 엔진이 선택되면,
Axe_Core_Engine은 4가지 WCAG 원칙(인식 가능, 운용 가능, 이해 가능, 견고함) 모두에 대해 **MUST** 평가한다

🔵 **[G-SFR-EVAL-003]** Core
WHERE Pa11y 엔진이 선택되면,
Pa11y_Engine은 4가지 WCAG 원칙 모두에 대해 **MUST** 평가한다

🔵 **[G-SFR-EVAL-004]** Core
WHERE KWCAG 2.2 표준이 선택되면,
KWCAG_Analyzer는 4가지 KWCAG 원칙(인식의 용이성, 운용의 용이성, 이해의 용이성, 견고성) 모두에 대해 **MUST** 평가한다

🟢 **[G-SFR-EVAL-005]** MVP
WHERE WCAG 표준이 선택되면,
선택된 엔진은 27개의 Success_Criterion 각각에 대해 개별 평가를 **MUST** 수행한다

🔵 **[G-SFR-EVAL-006]** Core
WHERE KWCAG 2.2 표준이 선택되면,
KWCAG_Analyzer는 33개의 KWCAG_Checkpoint 각각에 대해 개별 평가를 **MUST** 수행한다

🟢 **[G-SFR-EVAL-007]** MVP
WHEN 분석이 완료되면,
선택된 엔진은 각 Success_Criterion에 대한 준수 상태(통과, 실패, 불완전, 해당 없음)를 **MUST** 반환한다

🔵 **[G-SFR-EVAL-008]** Core
WHEN 분석이 완료되면,
KWCAG_Analyzer는 각 KWCAG_Checkpoint에 대한 준수 상태를 **MUST** 반환한다

🔵 **[G-SFR-EVAL-009]** Core
WHERE WCAG 2.0, 2.1, 또는 2.2 버전이 선택되면,
선택된 엔진은 해당 버전의 기준에 따라 **MUST** 평가한다

🟢 **[G-SFR-EVAL-010]** MVP
Axe_Core_Engine은 평균 57% 이상의 WCAG 이슈를 자동으로 **MUST** 감지한다

🔵 **[G-SFR-EVAL-011]** Core
Pa11y_Engine은 CLI 자동화 및 CI/CD 파이프라인 통합에 **MUST** 최적화되어야 한다

🟢 **[G-SFR-EVAL-012]** MVP
WHERE axe-core가 확신할 수 없는 경우,
Axe_Core_Engine은 해당 요소를 "불완전"으로 표시하고 수동 검토가 필요함을 **MUST** 명시한다

🟢 **[G-SFR-EVAL-013]** MVP
Engine_Selector는 기본값으로 axe-core 엔진을 **MUST** 설정한다

🟢 **[G-SFR-EVAL-014]** MVP
WCAG_Analyzer는 선택된 엔진 정보를 Analysis_Report에 **MUST** 명시한다

---

### 1.4 Score Calculation

🟢 **[G-SFR-SCORE-001]** MVP
WHEN 모든 Success_Criterion이 평가되면,
Score_Calculator는 0에서 100 사이의 전체 점수를 **MUST** 계산한다

🟢 **[G-SFR-SCORE-002]** MVP
Score_Calculator는 각 Success_Criterion에 대한 개별 점수를 **MUST** 계산한다

🔵 **[G-SFR-SCORE-003]** Core
Score_Calculator는 각 WCAG 원칙(인식 가능, 운용 가능, 이해 가능, 견고함)에 대한 점수를 **MUST** 계산한다

🟢 **[G-SFR-SCORE-004]** MVP
Score_Calculator는 통과한 기준의 수를 전체 적용 가능한 기준의 수로 나눈 값을 기반으로 점수를 **MUST** 계산한다

---

### 1.5 Analysis Report Generation

🟢 **[G-SFR-RPT-001]** MVP
WHEN 분석이 완료되면,
WCAG_Analyzer는 Analysis_Report 객체를 **MUST** 생성한다

🟢 **[G-SFR-RPT-002]** MVP
Analysis_Report는 전체 점수, 개별 기준 점수, 발견 사항 목록을 **MUST** 포함한다

🟢 **[G-SFR-RPT-003]** MVP
Analysis_Report는 각 실패한 Success_Criterion에 대한 설명을 **MUST** 포함한다

🟢 **[G-SFR-RPT-004]** MVP
Analysis_Report는 분석 타임스탬프와 분석된 URL을 **MUST** 포함한다

🔵 **[G-SFR-RPT-005]** Core
Analysis_Report는 평가된 WCAG 버전을 **MUST** 명시한다

---

### 1.6 Code-Level Element Identification

🟢 **[G-SFR-ELEM-001]** MVP
WHEN 접근성 위반이 감지되면,
Element_Locator는 문제가 있는 HTML 요소를 **MUST** 식별한다

🟢 **[G-SFR-ELEM-002]** MVP
Element_Locator는 각 문제 요소에 대해 CSS 선택자 또는 XPath를 **MUST** 제공한다

🟢 **[G-SFR-ELEM-003]** MVP
Element_Locator는 문제 요소의 HTML 스니펫을 **MUST** 포함한다

🔵 **[G-SFR-ELEM-004]** Core
Element_Locator는 각 요소에 대해 최대 200자의 컨텍스트를 **MUST** 제공한다

---

### 1.7 Actionable Recommendations

🟢 **[G-SFR-REC-001]** MVP
WHEN 접근성 문제가 식별되면,
Recommendation_Engine은 해당 문제에 대한 권장사항을 **MUST** 생성한다

🟢 **[G-SFR-REC-002]** MVP
Recommendation_Engine은 각 권장사항에 대해 구체적이고 실행 가능한 단계를 **MUST** 제공한다

🔵 **[G-SFR-REC-003]** Core
Recommendation_Engine은 가능한 경우 수정된 코드 예제를 **SHOULD** 포함한다

🔵 **[G-SFR-REC-004]** Core
Recommendation_Engine은 권장사항을 우선순위(높음, 중간, 낮음)로 **MUST** 분류한다

---

### 1.8 PDF Export

🔵 **[G-SFR-PDF-001]** Core
WHEN 사용자가 PDF 내보내기를 요청하면,
Export_Module은 Analysis_Report를 PDF 형식으로 **MUST** 변환한다

🔵 **[G-SFR-PDF-002]** Core
Export_Module은 PDF에 전체 점수, 개별 기준 점수, 발견 사항, 권장사항을 **MUST** 포함한다

🔵 **[G-SFR-PDF-003]** Core
Export_Module은 PDF 파일 이름에 분석 날짜와 URL을 **MUST** 포함한다

---

### 1.9 CSV Export

🔵 **[G-SFR-CSV-001]** Core
WHEN 사용자가 CSV 내보내기를 요청하면,
Export_Module은 Analysis_Report를 CSV 형식으로 **MUST** 변환한다

🔵 **[G-SFR-CSV-002]** Core
Export_Module은 CSV에 Success_Criterion 이름, 상태, 점수, 발견 사항 수를 **MUST** 포함한다

🔵 **[G-SFR-CSV-003]** Core
Export_Module은 UTF-8 인코딩을 사용하여 특수 문자를 **MUST** 올바르게 처리한다

---

### 1.10 Standard & Level Selection

🟢 **[G-SFR-SEL-001]** MVP
Standard_Selector는 사용자가 WCAG 또는 KWCAG 2.2 표준을 **MUST** 선택할 수 있어야 한다

🟢 **[G-SFR-SEL-002]** MVP
WHERE WCAG 표준이 선택되면,
Level_Selector는 사용자가 WCAG 준수 수준 A, AA, 또는 AAA를 **MUST** 선택할 수 있어야 한다

🔵 **[G-SFR-SEL-003]** Core
WHERE KWCAG 2.2 표준이 선택되면,
KWCAG_Analyzer는 33개의 KWCAG 검사 항목 전체를 **MUST** 평가한다

🟢 **[G-SFR-SEL-004]** MVP
WHEN WCAG 준수 수준이 선택되면,
WCAG_Analyzer는 선택된 수준에 해당하는 Success_Criterion만 **MUST** 평가한다

🔵 **[G-SFR-SEL-005]** Core
Level_Selector는 각 WCAG 준수 수준에 대한 설명을 **MUST** 제공한다

🔵 **[G-SFR-SEL-006]** Core
Standard_Selector는 KWCAG 2.2 표준에 대한 설명을 **MUST** 제공한다

🟢 **[G-SFR-SEL-007]** MVP
WCAG_Analyzer는 선택된 준수 수준을 Analysis_Report에 **MUST** 명시한다

🔵 **[G-SFR-SEL-008]** Core
KWCAG_Analyzer는 선택된 표준을 Analysis_Report에 **MUST** 명시한다

🟢 **[G-SFR-SEL-009]** MVP
Level_Selector는 기본값으로 WCAG AA 수준을 **MUST** 설정한다

🔵 **[G-SFR-SEL-010]** Core
WHERE WCAG 표준이 선택되면,
WCAG_Analyzer는 각 문제에 대해 해당 준수 수준(A, AA, AAA)을 **MUST** 표시한다

🔵 **[G-SFR-SEL-011]** Core
WHERE KWCAG 2.2 표준이 선택되면,
KWCAG_Analyzer는 각 문제에 대해 해당 KWCAG 검사 항목 번호를 **MUST** 표시한다

---

### 1.11 AI-Powered Fix Suggestions

🟡 **[G-SFR-AI-001]** Product
WHEN 접근성 문제가 감지되면,
AI_Fix_Suggester는 문제가 있는 코드 스니펫을 LLM에 **MUST** 전송한다

🟡 **[G-SFR-AI-002]** Product
AI_Fix_Suggester는 각 감지된 문제에 대해 AI 기반 수정 제안을 **MUST** 반환한다

🟡 **[G-SFR-AI-003]** Product
AI_Fix_Suggester는 제안된 수정 사항에 대한 코드 예제를 **MUST** 포함한다

🟡 **[G-SFR-AI-004]** Product
IF LLM API 호출이 실패하면,
THEN AI_Fix_Suggester는 기본 규칙 기반 권장사항으로 **MUST** 대체한다

---

### 1.12 Multiple Output Formats

🔵 **[G-SFR-FMT-001]** Core
Output_Formatter는 분석 결과를 테이블 형식으로 **MUST** 표시할 수 있어야 한다

🔵 **[G-SFR-FMT-002]** Core
Output_Formatter는 분석 결과를 상세 목록 형식으로 **MUST** 표시할 수 있어야 한다

🔵 **[G-SFR-FMT-003]** Core
WHEN 사용자가 출력 형식을 선택하면,
Output_Formatter는 선택된 형식으로 결과를 **MUST** 렌더링한다

🔵 **[G-SFR-FMT-004]** Core
Output_Formatter는 테이블 형식에서 정렬 및 필터링 기능을 **SHOULD** 제공한다

🔵 **[G-SFR-FMT-005]** Core
Output_Formatter는 사용자의 출력 형식 선택을 로컬 스토리지에 **SHOULD** 저장한다

---

### 1.13 CI/CD Integration

🔵 **[G-SFR-CI-001]** Core
CI_CD_Integration은 GitHub Actions 워크플로우 파일을 **MUST** 제공한다

🔵 **[G-SFR-CI-002]** Core
CI_CD_Integration은 push 이벤트에서 접근성 검사를 **MUST** 실행할 수 있어야 한다

🔵 **[G-SFR-CI-003]** Core
CI_CD_Integration은 pull request 이벤트에서 접근성 검사를 **MUST** 실행할 수 있어야 한다

🔵 **[G-SFR-CI-004]** Core
WHEN 접근성 문제가 발견되면,
CI_CD_Integration은 워크플로우를 실패 상태로 **MUST** 표시한다

🔵 **[G-SFR-CI-005]** Core
CI_CD_Integration은 검사 결과를 pull request 코멘트로 **SHOULD** 게시할 수 있어야 한다

🔵 **[G-SFR-CI-006]** Core
CI_CD_Integration은 실패 임계값을 **MUST** 설정 가능하게 한다

---

### 1.14 Pre-commit Hook

🔵 **[G-SFR-HOOK-001]** Core
Pre_Commit_Hook은 Git pre-commit hook 설치 스크립트를 **MUST** 제공한다

🔵 **[G-SFR-HOOK-002]** Core
WHEN 개발자가 코드를 커밋하려고 하면,
Pre_Commit_Hook은 변경된 파일에 대해 접근성 검사를 **MUST** 실행한다

🔵 **[G-SFR-HOOK-003]** Core
IF 접근성 문제가 발견되면,
THEN Pre_Commit_Hook은 커밋을 차단하고 문제 목록을 **MUST** 표시한다

🔵 **[G-SFR-HOOK-004]** Core
Pre_Commit_Hook은 검사를 건너뛸 수 있는 옵션을 **MUST** 제공한다

🔵 **[G-SFR-HOOK-005]** Core
Pre_Commit_Hook은 검사 결과를 터미널에 색상으로 구분하여 **SHOULD** 표시한다

---

### 1.15 Code File Scanning

🔵 **[G-SFR-SCAN-001]** Core
Code_Scanner는 HTML, CSS, JSX, TSX 파일을 **MUST** 스캔할 수 있어야 한다

🔵 **[G-SFR-SCAN-002]** Core
WHEN 접근성 문제가 감지되면,
Code_Scanner는 문제가 있는 정확한 줄 번호를 **MUST** 제공한다

🔵 **[G-SFR-SCAN-003]** Core
Code_Scanner는 각 문제에 대해 파일 경로를 **MUST** 포함한다

🔵 **[G-SFR-SCAN-004]** Core
Code_Scanner는 문제가 있는 코드 줄과 주변 컨텍스트(앞뒤 2줄)를 **SHOULD** 표시한다

🔵 **[G-SFR-SCAN-005]** Core
Code_Scanner는 JSX 및 TSX 파일의 컴포넌트 구조를 **SHOULD** 인식한다

---

### 1.16 Configurable File Scanning

🔵 **[G-SFR-CFG-001]** Core
Configuration_Manager는 checker.config.json 설정 파일을 **MUST** 지원한다

🔵 **[G-SFR-CFG-002]** Core
Configuration_Manager는 제외할 디렉토리 목록을 **MUST** 설정할 수 있어야 한다

🔵 **[G-SFR-CFG-003]** Core
Configuration_Manager는 제외할 파일 패턴을 **MUST** 설정할 수 있어야 한다

🔵 **[G-SFR-CFG-004]** Core
Configuration_Manager는 기본적으로 node_modules, .git, dist, build 디렉토리를 **MUST** 제외한다

🔵 **[G-SFR-CFG-005]** Core
WHEN 설정 파일이 없으면,
Configuration_Manager는 기본 설정을 **MUST** 사용한다

🔵 **[G-SFR-CFG-006]** Core
IF 설정 파일이 잘못된 형식이면,
THEN Configuration_Manager는 오류 메시지를 표시하고 기본 설정을 **MUST** 사용한다

---

### 1.17 Accessibility Tree Inspection

🟡 **[G-SFR-TREE-001]** Product
Accessibility_Tree_Inspector는 웹 페이지의 접근성 트리를 **MUST** 추출한다

🟡 **[G-SFR-TREE-002]** Product
Accessibility_Tree_Inspector는 접근성 트리를 계층 구조로 **MUST** 시각화한다

🟡 **[G-SFR-TREE-003]** Product
Accessibility_Tree_Inspector는 각 노드의 역할(role), 이름(name), 상태(state)를 **MUST** 표시한다

🟡 **[G-SFR-TREE-004]** Product
Accessibility_Tree_Inspector는 각 노드의 ARIA 속성을 **MUST** 표시한다

🟡 **[G-SFR-TREE-005]** Product
WHEN 사용자가 트리 노드를 선택하면,
Accessibility_Tree_Inspector는 해당 DOM 요소를 **MUST** 강조 표시한다

🟡 **[G-SFR-TREE-006]** Product
Accessibility_Tree_Inspector는 접근성 트리를 JSON 형식으로 **SHOULD** 내보낼 수 있어야 한다

🟡 **[G-SFR-TREE-007]** Product
Accessibility_Tree_Inspector는 보조 기술이 인식하는 순서대로 노드를 **MUST** 표시한다

---

### 1.18 Multi-Viewport Responsive Analysis

🟡 **[G-SFR-VP-001]** Product
Viewport_Renderer는 웹사이트를 모바일 뷰포트(375px)에서 **MUST** 렌더링한다

🟡 **[G-SFR-VP-002]** Product
Viewport_Renderer는 웹사이트를 태블릿 뷰포트(768px)에서 **MUST** 렌더링한다

🟡 **[G-SFR-VP-003]** Product
Viewport_Renderer는 웹사이트를 데스크톱 뷰포트(1920px)에서 **MUST** 렌더링한다

🟡 **[G-SFR-VP-004]** Product
WHEN 각 뷰포트에서 렌더링이 완료되면,
Viewport_Renderer는 해당 뷰포트의 HTML과 DOM을 **MUST** 추출한다

🟡 **[G-SFR-VP-005]** Product
WCAG_Analyzer는 각 선택된 뷰포트에 대해 접근성 분석을 개별적으로 **MUST** 실행한다

🟡 **[G-SFR-VP-006]** Product
WCAG_Analyzer는 특정 뷰포트에서만 나타나는 문제를 **MUST** 식별한다

🟡 **[G-SFR-VP-007]** Product
Analysis_Report는 각 접근성 문제가 어떤 뷰포트 크기에서 발견되었는지 **MUST** 명시한다

🟡 **[G-SFR-VP-008]** Product
Viewport_Renderer는 사용자가 분석할 뷰포트를 **MUST** 선택할 수 있어야 한다

🟡 **[G-SFR-VP-009]** Product
WCAG_Analyzer는 모든 뷰포트에서 공통으로 나타나는 문제와 특정 뷰포트에서만 나타나는 문제를 **MUST** 구분한다

🟡 **[G-SFR-VP-010]** Product
WHERE 다중 뷰포트 분석이 선택되지 않으면,
WCAG_Analyzer는 기본 데스크톱 뷰포트(1920px)에서만 분석을 **MUST** 수행한다

---

### 1.19 Project Management

🟡 **[G-SFR-PROJ-001]** Product
Project_Manager는 새로운 프로젝트를 **MUST** 생성할 수 있어야 한다

🟡 **[G-SFR-PROJ-002]** Product
WHEN 프로젝트가 생성되면,
Project_Manager는 사용자가 프로젝트 이름을 **MUST** 설정할 수 있어야 한다

🟡 **[G-SFR-PROJ-003]** Product
Project_Manager는 프로젝트를 로컬 파일 시스템에 **MUST** 저장한다

🟡 **[G-SFR-PROJ-004]** Product
Project_Manager는 저장된 프로젝트를 **MUST** 열 수 있어야 한다

🟡 **[G-SFR-PROJ-005]** Product
IF 동일한 이름의 프로젝트 파일이 이미 존재하면,
THEN Project_Manager는 파일 이름에 #번호를 추가하여 **MUST** 저장한다

🟡 **[G-SFR-PROJ-006]** Product
Project_File은 프로젝트 이름, 생성 날짜, 점검 대상 URL 목록, 점검 설정, 점검 결과를 **MUST** 포함한다

🟡 **[G-SFR-PROJ-007]** Product
Project_Manager는 프로젝트를 JSON 형식으로 **MUST** 저장한다

🟡 **[G-SFR-PROJ-008]** Product
WHEN 사용자가 프로젝트를 닫으면,
Project_Manager는 저장되지 않은 변경사항이 있는지 확인하고 저장 여부를 **MUST** 물어야 한다

🟡 **[G-SFR-PROJ-009]** Product
Project_Manager는 최근에 열었던 프로젝트 목록을 **SHOULD** 유지한다

🟡 **[G-SFR-PROJ-010]** Product
Project_Manager는 최대 10개의 최근 프로젝트를 **SHOULD** 기록한다

---

### 1.20 Inspection Settings Management

🟡 **[G-SFR-SET-001]** Product
Configuration_Manager는 프로젝트 저장 경로를 **MUST** 설정할 수 있어야 한다

🟡 **[G-SFR-SET-002]** Product
Configuration_Manager는 웹페이지 다운로드 시간 제한을 5초에서 60초 사이로 **MUST** 설정할 수 있어야 한다

🟡 **[G-SFR-SET-003]** Product
Configuration_Manager는 인코딩 형식(EUC-KR, KSC_5601, UTF-8, UTF-16)을 **MUST** 선택할 수 있어야 한다

🟡 **[G-SFR-SET-004]** Product
Configuration_Manager는 DTD 형식(HTML4.01, XHTML1.0, XHTML1.1, HTML5)을 **MUST** 선택할 수 있어야 한다

🟡 **[G-SFR-SET-005]** Product
Configuration_Manager는 JavaScript 코드 처리 활성화 여부를 **MUST** 설정할 수 있어야 한다

🟡 **[G-SFR-SET-006]** Product
Configuration_Manager는 기본 인코딩을 UTF-8, 기본 DTD를 HTML5, 기본 다운로드 시간 제한을 30초로 **MUST** 설정한다

---

### 1.21 Auto Crawling

🟡 **[G-SFR-CRAWL-001]** Product
Crawler는 시작 URL로부터 링크를 따라 자동으로 페이지를 **MUST** 수집한다

🟡 **[G-SFR-CRAWL-002]** Product
Crawl_Configuration은 수집할 최대 페이지 수를 **MUST** 설정할 수 있어야 한다

🟡 **[G-SFR-CRAWL-003]** Product
WHERE 수집 페이지 수가 0으로 설정되면,
Crawler는 무한대로 페이지를 **MUST** 수집한다

🟡 **[G-SFR-CRAWL-004]** Product
Crawl_Configuration은 크롤링 깊이 제한을 **MUST** 설정할 수 있어야 한다

🟡 **[G-SFR-CRAWL-005]** Product
WHILE 크롤링이 진행 중이면,
Crawler는 현재 수집된 페이지 수와 진행 상황을 **MUST** 표시한다

🟡 **[G-SFR-CRAWL-006]** Product
Crawler는 사용자가 크롤링을 **MUST** 취소할 수 있어야 한다

🟡 **[G-SFR-CRAWL-007]** Product
WHEN 크롤링이 완료되면,
Crawler는 수집된 모든 URL을 프로젝트에 **MUST** 추가한다

🟡 **[G-SFR-CRAWL-008]** Product
Crawler는 이미 방문한 URL을 중복으로 **MUST NOT** 수집한다

🟡 **[G-SFR-CRAWL-009]** Product
Crawler는 robots.txt 규칙을 **MUST** 준수한다

🟡 **[G-SFR-CRAWL-010]** Product
IF 페이지 다운로드가 설정된 시간 제한을 초과하면,
THEN Crawler는 해당 페이지를 건너뛰고 다음 페이지로 **MUST** 진행한다

🟡 **[G-SFR-CRAWL-011]** Product
Crawler는 수집된 각 페이지의 URL, 제목, 수집 시간을 **MUST** 기록한다

---

### 1.22 URL & File Evaluation

🟡 **[G-SFR-EVAL-MODE-001]** Product
WCAG_Analyzer는 URL 평가 모드를 **MUST** 지원한다

🟡 **[G-SFR-EVAL-MODE-002]** Product
WCAG_Analyzer는 파일 평가 모드를 **MUST** 지원한다

🟡 **[G-SFR-EVAL-MODE-003]** Product
WHERE 파일 평가 모드가 선택되면,
WCAG_Analyzer는 사용자가 로컬 HTML 파일을 **MUST** 선택할 수 있어야 한다

🟡 **[G-SFR-EVAL-MODE-004]** Product
WHERE 파일 평가 모드가 선택되면,
WCAG_Analyzer는 여러 HTML 파일을 한 번에 **MUST** 선택할 수 있어야 한다

🟡 **[G-SFR-EVAL-MODE-005]** Product
WCAG_Analyzer는 URL 평가와 파일 평가를 동일한 프로젝트에서 혼합하여 **SHOULD** 사용할 수 있어야 한다

🟡 **[G-SFR-EVAL-MODE-006]** Product
WHERE 파일 평가 모드에서,
WCAG_Analyzer는 파일의 상대 경로 리소스를 **MUST** 올바르게 처리한다

---

### 1.23 Exclusion & Priority Settings

🟡 **[G-SFR-PRIO-001]** Product
Crawl_Configuration은 점검 제외 URL 목록을 **MUST** 설정할 수 있어야 한다

🟡 **[G-SFR-PRIO-002]** Product
Crawl_Configuration은 우선 점검 URL 목록을 **MUST** 설정할 수 있어야 한다

🟡 **[G-SFR-PRIO-003]** Product
Crawl_Configuration은 URL 패턴을 사용하여 제외 규칙을 **MUST** 설정할 수 있어야 한다

🟡 **[G-SFR-PRIO-004]** Product
WHEN 크롤링 중 제외 URL 목록에 포함된 URL을 발견하면,
Crawler는 해당 URL을 **MUST NOT** 수집한다

🟡 **[G-SFR-PRIO-005]** Product
WHEN 점검이 시작되면,
WCAG_Analyzer는 우선 점검 URL을 먼저 **MUST** 평가한다

🟡 **[G-SFR-PRIO-006]** Product
Crawl_Configuration은 제외 URL 목록에 정규 표현식을 **SHOULD** 사용할 수 있어야 한다

🟡 **[G-SFR-PRIO-007]** Product
Crawl_Configuration은 제외 및 우선순위 설정을 프로젝트 파일에 **MUST** 저장한다

---

### 1.24 Project Report & Compliance Rate

🟡 **[G-SFR-COMP-001]** Product
Compliance_Rate_Calculator는 프로젝트 내 모든 점검 대상의 준수율을 **MUST** 계산한다

🟡 **[G-SFR-COMP-002]** Product
Compliance_Rate_Calculator는 프로젝트 전체 준수율을 백분율로 **MUST** 표시한다

🟡 **[G-SFR-COMP-003]** Product
Compliance_Rate_Calculator는 각 개별 페이지의 준수율을 **MUST** 계산한다

🟡 **[G-SFR-COMP-004]** Product
Analysis_Report는 가장 낮은 준수율을 가진 페이지를 **MUST** 강조 표시한다

🟡 **[G-SFR-COMP-005]** Product
Analysis_Report는 프로젝트 내 총 페이지 수, 점검 완료 페이지 수, 실패 페이지 수를 **MUST** 표시한다

🟡 **[G-SFR-COMP-006]** Product
Compliance_Rate_Calculator는 준수율을 통과한 Success_Criterion 수를 전체 적용 가능한 Success_Criterion 수로 나눈 값으로 **MUST** 계산한다

🟡 **[G-SFR-COMP-007]** Product
Analysis_Report는 프로젝트 보고서를 PDF로 **SHOULD** 내보낼 수 있어야 한다

🟡 **[G-SFR-COMP-008]** Product
Analysis_Report는 프로젝트 보고서에 각 페이지의 주요 문제 요약을 **SHOULD** 포함한다

---

### 1.25 Tauri Desktop Application

🟡 **[G-SFR-TAURI-001]** Product
Tauri_Desktop_App은 Windows, macOS, Linux 운영체제에서 **MUST** 실행되어야 한다

🟡 **[G-SFR-TAURI-002]** Product
Tauri_Desktop_App은 네이티브 파일 시스템 접근을 **MUST** 제공한다

🟡 **[G-SFR-TAURI-003]** Product
Tauri_Desktop_App은 프로젝트 파일을 로컬 파일 시스템에 저장하고 **MUST** 불러올 수 있어야 한다

🟡 **[G-SFR-TAURI-004]** Product
Tauri_Desktop_App은 네이티브 파일/폴더 선택 대화상자를 **MUST** 제공한다

🟡 **[G-SFR-TAURI-005]** Product
Tauri_Desktop_App은 애플리케이션 메뉴 바(새 프로젝트, 열기, 저장, 종료)를 **MUST** 제공한다

🟡 **[G-SFR-TAURI-006]** Product
Tauri_Desktop_App은 웹 버전의 모든 기능을 **MUST** 지원한다

🟡 **[G-SFR-TAURI-007]** Product
Tauri_Desktop_App은 오프라인 모드에서 로컬 파일 평가를 **MUST** 지원한다

🟡 **[G-SFR-TAURI-008]** Product
WHERE 인터넷 연결이 없으면,
Tauri_Desktop_App은 URL 평가 기능을 비활성화하고 사용자에게 **MUST** 알린다

🟡 **[G-SFR-TAURI-009]** Product
Tauri_Desktop_App은 운영체제의 네이티브 알림을 사용하여 점검 완료를 **SHOULD** 알린다

🟡 **[G-SFR-TAURI-010]** Product
Tauri_Desktop_App은 애플리케이션 설정을 로컬에 **MUST** 저장한다

🟡 **[G-SFR-TAURI-011]** Product
Tauri_Desktop_App은 자동 업데이트 확인 기능을 **SHOULD** 제공한다

---

## 2. Non-Functional Requirements

### 2.1 Performance

🟢 **[G-PER-PERF-001]** MVP
WCAG_Analyzer는 중간 크기 웹사이트(100개 미만 요소)에 대한 분석을 10초 이내에 **MUST** 완료한다

🟢 **[G-PER-PERF-002]** MVP
WCAG_Analyzer는 대형 웹사이트(1000개 미만 요소)에 대한 분석을 30초 이내에 **MUST** 완료한다

🔵 **[G-PER-PERF-003]** Core
WCAG_Analyzer는 이전 분석 결과를 캐시하여 동일 URL에 대한 후속 분석 속도를 **SHOULD** 향상시킨다

🟢 **[G-PER-PERF-004]** MVP
WHEN 분석이 30초를 초과하면,
WCAG_Analyzer는 사용자에게 진행 상황 업데이트를 **MUST** 제공한다

🔵 **[G-SFR-PDF-004]** Core
Export_Module은 PDF를 5초 이내에 **MUST** 생성한다

🔵 **[G-SFR-CSV-004]** Core
Export_Module은 CSV를 2초 이내에 **MUST** 생성한다

🟡 **[G-PER-AI-001]** Product
AI_Fix_Suggester는 10초 이내에 각 문제에 대한 제안을 **MUST** 생성한다

🔵 **[G-PER-HOOK-001]** Core
Pre_Commit_Hook은 5초 이내에 검사를 **MUST** 완료한다

🟡 **[G-PER-VP-001]** Product
WCAG_Analyzer는 다중 뷰포트 분석을 60초 이내에 **MUST** 완료한다

🟡 **[G-PER-TAURI-001]** Product
Tauri_Desktop_App은 100MB 이하의 설치 파일 크기를 **MUST** 유지한다

🟡 **[G-PER-TAURI-002]** Product
Tauri_Desktop_App은 애플리케이션 시작 시간이 3초 이내 **MUST** 이어야 한다

### 2.2 UI/UX

🟢 **[G-UIR-RESP-001]** MVP
WCAG_Analyzer는 320px 이상의 화면 너비에서 **MUST** 작동한다

🟢 **[G-UIR-RESP-002]** MVP
WCAG_Analyzer는 모바일, 태블릿, 데스크톱 장치에서 사용 가능한 인터페이스를 **MUST** 제공한다

🟢 **[G-UIR-RESP-003]** MVP
WHEN 화면 크기가 768px 미만이면,
WCAG_Analyzer는 모바일 최적화 레이아웃을 **MUST** 표시한다

🔵 **[G-UIR-RESP-004]** Core
WCAG_Analyzer는 터치 제스처와 마우스 입력을 모두 **MUST** 지원한다

🔵 **[G-UIR-DARK-001]** Core
WCAG_Analyzer는 라이트 모드와 다크 모드 테마를 **MUST** 제공한다

🔵 **[G-UIR-DARK-002]** Core
WHEN 사용자가 테마를 전환하면,
WCAG_Analyzer는 모든 UI 요소에 선택한 테마를 **MUST** 적용한다

🔵 **[G-UIR-DARK-003]** Core
WCAG_Analyzer는 사용자의 테마 선택을 로컬 스토리지에 **MUST** 저장한다

🔵 **[G-UIR-DARK-004]** Core
WCAG_Analyzer는 시스템 테마 설정을 감지하고 기본값으로 **SHOULD** 사용한다

🟢 **[G-UIR-KBD-001]** MVP
WCAG_Analyzer는 모든 대화형 요소에 키보드로 **MUST** 접근할 수 있어야 한다

🟢 **[G-UIR-KBD-002]** MVP
WCAG_Analyzer는 논리적인 탭 순서를 **MUST** 유지한다

🟢 **[G-UIR-KBD-003]** MVP
WHEN 요소가 포커스를 받으면,
WCAG_Analyzer는 명확한 시각적 포커스 표시기를 **MUST** 표시한다

🟢 **[G-UIR-KBD-004]** MVP
WCAG_Analyzer는 Enter 또는 Space 키로 버튼과 링크를 **MUST** 활성화할 수 있어야 한다

🟢 **[G-UIR-KBD-005]** MVP
WCAG_Analyzer는 Escape 키로 모달과 오버레이를 **MUST** 닫을 수 있어야 한다

🟢 **[G-UIR-PROG-001]** MVP
WHEN 분석이 시작되면,
WCAG_Analyzer는 진행 표시기를 **MUST** 표시한다

🟢 **[G-UIR-PROG-002]** MVP
WHILE 분석이 진행 중이면,
WCAG_Analyzer는 현재 평가 중인 Success_Criterion을 **MUST** 표시한다

🟢 **[G-UIR-PROG-003]** MVP
WCAG_Analyzer는 완료된 기준의 백분율을 **MUST** 표시한다

🟢 **[G-UIR-PROG-004]** MVP
WHEN 분석이 완료되면,
WCAG_Analyzer는 진행 표시기를 제거하고 결과를 **MUST** 표시한다

### 2.3 Error Handling

🟢 **[G-QUR-ERR-001]** MVP
IF 네트워크 오류가 발생하면,
THEN WCAG_Analyzer는 오류 원인과 해결 방법을 포함한 오류 메시지를 300자 이내로 **MUST** 표시한다

🟢 **[G-QUR-ERR-002]** MVP
IF 분석 중 오류가 발생하면,
THEN WCAG_Analyzer는 오류를 기록하고 부분 결과를 **MUST** 표시한다

🟢 **[G-QUR-ERR-003]** MVP
WCAG_Analyzer는 각 오류 메시지에 대해 다음 단계 또는 해결 방법을 **MUST** 제공한다

🟢 **[G-QUR-ERR-004]** MVP
WCAG_Analyzer는 사용자가 실패한 분석을 재시도할 수 있는 옵션을 **MUST** 제공한다

## 3. Security Requirements (G-SER)

### 3.1 Input Validation

🟢 **[G-SER-INPUT-001]** MVP
When 사용자가 URL을 입력하면, URL_Validator는 **SHALL** SSRF(Server-Side Request Forgery) 공격을 방지하기 위해 내부 IP 대역(10.x, 172.16-31.x, 192.168.x, localhost)을 차단해야 한다.

🟢 **[G-SER-INPUT-002]** MVP
When 사용자가 URL을 입력하면, URL_Validator는 **SHALL** JavaScript: 및 data: 프로토콜을 차단해야 한다.

🟢 **[G-SER-INPUT-003]** MVP
When Configuration_Manager가 설정 파일을 읽으면, 시스템은 **SHALL** 경로 탐색(path traversal) 공격을 방지하기 위해 입력을 검증해야 한다.

### 3.2 Data Protection

🔵 **[G-SER-DATA-001]** Core
When 시스템이 외부 URL을 가져오면, 시스템은 **SHALL** TLS 1.2 이상을 사용하여 통신해야 한다.

🟡 **[G-SER-DATA-002]** Product
When AI_Fix_Suggester가 코드를 외부 LLM API에 전송하면, 시스템은 **SHALL** 민감 데이터(API 키, 비밀번호, 토큰)를 마스킹한 후 전송해야 한다.

🟡 **[G-SER-DATA-003]** Product
When Tauri_Desktop_App이 프로젝트 파일을 저장하면, 시스템은 **SHALL** 파일 시스템 접근을 프로젝트 디렉토리로 제한해야 한다.

### 3.3 Dependency Security

🔵 **[G-SER-DEP-001]** Core
When 시스템이 빌드되면, 시스템은 **SHALL** npm audit으로 알려진 CVE가 있는 의존성을 검사해야 한다.

---

## 4. Test Requirements (G-TER)

### 4.1 GIVEN-WHEN-THEN Scenarios (필수)

#### Scenario 1: URL 입력 후 분석 실행

- **Requirement**: [G-SFR-URL-001], [G-SFR-URL-003], [G-SFR-EVAL-001]
- **GIVEN**: 사용자가 WCAG Inspector를 열었다
- **WHEN**: 유효한 URL(https://example.com)을 입력하고 분석 버튼을 클릭한다
- **THEN**: axe-core 엔진이 WCAG 평가를 수행하고 0~100 점수를 포함한 Analysis_Report가 표시된다

#### Scenario 2: 잘못된 URL 입력 시 오류 표시

- **Requirement**: [G-SFR-URL-002]
- **GIVEN**: 사용자가 URL 입력 필드에 포커스하고 있다
- **WHEN**: "not-a-url"을 입력하고 분석 버튼을 클릭한다
- **THEN**: "유효한 URL 형식이 아닙니다. https://로 시작하는 URL을 입력해주세요" 오류 메시지가 표시된다

#### Scenario 3: KWCAG 2.2 표준 선택 후 평가

- **Requirement**: [G-SFR-SEL-001], [G-SFR-EVAL-004], [G-SFR-EVAL-006]
- **GIVEN**: 사용자가 유효한 URL을 입력했다
- **WHEN**: 표준을 KWCAG 2.2로 선택하고 분석을 실행한다
- **THEN**: 33개 KWCAG 검사 항목 각각에 대한 준수 상태(통과/실패/해당없음)가 표시된다

#### Scenario 4: PDF 내보내기

- **Requirement**: [G-SFR-PDF-001], [G-SFR-PDF-002]
- **GIVEN**: 분석이 완료되어 Analysis_Report가 표시된 상태이다
- **WHEN**: PDF 내보내기 버튼을 클릭한다
- **THEN**: 전체 점수, 개별 기준 점수, 발견 사항, 권장사항을 포함한 PDF 파일이 5초 이내에 다운로드된다

#### Scenario 5: 네트워크 오류 시 재시도

- **Requirement**: [G-QUR-ERR-001], [G-QUR-ERR-004]
- **GIVEN**: 사용자가 유효한 URL을 입력했다
- **WHEN**: 네트워크 오류로 웹사이트를 가져오는 데 실패한다
- **THEN**: 오류 원인과 해결 방법이 포함된 메시지가 표시되고 "재시도" 버튼이 제공된다

#### Scenario 6: CI/CD 워크플로우 실패

- **Requirement**: [G-SFR-CI-004], [G-SFR-CI-006]
- **GIVEN**: GitHub Actions에서 접근성 검사 워크플로우가 실행 중이다
- **WHEN**: 접근성 점수가 설정된 임계값(예: 80점) 미만이다
- **THEN**: 워크플로우가 실패 상태로 표시되고 발견된 문제 목록이 출력된다

#### Scenario 7: Pre-commit Hook 차단

- **Requirement**: [G-SFR-HOOK-002], [G-SFR-HOOK-003]
- **GIVEN**: Pre-commit hook이 설치된 상태이다
- **WHEN**: 개발자가 alt 속성이 없는 img 태그가 포함된 HTML 파일을 커밋하려 한다
- **THEN**: 커밋이 차단되고 "img 요소에 alt 속성이 필요합니다 (WCAG 1.1.1)" 메시지가 표시된다

#### Scenario 8: 다중 뷰포트 분석

- **Requirement**: [G-SFR-VP-005], [G-SFR-VP-006]
- **GIVEN**: 사용자가 모바일(375px)과 데스크톱(1920px) 뷰포트를 선택했다
- **WHEN**: 분석을 실행한다
- **THEN**: 각 뷰포트별 분석 결과가 표시되고, 특정 뷰포트에서만 나타나는 문제가 구분되어 표시된다

### 4.2 Unit Tests

🟢 **[G-TER-UNIT-001]** MVP
When 함수가 구현되면, 시스템은 **SHALL** 해당 함수에 대한 단위 테스트를 포함해야 한다.

🟢 **[G-TER-UNIT-002]** MVP
When Score_Calculator가 구현되면, 시스템은 **SHALL** 경계값(0%, 50%, 100%) 테스트를 포함해야 한다.

### 4.3 Integration Tests

🔵 **[G-TER-INT-001]** Core
When axe-core 엔진이 통합되면, 시스템은 **SHALL** 실제 HTML 샘플에 대한 통합 테스트를 포함해야 한다.

🔵 **[G-TER-INT-002]** Core
When Export_Module이 구현되면, 시스템은 **SHALL** PDF/CSV 생성 통합 테스트를 포함해야 한다.

### 4.4 Coverage

🟢 **[G-TER-COV-001]** MVP
When 코드가 작성되면, 시스템은 **SHALL** 80% 이상의 테스트 커버리지를 유지해야 한다.

---

## 5. Constraints (G-COR)

### Technical Constraints

- Node.js 18+ 또는 Bun 1.x 런타임 필수
- axe-core는 클라이언트 사이드에서만 실행 가능 (브라우저 환경 필요)
- Tauri 빌드는 Rust 툴체인 필수
- LLM API(AI 수정 제안)는 외부 서비스 의존 (네트워크 필수)

### Business Constraints

- KWCAG 2.2 기준은 한국정보화진흥원(NIA) 공식 가이드라인에 따라야 함
- 오픈소스 라이선스 호환성 유지 (axe-core: MPL 2.0)

---

## 6. Assumptions

- 대상 웹사이트는 공개적으로 접근 가능한 URL이거나 로컬 HTML 파일이다
- axe-core 엔진은 WCAG 이슈의 약 57%를 자동 감지할 수 있다 (Deque Systems 공식 수치)
- 사용자는 WCAG/KWCAG 기본 개념을 이해하고 있다
- CI/CD 환경은 Node.js를 지원한다

---

## 7. Tier Summary

| Tier | Count | Description |
|------|-------|-------------|
| 🟢 MVP | ~45 | URL 입력, axe-core 분석, 점수, 보고서, 요소 식별, 권장사항, 반응형 UI, 키보드, 에러 처리 |
| 🔵 Core | ~50 | KWCAG, Pa11y, PDF/CSV, CI/CD, Pre-commit, 코드 스캔, 설정, 다크모드 |
| 🟡 Product | ~65 | AI 수정, 접근성 트리, 다중 뷰포트, 프로젝트 관리, 크롤링, Tauri 데스크톱 |
| 🔴 RFP | 0 | (향후 고려) |

**Total: ~175 requirements**

---

## Tier Classification

| Icon | Tier | RFC 2119 | Description |
|------|------|----------|-------------|
| 🟢 | MVP | SHALL | 필수 구현 |
| 🔵 | Core | SHALL | 핵심 기능 |
| 🟡 | Product | SHOULD | 권장 기능 |
| 🔴 | RFP | MAY | 선택 기능 |

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | 2026-02-25 | GIDO Axis | Initial draft |
