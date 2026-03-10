# wcag-inspector: Acceptance Criteria

---
spec_id: "wcag-inspector"
phase: "acceptance"
version: "1.0.0"
created_at: "2026-02-25"
updated_at: "2026-02-25"

# 자동화용 인수 조건 테이블
acceptance:
  - { id: AC-001, reqs: [G-SFR-URL-001, G-SFR-URL-003, G-SFR-EVAL-001], test: tests/validators/url-validator.test.ts, status: pending }
  - { id: AC-002, reqs: [G-SFR-URL-002], test: tests/validators/url-validator.test.ts, status: pending }
  - { id: AC-003, reqs: [G-SFR-SEL-001, G-SFR-EVAL-004, G-SFR-EVAL-006], test: tests/engines/kwcag.test.ts, status: pending }
  - { id: AC-004, reqs: [G-SFR-PDF-001, G-SFR-PDF-002], test: tests/exports/pdf.test.ts, status: pending }
  - { id: AC-005, reqs: [G-QUR-ERR-001, G-QUR-ERR-004], test: tests/ui/error-handling.test.ts, status: pending }
  - { id: AC-006, reqs: [G-SFR-CI-004, G-SFR-CI-006], test: tests/ci/github-actions.test.ts, status: pending }
  - { id: AC-007, reqs: [G-SFR-HOOK-002, G-SFR-HOOK-003], test: tests/hooks/pre-commit.test.ts, status: pending }
  - { id: AC-008, reqs: [G-SFR-VP-005, G-SFR-VP-006], test: tests/viewport/multi-viewport.test.ts, status: pending }
  - { id: AC-009, reqs: [G-SFR-SCORE-001, G-SFR-SCORE-002, G-SFR-SCORE-004], test: tests/scoring/calculator.test.ts, status: pending }
  - { id: AC-010, reqs: [G-SER-INPUT-001, G-SER-INPUT-002], test: tests/validators/security.test.ts, status: pending }

# 품질 게이트
quality_gates:
  code:
    test_coverage: 80
    lint_warnings: 0
    type_coverage: 100
    doc_coverage: 80
  performance:
    response_time_p95: 10s
    memory_limit: 512MB
    startup_time: 2s
  security:
    input_validation: true
    sensitive_data_protection: true

# 완료 정의
definition_of_done:
  functional:
    - all_acceptance_tests_pass
    - unit_test_coverage_80
    - integration_tests_pass
  documentation:
    - api_reference
    - changelog_updated
  quality:
    - lint_zero_warnings
    - type_check_pass
    - code_review_done
---

## 1. Quality Gate Criteria (품질 게이트 기준)

### 1.1 코드 품질

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| 테스트 커버리지 | >= 80% | `npx vitest --coverage` |
| 린트 경고 | 0 | `npx eslint src/` |
| 타입 검사 | 100% | `npx tsc --noEmit --strict` |
| 문서 커버리지 | >= 80% | JSDoc/TSDoc 검증 |

### 1.2 성능 기준

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| 중간 페이지 분석 | < 10초 (100 요소) | Benchmark test |
| 대형 페이지 분석 | < 30초 (1000 요소) | Benchmark test |
| PDF 생성 | < 5초 | Timer measurement |
| CSV 생성 | < 2초 | Timer measurement |
| Pre-commit 검사 | < 5초 | Timer measurement |
| Tauri 시작 시간 | < 3초 | Timer measurement |

### 1.3 보안 기준

| 기준 | 검증 방법 |
|------|-----------|
| SSRF 방지 | 내부 IP 차단 테스트 |
| 프로토콜 제한 | javascript:/data: 차단 테스트 |
| 경로 탐색 방지 | Path traversal 테스트 |
| 민감 정보 보호 | AI API 전송 데이터 마스킹 확인 |
| 의존성 보안 | `npm audit` 결과 확인 |

---

## 2. Acceptance Test Scenarios (인수 테스트 시나리오)

### AC-001: URL 입력 후 분석 실행

**Requirement Reference**: G-SFR-URL-001, G-SFR-URL-003, G-SFR-EVAL-001

