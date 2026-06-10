# klic-migration: Acceptance Criteria

---
spec_id: "klic-migration"
phase: "acceptance"
version: "1.0.0"
created_at: "2026-04-05"
updated_at: "2026-04-05"

# 자동화용 인수 조건 테이블
acceptance:
  - { id: AC-001, reqs: [G-SFR-EXT-001], test: tests/extractor_test.rs, status: pending }
  - { id: AC-002, reqs: [G-SFR-TRF-001], test: tests/transformer_test.rs, status: pending }
  - { id: AC-003, reqs: [G-SFR-LOD-001], test: tests/loader_test.rs, status: pending }
  - { id: AC-004, reqs: [G-SFR-ZDT-001], test: tests/zero_downtime_test.rs, status: pending }
  - { id: AC-005, reqs: [G-SFR-VAL-001], test: tests/validation_test.rs, status: pending }
  - { id: AC-006, reqs: [G-SFR-VAL-002], test: tests/rollback_test.rs, status: pending }

# 품질 게이트
quality_gates:
  code:
    test_coverage: 80
    lint_warnings: 0
    type_coverage: 100
    doc_coverage: 80
  performance:
    throughput_rows_per_sec: 10000
    throughput_mb_per_sec: 100
    response_time_impact: 10
    memory_limit: 2048MB
  security:
    tls_version: "1.2+"
    sensitive_data_masking: true
    input_validation: true

# 완료 정의
definition_of_done:
  functional:
    - all_acceptance_tests_pass
    - unit_test_coverage_80
    - integration_tests_pass
    - e2e_migration_test_pass
  documentation:
    - cli_reference
    - migration_guide
    - changelog_updated
  quality:
    - lint_zero_warnings
    - type_check_pass
    - code_review_done
    - security_audit_pass
---

## 1. Quality Gate Criteria (품질 게이트 기준)

### 1.1 코드 품질

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| 테스트 커버리지 | >= 80% | `cargo test --coverage` |
| 린트 경고 | 0 | `cargo clippy -- -D warnings` |
| 타입 검사 | 100% | `cargo check` |
| 문서 커버리지 | >= 80% | docstring 검증 |

### 1.2 성능 기준

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| 처리량 (행) | >= 10,000행/초 | 벤치마크 테스트 |
| 처리량 (파일) | >= 100MB/초 | 대용량 파일 테스트 |
| 서비스 영향 | < 10% 응답시간 증가 | 부하 테스트 |
| 메모리 사용량 | < 2GB | 프로파일링 |

### 1.3 보안 기준

| 기준 | 검증 방법 |
|------|-----------|
| TLS 버전 | >= 1.2 |
| 민감 정보 마스킹 | 로그 검사 |
| 입력 검증 | 테스트 케이스 |
| 권한 검증 | 접근 제어 테스트 |

---

## 2. Acceptance Test Scenarios (인수 테스트 시나리오)

### AC-001: 데이터 추출

**Requirement Reference**: G-SFR-EXT-001, G-SFR-EXT-002

```gherkin
Feature: 데이터 추출
  As a 마이그레이션 관리자
  I want to 다양한 소스에서 데이터를 추출하고 싶다
  So that 타겟 시스템으로 이관할 수 있다

  Scenario: PostgreSQL에서 데이터 추출
    Given PostgreSQL 소스 DB가 연결되어 있고
    And users 테이블에 10,000행의 데이터가 있으며
    When 마이그레이션을 실행하면
    Then 10,000행이 모두 추출되어야 한다
    And 청크 단위로 처리되어야 한다 (기본 1000행)

  Scenario: Oracle에서 데이터 추출
    Given Oracle 소스 DB가 연결되어 있고
    When 마이그레이션을 실행하면
    Then 데이터가 정상적으로 추출되어야 한다

  Scenario: CSV 파일에서 데이터 추출
    Given CSV 파일이 존재하고
    When 파일을 읽으면
    Then 모든 행이 파싱되어야 한다
```

---

### AC-002: 데이터 변환

**Requirement Reference**: G-SFR-TRF-001, G-SFR-TRF-002

```gherkin
Feature: 데이터 변환
  As a 마이그레이션 관리자
  I want to 데이터를 타겟 스키마에 맞게 변환하고 싶다
  So that 타겟 시스템에 적재할 수 있다

  Scenario: 기본 타입 변환
    Given 소스와 타겟의 타입 매핑이 정의되어 있고
    When 데이터를 변환하면
    Then 모든 필드가 올바른 타입으로 변환되어야 한다

  Scenario: 필드명 매핑
    Given source.user_name -> target.userName 매핑이 있고
    When 데이터를 변환하면
    Then 필드명이 올바르게 매핑되어야 한다

  Scenario: 사용자 정의 변환 스크립트 (Core)
    Given JavaScript 변환 스크립트가 정의되어 있고
    When 데이터를 변환하면
    Then 스크립트가 실행되어야 한다
    And 변환 결과가 올바르게 반환되어야 한다
```

