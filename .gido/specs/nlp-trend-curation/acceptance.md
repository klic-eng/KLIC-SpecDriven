# nlp-trend-curation: Acceptance Criteria

---
spec_id: "nlp-trend-curation"
phase: "acceptance"
version: "1.0.0"
created_at: "2026-02-10"
updated_at: "2026-02-10"

# 자동화용 인수 조건 테이블
acceptance:
  - id: AC-001, reqs: [G-SFR-DATA-001], test: tests/crawler_test.py, status: pending
  - id: AC-002, reqs: [G-SFR-FILTER-001], test: tests/filter_test.py, status: pending
  - id: AC-003, reqs: [G-SFR-NLP-001], test: tests/sentiment_test.py, status: pending
  - id: AC-004, reqs: [G-SFR-SCORE-001], test: tests/scoring_test.py, status: pending
  - id: AC-005, reqs: [G-SFR-UI-001], test: tests/ranking_page_test.tsx, status: pending
  - id: AC-006, reqs: [G-BIR-API-001], test: tests/api_test.py, status: pending
  - id: AC-007, reqs: [G-SNR-PERF-001], test: tests/performance_test.py, status: pending
  - id: AC-008, reqs: [G-SNR-SEC-001], test: tests/security_test.py, status: pending

# 품질 게이트
quality_gates:
  code:
    test_coverage: 80
    lint_warnings: 0
    type_coverage: 100
    doc_coverage: 80
  performance:
    response_time_p95: 2000ms
    memory_limit: 1GB
    startup_time: 5s
  security:
    input_validation: true
    sensitive_data_protection: true
    https_only: true

# 완료 정의
definition_of_done:
  functional:
    - all_acceptance_tests_pass
    - unit_test_coverage_80
    - integration_tests_pass
  documentation:
    - api_reference
    - readme_updated
  quality:
    - lint_zero_warnings
    - type_check_pass
    - code_review_done
---

## 1. Quality Gate Criteria (품질 게이트 기준)

### 1.1 코드 품질

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| 테스트 커버리지 | >= 80% | `pytest --cov=src` |
| 린트 경고 | 0 | `ruff check src/` |
| 타입 검사 | 100% | `mypy --strict src/` |
| 문서 커버리지 | >= 80% | docstring 검증 |

### 1.2 성능 기준

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| API 응답 시간 | < 2000ms (p95) | `locust --host=http://localhost:8000` |
| 크롤링 속도 | 전체 갱신 < 10분 | 크롤러 로그 확인 |
| 감성 분석 | < 100ms/리뷰 | 벤치마크 테스트 |
| 메모리 사용량 | < 1GB | `memory_profiler` |

### 1.3 보안 기준

| 기준 | 검증 방법 |
|------|-----------|
| 입력 검증 | 모든 API endpoint 테스트 |
| SQL Injection 방지 | parameterized query 확인 |
| HTTPS 전송 | TLS 1.3 확인 |
| 시크릿 노출 방지 | 로그 스캔 |

---

## 2. Acceptance Test Scenarios (인수 테스트 시나리오)

### AC-001: 리뷰 데이터 수집

**Requirement Reference**: G-SFR-DATA-001

```gherkin
Feature: Review Data Collection
  As a crawler service
  I want to collect reviews from ToyMaster.kr
  So that trend analysis can be performed

  Scenario: 성공적인 크롤링
    Given 시스템이 초기화되면
    When ToyMaster.kr 상품 페이지에서 크롤링을 실행하면
    Then 리뷰 데이터가 수집된다
    And 리뷰 ID, 작성자, 내용, 작성일이 저장된다

  Scenario: 크롤링 실패 시 재시도
    Given 크롤링이 실패하면
    When 재시도 정책이 실행되면
    Then 최대 3회 재시도를 수행한다
    And 실패 로그가 기록된다
```

---

### AC-002: 광고 필터링

**Requirement Reference**: G-SFR-FILTER-001, G-SFR-FILTER-002