```gherkin
Feature: URL Analysis
  As a web developer
  I want to analyze a website's accessibility
  So that I can identify and fix accessibility issues

  Scenario: Valid URL analysis with axe-core
    Given 사용자가 WCAG Inspector를 열었다
    When 유효한 URL(https://example.com)을 입력하고 분석 버튼을 클릭한다
    Then axe-core 엔진이 WCAG 평가를 수행하고
    And 0~100 점수를 포함한 Analysis_Report가 표시된다
    And 분석 타임스탬프와 URL이 보고서에 포함된다
```

---

### AC-002: 잘못된 URL 입력 시 오류 표시

**Requirement Reference**: G-SFR-URL-002

```gherkin
Feature: URL Validation
  Scenario: Invalid URL error message
    Given 사용자가 URL 입력 필드에 포커스하고 있다
    When "not-a-url"을 입력하고 분석 버튼을 클릭한다
    Then "유효한 URL 형식이 아닙니다. https://로 시작하는 URL을 입력해주세요" 오류 메시지가 표시된다
```

---

### AC-003: KWCAG 2.2 표준 선택 후 평가

**Requirement Reference**: G-SFR-SEL-001, G-SFR-EVAL-004, G-SFR-EVAL-006

```gherkin
Feature: KWCAG Evaluation
  Scenario: KWCAG 2.2 standard analysis
    Given 사용자가 유효한 URL을 입력했다
    When 표준을 KWCAG 2.2로 선택하고 분석을 실행한다
    Then 33개 KWCAG 검사 항목 각각에 대한 준수 상태가 표시된다
    And 각 항목은 통과/실패/해당없음 중 하나의 상태를 가진다
```

---

### AC-004: PDF 내보내기

**Requirement Reference**: G-SFR-PDF-001, G-SFR-PDF-002, G-SFR-PDF-003

```gherkin
Feature: PDF Export
  Scenario: Export analysis report as PDF
    Given 분석이 완료되어 Analysis_Report가 표시된 상태이다
    When PDF 내보내기 버튼을 클릭한다
    Then 전체 점수, 개별 기준 점수, 발견 사항, 권장사항을 포함한 PDF 파일이 다운로드된다
    And PDF 파일 이름에 분석 날짜와 URL이 포함된다
    And PDF 생성 시간이 5초를 넘지 않는다
```

---

### AC-005: 네트워크 오류 시 재시도

**Requirement Reference**: G-QUR-ERR-001, G-QUR-ERR-004

```gherkin
Feature: Error Recovery
  Scenario: Network error with retry option
    Given 사용자가 유효한 URL을 입력했다
    When 네트워크 오류로 웹사이트를 가져오는 데 실패한다
    Then 오류 원인과 해결 방법이 포함된 300자 이내 메시지가 표시된다
    And "재시도" 버튼이 제공된다
```

---

### AC-006: CI/CD 워크플로우 실패

**Requirement Reference**: G-SFR-CI-004, G-SFR-CI-006

```gherkin
Feature: CI/CD Integration
  Scenario: Workflow fails when below threshold
    Given GitHub Actions에서 접근성 검사 워크플로우가 실행 중이다
    When 접근성 점수가 설정된 임계값(예: 80점) 미만이다
    Then 워크플로우가 실패 상태로 표시된다
    And 발견된 문제 목록이 출력된다
```

---

### AC-007: Pre-commit Hook 차단

**Requirement Reference**: G-SFR-HOOK-002, G-SFR-HOOK-003, G-SFR-HOOK-004

```gherkin
Feature: Pre-commit Hook
  Scenario: Commit blocked for accessibility violations
    Given Pre-commit hook이 설치된 상태이다
    When 개발자가 alt 속성이 없는 img 태그가 포함된 HTML 파일을 커밋하려 한다
    Then 커밋이 차단된다
    And "img 요소에 alt 속성이 필요합니다 (WCAG 1.1.1)" 메시지가 표시된다

  Scenario: Skip hook with flag
    Given Pre-commit hook이 설치된 상태이다
    When 개발자가 --no-accessibility-check 옵션으로 커밋한다
    Then 접근성 검사를 건너뛰고 커밋이 완료된다
```