---

### AC-003: 데이터 적재

**Requirement Reference**: G-SFR-LOD-001, G-SFR-LOD-002

```gherkin
Feature: 데이터 적재
  As a 마이그레이션 관리자
  I want to 변환된 데이터를 타겟에 적재하고 싶다
  So that 마이그레이션이 완료된다

  Scenario: PostgreSQL에 데이터 적재
    Given 변환된 데이터가 준비되어 있고
    And PostgreSQL 타겟 DB가 연결되어 있으며
    When 데이터를 적재하면
    Then 모든 행이 삽입되어야 한다
    And 트랜잭션이 커밋되어야 한다

  Scenario: 부분 실패 재시도 (Core)
    Given 10,000행 중 5행이 실패하고
    When 재시도하면
    Then 실패한 5행만 재시도되어야 한다
    And 실패 로그가 저장되어야 한다
```

---

### AC-004: 무중단 마이그레이션

**Requirement Reference**: G-SFR-ZDT-001, G-SFR-ZDT-002

```gherkin
Feature: 무중단 마이그레이션
  As a 서비스 운영자
  I want to 마이그레이션 중에도 서비스가 정상 동작하기를 원한다
  So that 사용자에게 서비스 중단이 없다

  Scenario: 마이그레이션 중 서비스 정상 동작
    Given 원본 서비스가 운영 중이고
    When 마이그레이션이 진행되면
    Then 서비스 응답 시간이 10% 이상 증가하지 않아야 한다
    And 모든 서비스 요청이 정상 처리되어야 한다

  Scenario: CDC 동기화 (Core)
    Given 마이그레이션이 진행 중이고
    When 원본 데이터가 변경되면
    Then 변경분이 타겟에 동기화되어야 한다
```

---

### AC-005: 정합성 검증

**Requirement Reference**: G-SFR-VAL-001

```gherkin
Feature: 정합성 검증
  As a 마이그레이션 관리자
  I want to 이관된 데이터의 정합성을 검증하고 싶다
  So to 데이터 무결성을 보장한다

  Scenario: 행 수 검증
    Given 마이그레이션이 완료되고
    When 검증을 실행하면
    Then 소스와 타겟의 행 수가 일치해야 한다

  Scenario: 체크섬 검증
    Given 마이그레이션이 완료되고
    When 체크섬 검증을 실행하면
    Then 소스와 타겟의 체크섬이 일치해야 한다

  Scenario: 샘플링 수동 검증
    Given 자동 검증이 완료되고
    When 샘플 데이터를 비교하면
    Then 모든 샘플이 일치해야 한다
```

---

### AC-006: 롤백

**Requirement Reference**: G-SFR-VAL-002

```gherkin
Feature: 롤백
  As a 마이그레이션 관리자
  I want to 정합성 검증 실패 시 롤백할 수 있기를 원한다
  So to 데이터 무결성을 복구한다

  Scenario: 자동 롤백
    Given 정합성 검증이 실패하고
    When 롤백을 실행하면
    Then 타겟 데이터가 롤백 전 상태로 복원되어야 한다
    And 롤백 로그가 저장되어야 한다

  Scenario: 수동 롤백
    Given 사용자가 롤백을 요청하고
    When 롤백 명령을 실행하면
    Then 지정된 시점으로 복원되어야 한다
```

---

## 3. Definition of Done (완료 정의)

### 3.1 기능 완료 기준

- [ ] 모든 인수 테스트 시나리오 통과
- [ ] 단위 테스트 커버리지 80% 이상
- [ ] 통합 테스트 통과
- [ ] E2E 마이그레이션 테스트 통과

### 3.2 문서화 완료 기준

- [ ] CLI 레퍼런스 작성
- [ ] 마이그레이션 가이드 작성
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

# 통합 테스트
cargo test --test integration

# E2E 테스트
cargo test --test e2e

# 커버리지
cargo test --coverage

# 린트
cargo clippy -- -D warnings