```gherkin
Feature: Ad Filtering
  As a filter service
  I want to detect sponsored and verified purchase keywords
  So that trust score can be calculated

  Scenario: 협찬 키워드 탐지
    Given 리뷰에 "#제공받아" 태그가 포함되어 있으면
    When 필터 서비스가 실행되면
    Then "광고성" 태그가 부착된다
    And 신뢰도 점수가 -100점이다

  Scenario: 실구매 키워드 탐지
    Given 리뷰에 "#내돈내산" 태그가 포함되어 있으면
    When 필터 서비스가 실행되면
    Then "신뢰" 태그가 부착된다
    And 신뢰도 점수가 +50점이다
```

---

### AC-003: 감성 분석

**Requirement Reference**: G-SFR-NLP-001, G-SFR-NLP-002

```gherkin
Feature: Sentiment Analysis
  As an NLP service
  I want to analyze review sentiment
  So that favorability score can be calculated

  Scenario: 긍정적 리뷰 분석
    Given 리뷰 텍스트가 "정말 좋아요! 강력 추천합니다."이고
    When 감성 분석이 실행되면
    Then 감성 점수가 +0.8 이상이다
    And 호감도가 90점 이상이다

  Scenario: 부정적 리뷰 분석
    Given 리뷰 텍스트가 "너무 별로예요. 비추합니다."이고
    When 감성 분석이 실행되면
    Then 감성 점수가 -0.5 이하이다
    And 호감도가 25점 이하이다
```

---

### AC-004: 트렌드 스코어 계산

**Requirement Reference**: G-SFR-SCORE-001, G-SFR-SCORE-002

```gherkin
Feature: Trend Scoring
  As a scoring service
  I want to calculate trend scores and generate ranking
  So that users can see trending products

  Scenario: 트렌드 스코어 계산
    Given 상품별 리뷰가 집계되고
    When 트렌드 스코어가 계산되면
    Then 스코어가 0~100 범위이다
    And (신뢰도 × 0.4) + (호감도 × 0.4) + (언급량 × 0.2) 공식을 따른다

  Scenario: 실시간 랭킹 생성
    Given 트렌드 스코어가 계산되고
    When 랭킹이 생성되면
    Then 상위 100개 상품이 스코어 내림차순으로 정렬된다
    And JSON 형식으로 제공된다
```

---

### AC-005: 얼리 시그널 탐지

**Requirement Reference**: G-SFR-SCORE-003

```gherkin
Feature: Early Signal Detection
  As a trend analyzer
  I want to detect rapidly rising products
  So that users can discover trends early

  Scenario: 급상승 상품 탐지
    Given 상품의 스코어가 1시간 내에 20점 이상 상승하고
    When 얼리 시그널 검사가 실행되면
    Then 상품에 "Early Signal" 배지가 표시된다
    And 🔥 아이콘으로 강조된다
```

---

### AC-006: 랭킹 페이지 표시

**Requirement Reference**: G-SFR-UI-001, G-SFR-UI-002

```gherkin
Feature: Ranking Page Display
  As a user
  I want to see real-time trend ranking
  So that I can discover popular products

  Scenario: 랭킹 페이지 접근
    Given 사용자가 랭킹 페이지에 접근하면
    When 페이지가 로드되면
    Then 상품명, 트렌드 스코어, 순위가 표시된다
    And 이미지, 가격, 구매 링크가 제공된다

  Scenario: 성별/연령 필터
    Given 사용자가 "여성/2030" 필터를 선택하고
    When 필터가 적용되면
    Then 해당 그룹의 맞춤 랭킹이 표시된다
```

---

### AC-007: 제휴 링크 연결

**Requirement Reference**: G-SFR-UI-003, G-SFR-REV-001

```gherkin
Feature: Affiliate Link Connection
  As a user
  I want to click product and go to purchase page
  So that I can buy the product

  Scenario: 제휴 링크 클릭
    Given 사용자가 상품을 클릭하고
    When 클릭 이벤트가 발생하면
    Then 쿠팡 파트너스 제휴 링크로 연결된다
    And 새 탭에서 열린다
    And 클릭 로그가 기록된다
```