---

### AC-008: 다중 뷰포트 분석

**Requirement Reference**: G-SFR-VP-005, G-SFR-VP-006, G-SFR-VP-009

```gherkin
Feature: Multi-Viewport Analysis
  Scenario: Analyze across multiple viewports
    Given 사용자가 모바일(375px)과 데스크톱(1920px) 뷰포트를 선택했다
    When 분석을 실행한다
    Then 각 뷰포트별 분석 결과가 표시된다
    And 특정 뷰포트에서만 나타나는 문제가 구분되어 표시된다
    And 모든 뷰포트에서 공통으로 나타나는 문제가 별도로 표시된다
```

---

### AC-009: 점수 계산 정확성

**Requirement Reference**: G-SFR-SCORE-001, G-SFR-SCORE-002, G-SFR-SCORE-004

```gherkin
Feature: Score Calculation
  Scenario: Calculate overall accessibility score
    Given 27개 Success_Criterion 중 20개가 통과했다
    When Score_Calculator가 점수를 계산한다
    Then 전체 점수는 74(20/27 * 100)로 표시된다
    And 각 개별 Success_Criterion의 점수가 표시된다

  Scenario: Perfect score
    Given 모든 적용 가능한 Success_Criterion이 통과했다
    When Score_Calculator가 점수를 계산한다
    Then 전체 점수는 100으로 표시된다

  Scenario: Zero score
    Given 모든 적용 가능한 Success_Criterion이 실패했다
    When Score_Calculator가 점수를 계산한다
    Then 전체 점수는 0으로 표시된다
```

---

### AC-010: SSRF 방지

**Requirement Reference**: G-SER-INPUT-001, G-SER-INPUT-002

```gherkin
Feature: SSRF Prevention
  Scenario: Block internal IP addresses
    Given 사용자가 URL 입력 필드에 포커스하고 있다
    When "http://192.168.1.1"을 입력하고 분석 버튼을 클릭한다
    Then "내부 네트워크 URL은 분석할 수 없습니다" 오류 메시지가 표시된다

  Scenario: Block dangerous protocols
    Given 사용자가 URL 입력 필드에 포커스하고 있다
    When "javascript:alert(1)"을 입력하고 분석 버튼을 클릭한다
    Then "허용되지 않는 프로토콜입니다. http 또는 https만 사용 가능합니다" 오류 메시지가 표시된다
```

---

## 3. Definition of Done (완료 정의)

### 3.1 기능 완료 기준

- [ ] 모든 인수 테스트 시나리오(AC-001~AC-010) 통과
- [ ] 단위 테스트 커버리지 80% 이상
- [ ] 통합 테스트 통과
- [ ] E2E 테스트 통과 (Playwright)

### 3.2 문서화 완료 기준

- [ ] API 레퍼런스 작성
- [ ] 사용자 가이드 작성
- [ ] CHANGELOG 업데이트

### 3.3 품질 완료 기준

- [ ] 린트 경고 0개 (ESLint)
- [ ] 타입 검사 통과 (TypeScript strict)
- [ ] 보안 검토 통과
- [ ] 코드 리뷰 완료

### 3.4 배포 완료 기준

- [ ] 스테이징 환경 테스트 통과
- [ ] 성능 기준 충족
- [ ] 롤백 계획 수립

---

## 4. Verification Methods (검증 방법)

### 4.1 자동화 테스트

```bash
# 단위 테스트
npx vitest run --coverage

# 통합 테스트
npx vitest run tests/integration/

# E2E 테스트
npx playwright test

# 린트
npx eslint src/ --max-warnings 0

# 타입 검사
npx tsc --noEmit --strict
```

### 4.2 수동 검증

| 검증 항목 | 방법 | 담당 |
|----------|------|------|
| UI/UX 검증 | 브라우저 테스트 (Chrome, Firefox, Safari) | QA |
| 성능 검증 | Lighthouse + 수동 타이머 | Developer |
| 보안 검증 | SSRF/XSS 수동 테스트 + npm audit | Security |
| 접근성 검증 | 키보드 탐색 + 스크린리더 | QA |