# 보안 스캔
cargo audit
```

### 4.2 수동 검증

| 검증 항목 | 방법 | 담당 |
|----------|------|------|
| CLI 사용성 | 직접 실행 테스트 | QA |
| 대용량 처리 | 1TB+ 파일 테스트 | Performance |
| 무중단 검증 | 서비스 모니터링 | DevOps |
| 보안 검증 | 취약점 스캔 | Security |

---

## 5. Traceability Matrix (추적 매트릭스)

| AC ID | Requirement ID | Test File | Status |
|-------|----------------|-----------|--------|
| AC-001 | G-SFR-EXT-001, G-SFR-EXT-002 | tests/extractor_test.rs | ⏸️ Pending |
| AC-002 | G-SFR-TRF-001, G-SFR-TRF-002 | tests/transformer_test.rs | ⏸️ Pending |
| AC-003 | G-SFR-LOD-001, G-SFR-LOD-002 | tests/loader_test.rs | ⏸️ Pending |
| AC-004 | G-SFR-ZDT-001, G-SFR-ZDT-002 | tests/zero_downtime_test.rs | ⏸️ Pending |
| AC-005 | G-SFR-VAL-001 | tests/validation_test.rs | ⏸️ Pending |
| AC-006 | G-SFR-VAL-002 | tests/rollback_test.rs | ⏸️ Pending |
| AC-PERF-001 | G-PER-THR-001, G-PER-THR-002 | benches/throughput_bench.rs | ⏸️ Pending |
| AC-SEC-001 | G-SER-KLICMIG-ENC-001, G-SER-KLICMIG-ENC-002 | tests/security_test.rs | ⏸️ Pending |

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

🟢 **[AC-PERF-001]** 성능 기준 충족
- [ ] 처리량: >= 10,000행/초
- [ ] 파일 처리: >= 100MB/초
- [ ] 서비스 영향: < 10% 응답시간 증가
- [ ] 메모리 사용: < 2GB

**검증 방법**:
```bash
# 벤치마크 테스트
cargo bench --bench throughput

# 프로파일링
cargo flamegraph --bin klic-migrate
```

### 7.2 보안 인수 조건

🟢 **[AC-SEC-001]** 보안 기준 충족
- [ ] TLS 1.2+ 암호화
- [ ] 민감 정보 마스킹
- [ ] SQL Injection 방지
- [ ] 입력 검증

**검증 방법**:
```bash
# 보안 스캔
cargo audit

# 의존성 취약점 검사
cargo deny check
```

---

## 8. Edge Cases & Error Scenarios (엣지 케이스 및 에러 시나리오)

### 8.1 엣지 케이스

| 시나리오 | 테스트 방법 | 기대 결과 |
|----------|-------------|-----------|
| 빈 테이블 | 0행 테이블 마이그레이션 | 성공 (0행) |
| NULL 값 | NULL 포함 데이터 | NULL 유지 |
| 유니코드 | 한글, 이모지 포함 | 정상 처리 |
| 대용량 행 | 1KB+ 단일 행 | 정상 처리 |
| 동시 마이그레이션 | 여러 테이블 병렬 | 모두 완료 |

### 8.2 에러 시나리오

| 에러 타입 | 상황 | 기대 동작 |
|-----------|------|-----------|
| 연결 실패 | 소스 DB 연결 불가 | 에러 로그 + 재시도 |
| 권한 없음 | 읽기 권한 없음 | 명확한 에러 메시지 |
| 디스크 부족 | 체크포인트 저장 실패 | 공간 확보 안내 |
| 타임아웃 | 대용량 쿼리 | 청크 분할 |

---

## 9. Sign-off Criteria (승인 기준)

### 9.1 승인자 및 역할

| 역할 | 이름 | 승인 조건 | 상태 |
|------|------|-----------|------|
| Product Owner | TBD | 모든 P0 AC 통과 | ⏸️ |
| Tech Lead | TBD | 모든 품질 게이트 통과 | ⏸️ |
| Security Reviewer | TBD | 보안 AC 통과 | ⏸️ |
| QA Lead | TBD | 모든 테스트 통과 | ⏸️ |

### 9.2 승인 프로세스

1. **개발 완료**: 개발자가 "완료" 상태로 변경
2. **자체 검토**: 개발자가 체크리스트 확인
3. **PR 생성**: Pull Request 생성 및 리뷰 요청
4. **코드 리뷰**: Tech Lead가 코드 리뷰
5. **QA 테스트**: QA가 인수 테스트 수행
6. **보안 검토**: Security Reviewer가 보안 검토
7. **최종 승인**: Product Owner가 최종 승인

---

## 10. 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-04-05 | 초안 작성 | |

---

## 11. 검토 및 승인

| 항목 | 검토자 | 날짜 | 상태 |
|------|--------|------|------|
| 인수 조건 검토 | | | ⏸️ 예정 |
| 테스트 전략 검토 | | | ⏸️ 예정 |
| 최종 승인 | | | ⏸️ 예정 |