---

### AC-008: API 엔드포인트

**Requirement Reference**: G-BIR-API-001, G-BIR-API-002, G-BIR-API-003

```gherkin
Feature: REST API
  As a client
  I want to query ranking data via API
  So that I can display ranking on frontend

  Scenario: 랭킹 조회
    Given 클라이언트가 GET /api/ranking을 요청하고
    When API가 응답하면
    Then 상태 코드 200과 JSON 데이터가 반환된다
    And ranking 배열이 포함된다

  Scenario: 필터 조회
    Given 클라이언트가 GET /api/filters를 요청하고
    When API가 응답하면
    Then genders와 ages 배열이 반환된다
```

---

## 3. Definition of Done (완료 정의)

### 3.1 기능 완료 기준

- [ ] 모든 인수 테스트 시나리오 통과 (AC-001 ~ AC-008)
- [ ] 단위 테스트 커버리지 80% 이상
- [ ] 통합 테스트 통과
- [ ] E2E 테스트 통과 (핵심 사용자 flow)

### 3.2 문서화 완료 기준

- [ ] API 레퍼런스 작성 (Swagger/OpenAPI)
- [ ] README 작성 (설치, 실행, 개발 가이드)
- [ ] CHANGELOG 업데이트

### 3.3 품질 완료 기준

- [ ] 린트 경고 0개 (ruff check)
- [ ] 타입 검사 통과 (mypy --strict)
- [ ] 보안 검토 통과 (bandit, semgrep)
- [ ] 코드 리뷰 완료 (1인 이상 승인)

### 3.4 배포 완료 기준

- [ ] Docker 이미지 빌드 가능
- [ ] 스테이징 환경 테스트 통과
- [ ] 성능 기준 충족 (p95 < 2000ms)
- [ ] 롤백 계획 수립

---

## 4. Verification Methods (검증 방법)

### 4.1 자동화 테스트

```bash
# 단위 테스트
pytest tests/unit/ -v --cov=src --cov-report=html

# 통합 테스트
pytest tests/integration/ -v

# E2E 테스트
pytest tests/e2e/ -v --driver Chrome

# 성능 테스트
locust -f tests/performance/locustfile.py --host=http://localhost:8000

# 보안 스캔
bandit -r src/
semgrep --config=auto src/
```

### 4.2 수동 검증

| 검증 항목 | 방법 | 담당 |
|----------|------|------|
| UI 검증 | Chrome DevTools, 모바일/태블릿 테스트 | QA |
| 크롤링 동작 | ToyMaster.kr 실제 크롤링 로그 확인 | Backend |
| 감성 분석 정확도 | 샘플 리뷰 100개 수용 테스트 | Data Scientist |
| 성능 검증 | Locust 부하 테스트 (100 concurrent users) | Performance |
| 보안 검증 | OWASP ZAP 취약점 스캔 | Security |

---

## 5. Traceability Matrix (추적 매트릭스)

| AC ID | Requirement ID | Test File | Status |
|-------|----------------|-----------|--------|
| AC-001 | G-SFR-DATA-001, G-SFR-DATA-002 | tests/crawler_test.py | ⏸️ Pending |
| AC-002 | G-SFR-FILTER-001, G-SFR-FILTER-002, G-SFR-FILTER-003 | tests/filter_test.py | ⏸️ Pending |
| AC-003 | G-SFR-NLP-001, G-SFR-NLP-002 | tests/sentiment_test.py | ⏸️ Pending |
| AC-004 | G-SFR-SCORE-001, G-SFR-SCORE-002 | tests/scoring_test.py | ⏸️ Pending |
| AC-005 | G-SFR-SCORE-003, G-UIR-002 | tests/early_signal_test.py | ⏸️ Pending |
| AC-006 | G-SFR-UI-001, G-SFR-UI-002 | tests/ranking_page_test.tsx | ⏸️ Pending |
| AC-007 | G-SFR-UI-003, G-SFR-REV-001 | tests/affiliate_test.py | ⏸️ Pending |
| AC-008 | G-BIR-API-001, G-BIR-API-002, G-BIR-API-003 | tests/api_test.py | ⏸️ Pending |
| AC-009 | G-SNR-PERF-001, G-SNR-PERF-002, G-SNR-PERF-003 | tests/performance_test.py | ⏸️ Pending |
| AC-010 | G-SNR-SEC-001, G-SNR-SEC-002, G-SNR-SEC-003 | tests/security_test.py | ⏸️ Pending |