---

## 5. Traceability Matrix (추적 매트릭스)

| AC ID | Requirement ID | Test File | Status |
|-------|----------------|-----------|--------|
| AC-001 | G-SFR-URL-001, G-SFR-URL-003, G-SFR-EVAL-001 | tests/validators/url-validator.test.ts | ⏸️ Pending |
| AC-002 | G-SFR-URL-002 | tests/validators/url-validator.test.ts | ⏸️ Pending |
| AC-003 | G-SFR-SEL-001, G-SFR-EVAL-004, G-SFR-EVAL-006 | tests/engines/kwcag.test.ts | ⏸️ Pending |
| AC-004 | G-SFR-PDF-001, G-SFR-PDF-002, G-SFR-PDF-003 | tests/exports/pdf.test.ts | ⏸️ Pending |
| AC-005 | G-QUR-ERR-001, G-QUR-ERR-004 | tests/ui/error-handling.test.ts | ⏸️ Pending |
| AC-006 | G-SFR-CI-004, G-SFR-CI-006 | tests/ci/github-actions.test.ts | ⏸️ Pending |
| AC-007 | G-SFR-HOOK-002, G-SFR-HOOK-003, G-SFR-HOOK-004 | tests/hooks/pre-commit.test.ts | ⏸️ Pending |
| AC-008 | G-SFR-VP-005, G-SFR-VP-006, G-SFR-VP-009 | tests/viewport/multi-viewport.test.ts | ⏸️ Pending |
| AC-009 | G-SFR-SCORE-001, G-SFR-SCORE-002, G-SFR-SCORE-004 | tests/scoring/calculator.test.ts | ⏸️ Pending |
| AC-010 | G-SER-INPUT-001, G-SER-INPUT-002 | tests/validators/security.test.ts | ⏸️ Pending |

---

## 6. TDD Acceptance Criteria (TDD 인수 조건)

### 6.1 RED-GREEN-REFACTOR 사이클

각 인수 조건은 TDD 사이클을 통해 검증된다:

```mermaid
graph LR
    A[RED<br/>실패하는 테스트] --> B[GREEN<br/>최소 구현]
    B --> C[REFACTOR<br/>리팩터링]
    C --> A
```

### 6.2 테스트 작성 순서

1. **요구사항 분석**: `requirements.md`에서 G-SFR-XXX 확인
2. **인수 조건 정의**: AC-XXX에 기대 결과 명시
3. **테스트 작성**: 실패하는 테스트 작성 (RED)
4. **코드 구현**: 테스트 통과하는 최소한 구현 (GREEN)
5. **리팩터링**: 코드 개선 (REFACTOR)
6. **인수 조건 확인**: AC-XXX 통과 확인

### 6.3 TDD 체크리스트

#### RED Phase (테스트 작성)
- [ ] 요구사항 ID (G-SFR-XXX)를 테스트 파일명에 포함
- [ ] 인수 조건 (AC-XXX)를 테스트 설명에 명시
- [ ] GIVEN-WHEN-THEN 구조 사용
- [ ] 실패하는 것을 확인 (테스트 실행 → 실패)

#### GREEN Phase (최소 구현)
- [ ] 테스트를 통과하는 최소한 코드만 작성
- [ ] 과도한 구현 피하기
- [ ] 모든 테스트가 통과하는 것을 확인

#### REFACTOR Phase (리팩터링)
- [ ] 코드 중복 제거
- [ ] 의미 있는 이름 사용
- [ ] 함수/메서드 분리
- [ ] 테스트가 여전히 통과하는 것을 확인

---

## 7. Non-Functional Acceptance (비기능 인수 조건)

### 7.1 성능 인수 조건

🟢 **[AC-PERF-001]** 분석 성능 기준 충족
- [ ] 중간 페이지(100 요소) 분석: < 10초
- [ ] 대형 페이지(1000 요소) 분석: < 30초
- [ ] PDF 생성: < 5초
- [ ] CSV 생성: < 2초
- [ ] Pre-commit 검사: < 5초

