# {{spec_id}}: Acceptance Criteria

---
spec_id: "{{spec_id}}"
phase: "acceptance"
version: "1.0.0"
created_at: "{{date}}"
updated_at: "{{date}}"

# 자동화용 인수 조건 테이블
acceptance:
  - { id: AC-001, reqs: [G-SFR-001], test: test_xxx.rs, status: pending }
  - { id: AC-002, reqs: [G-SFR-002, G-SFR-003], test: test_yyy.rs, status: pending }

# 품질 게이트
quality_gates:
  code:
    test_coverage: 80
    lint_warnings: 0
    type_coverage: 100
    doc_coverage: 80
  performance:
    response_time_p95: 200ms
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
| 테스트 커버리지 | >= 80% | `cargo test --coverage` / `pytest --cov` |
| 린트 경고 | 0 | `cargo clippy` / `ruff check` |
| 타입 검사 | 100% | `mypy --strict` / TypeScript strict |
| 문서 커버리지 | >= 80% | docstring 검증 |

### 1.2 성능 기준

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| API 응답 시간 | < 200ms (p95) | 부하 테스트 |
| 메모리 사용량 | < 512MB | 프로파일링 |
| 시작 시간 | < 2초 | 타이머 측정 |

### 1.3 보안 기준

| 기준 | 검증 방법 |
|------|-----------|
| 입력 검증 | 테스트 케이스 |
| 민감 정보 노출 방지 | 로그 검사 |
| 권한 검증 | 접근 제어 테스트 |

---

## 2. Acceptance Test Scenarios (인수 테스트 시나리오)

### AC-001: [시나리오 제목]

**Requirement Reference**: G-SFR-001

```gherkin
Feature: [기능명]
  As a [역할]
  I want to [행동]
  So that [가치]

  Scenario: [시나리오명]
    Given [전제 조건]
    When [행동]
    Then [기대 결과]
    And [추가 검증]
```

---

### AC-002: [시나리오 제목]

**Requirement Reference**: G-SFR-002, G-SFR-003

```gherkin
Feature: [기능명]
  Scenario: [정상 케이스]
    Given [전제 조건]
    When [행동]
    Then [기대 결과]

  Scenario: [에러 케이스]
    Given [전제 조건]
    When [잘못된 행동]
    Then [에러 처리]
```

---

## 3. Definition of Done (완료 정의)

### 3.1 기능 완료 기준

- [ ] 모든 인수 테스트 시나리오 통과
- [ ] 단위 테스트 커버리지 80% 이상
- [ ] 통합 테스트 통과
- [ ] E2E 테스트 통과 (해당 시)

### 3.2 문서화 완료 기준

- [ ] API 레퍼런스 작성
- [ ] 사용자 가이드 작성 (해당 시)
- [ ] CHANGELOG 업데이트

### 3.3 품질 완료 기준

- [ ] 린트 경고 0개
- [ ] 타입 검사 통과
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
cargo test --lib
# 또는
pytest tests/unit/ -v --cov

# 통합 테스트
cargo test --test integration
# 또는
pytest tests/integration/ -v

# E2E 테스트
cargo test --test e2e
```

### 4.2 수동 검증

| 검증 항목 | 방법 | 담당 |
|----------|------|------|
| UI 검증 | 브라우저 테스트 | QA |
| 성능 검증 | 부하 테스트 | Performance |
| 보안 검증 | 취약점 스캔 | Security |

---

## 5. Traceability Matrix (추적 매트릭스)

| AC ID | Requirement ID | Test File | Status |
|-------|----------------|-----------|--------|
| AC-001 | G-SFR-001 | test_xxx.rs | Pending |
| AC-002 | G-SFR-002, G-SFR-003 | test_yyy.rs | Pending |