---

## 6. TDD Acceptance Criteria (TDD 인수 조건)

### 6.1 RED-GREEN-REFACTOR 사이클

```mermaid
graph LR
    A[RED<br/>실패하는 테스트] --> B[GREEN<br/>최소 구현]
    B --> C[REFACTOR<br/>리팩터링]
    C --> A
```

### 6.2 TDD 체크리스트

#### RED Phase (테스트 작성)
- [ ] 요구사항 ID (G-SFR-XXX)를 테스트 파일명에 포함
- [ ] 인수 조건 (AC-XXX)를 테스트 설명에 명시
- [ ] GIVEN-WHEN-THEN 구조 사용
- [ ] 실패하는 것을 확인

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

🟢 **[AC-PERF-001]** API 응답 시간
- [ ] GET /api/ranking: p95 < 2000ms
- [ ] 캐시 hit 시: p95 < 100ms

🟢 **[AC-PERF-002]** 크롤링 성능
- [ ] 전체 데이터 갱신: < 10분

🟢 **[AC-PERF-003]** 감성 분석 성능
- [ ] 리뷰당 처리 시간: < 100ms

### 7.2 보안 인수 조건

🟢 **[AC-SEC-001]** Rate Limiting
- [ ] 100 req/min 제한 적용

🟢 **[AC-SEC-002]** HTTPS 전송
- [ ] TLS 1.3 적용

🟢 **[AC-SEC-003]** 입력 검증
- [ ] 모든 API endpoint에서 입력 검증

### 7.3 호환성 인수 조건

🔵 **[AC-COMPAT-001]** 브라우저 호환성
- [ ] Chrome 최신 2버전
- [ ] Safari 최신 2버전
- [ ] 모바일 브라우저 (iOS Safari, Chrome Mobile)

---

## 8. Edge Cases & Error Scenarios (엣지 케이스 및 에러 시나리오)

### 8.1 엣지 케이스

| 시나리오 | 테스트 방법 | 기대 결과 |
|----------|-------------|-----------|
| 빈 리뷰 내용 | 빈 문자열 전달 | 필터링 또는 기본값 처리 |
| 최대 길이 리뷰 | 10000자 이상 입력 | 적절히 처리 또는 제한 |
| 특수 문자만 리뷰 | 이모지만 포함 | 정규화 후 분석 |
| 동시 크롤링 요청 | 10개 상품 동시 크롤링 | 순차 처리 또는 병렬 처리 |

### 8.2 에러 시나리오

| 에러 타입 | HTTP 상태 | 에러 메시지 |
|-----------|-----------|-------------|
| 잘못된 필터 | 400 | `{ "error": "invalid_filter", "message": "Invalid gender or age filter" }` |
| 상품 없음 | 404 | `{ "error": "product_not_found", "message": "Product not found" }` |
| Rate Limit 초과 | 429 | `{ "error": "rate_limit_exceeded", "message": "Too many requests" }` |
| 서버 에러 | 500 | `{ "error": "internal_error", "message": "Internal server error" }` |

---

## 9. Sign-off Criteria (승인 기준)

### 9.1 승인자 및 역할

| 역할 | 이름 | 승인 조건 | 상태 |
|------|------|-----------|------|
| Product Owner | TBD | 모든 MVP AC 통과 | ⏸️ |
| Tech Lead | TBD | 모든 품질 게이트 통과 | ⏸️ |
| Security Reviewer | TBD | 보안 AC 통과 | ⏸️ |
| QA Lead | TBD | 모든 테스트 통과 | ⏸️ |

---

## 10. 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-02-10 | 초안 작성 | GIDO Spec Writer |