**검증 방법**:
```bash
# 벤치마크 테스트
npx vitest bench tests/benchmark/
```

### 7.2 보안 인수 조건

🟢 **[AC-SEC-001]** 보안 기준 충족
- [ ] SSRF 방지: 내부 IP(10.x, 172.16-31.x, 192.168.x, localhost) 차단
- [ ] 프로토콜 제한: javascript:/data: 차단
- [ ] 경로 탐색 방지: 설정 파일 경로 검증
- [ ] 민감 정보 마스킹: AI API 전송 데이터

**검증 방법**:
```bash
# 의존성 보안 스캔
npm audit

# 보안 테스트
npx vitest run tests/validators/security.test.ts
```

### 7.3 접근성 인수 조건

🟢 **[AC-A11Y-001]** 자체 접근성 준수 (WCAG 2.1 AA)
- [ ] 색상 대비율: 4.5:1 이상
- [ ] 키보드 네비게이션: 모든 대화형 요소
- [ ] 스크린 리더: ARIA 라벨
- [ ] 포커스 표시: 명확한 시각적 표시
- [ ] 논리적 탭 순서

**검증 방법**:
- axe-core로 자체 UI 검사
- 수동 키보드 탐색 테스트

### 7.4 호환성 인수 조건

🔵 **[AC-COMPAT-001]** 브라우저 호환성
- [ ] Chrome 최신 2버전
- [ ] Firefox 최신 2버전
- [ ] Safari 최신 2버전
- [ ] Edge 최신 2버전

---

## 8. Edge Cases & Error Scenarios (엣지 케이스 및 에러 시나리오)

### 8.1 엣지 케이스

| 시나리오 | 테스트 방법 | 기대 결과 |
|----------|-------------|-----------|
| 빈 URL 입력 | 빈 문자열 전달 | "URL을 입력해주세요" 오류 |
| 매우 긴 URL (2048+) | 최대 길이 URL | 적절한 길이 제한 오류 |
| 빈 HTML 페이지 | `<html></html>` 분석 | 0점 + "분석할 콘텐츠 없음" 메시지 |
| 대형 페이지 (10000+ 요소) | 복잡한 HTML | 타임아웃 + 진행 상황 표시 |
| 비 HTML 응답 | JSON/이미지 URL | "HTML 콘텐츠가 아닙니다" 오류 |
| 인코딩 문제 (EUC-KR) | 한국어 페이지 | 정상 파싱 |
| 리다이렉트 체인 (3+) | 다중 리다이렉트 URL | 최종 URL 분석 |

### 8.2 에러 시나리오

| 에러 타입 | 응답 | 사용자 메시지 |
|-----------|------|---------------|
| 잘못된 URL | 400 | "유효한 URL 형식이 아닙니다" |
| DNS 실패 | Network Error | "웹사이트를 찾을 수 없습니다" |
| 연결 타임아웃 | Timeout | "서버 응답 시간이 초과되었습니다" |
| HTTP 403 | Forbidden | "해당 페이지에 접근할 수 없습니다" |
| HTTP 404 | Not Found | "페이지를 찾을 수 없습니다" |
| HTTP 500 | Server Error | "서버 오류가 발생했습니다" |
| HTML 파싱 실패 | Parse Error | "HTML 파싱에 실패했습니다. 부분 결과를 표시합니다" |
| axe-core 실행 실패 | Engine Error | "접근성 엔진 실행에 실패했습니다" |
| LLM API 실패 | API Error | "AI 제안을 생성할 수 없습니다. 기본 권장사항을 표시합니다" |

---

## 9. Regression Testing (회귀 테스트)

### 9.1 회귀 테스트 목록

| 기능 | 테스트 케이스 | 우선순위 |
|------|-------------|----------|
| URL 분석 | 유효한 URL → 분석 완료 | High |
| 점수 계산 | 0/50/100점 경계값 | High |
| PDF 내보내기 | 보고서 → PDF 변환 | High |
| 에러 처리 | 네트워크 오류 → 재시도 | High |
| 키보드 네비게이션 | Tab 순서 유지 | Medium |
| 다크 모드 | 테마 전환 → 모든 요소 적용 | Medium |

### 9.2 스모크 테스트

```gherkin
Feature: Smoke Tests
  Scenario: 기본 URL 분석 기능 확인
    Given 시스템이 정상적으로 시작되면
    When https://example.com을 분석한다
    Then 0~100 사이의 점수가 표시된다

  Scenario: 기본 UI 로드 확인
    Given 시스템이 정상적으로 시작되면
    When 메인 페이지를 로드한다
    Then URL 입력 필드, 분석 버튼, 표준 선택이 표시된다
```

---

## 10. User Acceptance Testing (사용자 인수 테스트)

### 10.1 UAT 시나리오

1. **시나리오 A: 웹 개발자의 페이지 접근성 점검**
   - **Given**: 개발자가 접근성 문제를 해결하고 싶다
   - **When**: 자신의 웹사이트 URL을 입력하고 분석한다
   - **Then**: 문제가 있는 요소, CSS 선택자, 수정 권장사항을 확인하고 코드를 수정한다

2. **시나리오 B: QA 담당자의 프로젝트 접근성 보고서 생성**
   - **Given**: QA가 프로젝트 전체 접근성 현황을 파악하고 싶다
   - **When**: 여러 URL을 프로젝트에 추가하고 일괄 분석 후 PDF를 내보낸다
   - **Then**: 각 페이지의 점수, 전체 준수율, 주요 문제가 포함된 보고서를 받는다

3. **시나리오 C: DevOps의 CI 접근성 게이트 설정**
   - **Given**: DevOps가 접근성 기준 미달 코드를 차단하고 싶다
   - **When**: GitHub Actions에 접근성 검사 워크플로우를 추가하고 임계값을 80으로 설정한다
   - **Then**: 80점 미만인 PR은 자동으로 차단된다

### 10.2 UAT 체크리스트

| 항목 | 확인 내용 | 통과 |
|------|-----------|------|
| UI/UX | URL 입력부터 결과 확인까지 직관적인가? | ☐ |
| 기능 | 요구사항대로 분석, 점수, 보고서가 생성되는가? | ☐ |
| 성능 | 10초 이내에 분석이 완료되는가? | ☐ |
| 안정성 | 잘못된 입력에도 에러 없이 동작하는가? | ☐ |
| 접근성 | WCAG Inspector 자체가 접근성 기준을 충족하는가? | ☐ |

---

## 11. Sign-off Criteria (승인 기준)

### 11.1 승인자 및 역할

| 역할 | 이름 | 승인 조건 | 상태 |
|------|------|-----------|------|
| Product Owner | TBD | 모든 MVP AC 통과 | ⏸️ |
| Tech Lead | TBD | 모든 품질 게이트 통과 | ⏸️ |
| Security Reviewer | TBD | AC-SEC-001 통과 | ⏸️ |
| QA Lead | TBD | 모든 UAT 시나리오 통과 | ⏸️ |

### 11.2 승인 프로세스

1. **개발 완료**: 개발자가 "완료" 상태로 변경
2. **자체 검토**: 개발자가 체크리스트 확인
3. **PR 생성**: Pull Request 생성 및 리뷰 요청
4. **코드 리뷰**: Tech Lead가 코드 리뷰
5. **QA 테스트**: QA가 인수 테스트 수행
6. **보안 검토**: Security Reviewer가 보안 검토
7. **최종 승인**: Product Owner가 최종 승인

---

## 12. 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-02-25 | 초안 작성 | GIDO Axis |

---

## 13. 검토 및 승인

| 항목 | 검토자 | 날짜 | 상태 |
|------|--------|------|------|
| 인수 조건 검토 | TBD | - | ⏸️ 예정 |
| 테스트 전략 검토 | TBD | - | ⏸️ 예정 |
| 최종 승인 | TBD | - | ⏸️ 예정 |
