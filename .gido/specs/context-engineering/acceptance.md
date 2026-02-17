---
id: context-engineering-acceptance
title: "context-engineering 인수 조건"
version: "1.0.0"
type: acceptance
status: draft
created: 2026-02-15
updated: 2026-02-15
spec_id: context-engineering
depends: [context-engineering]
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  format: gherkin
tags: [acceptance, testing, context-engineering]
---

---
id: "{{스펙_아이디}}-acceptance"
title: "{{스펙_아이디}} 인수 조건"
version: "1.0.0"
type: acceptance
status: draft
created: "2026-02-15"
updated: "2026-02-15"
spec_id: "{{스펙_아이디}}"
depends: ["{{스펙_아이디}}"]
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  format: gherkin

context_files:
  required:
    - path: "./CLAUDE.md"
      when: "always"
      purpose: "프로젝트 구조, 빌드 명령어, 코딩 규칙"
    - path: "./AGENTS.md"
      when: "if_exists"
      purpose: "에이전트별 역할과 협업 규칙"
  recommended:
    - path: "./.gido/specs/{{스펙_아이디}}/requirements.md"
      when: "before_implementation"
      purpose: "요구사항 확인"

ai_instructions: |
  1. 테스트 작성: 요구사항 ID(G-SFR-XXX)에 해당하는 인수 조건 작성
  2. Gherkin 형식: Given-When-Then 구조 사용
  3. TDD 준수: 실패하는 테스트 먼저 작성
  4. 커버리지: 모든 요구사항에 대한 인수 조건 포함

tags: [acceptance, testing, "{{스펙_아이디}}"]
---

# {{스펙_아이디}}: 인수 조건

---
spec_id: "{{스펙_아이디}}"
phase: "인수"
version: "1.0.0"
created_at: "2026-02-15"
updated_at: "2026-02-15"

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

## 1. 품질 게이트 기준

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

## 2. 인수 테스트 시나리오

### AC-001: [시나리오 제목]

**요구사항 참조**: G-SFR-001

```gherkin
기능: [기능명]
  [역할]로서
  [행동]을 원한다
  [가치]를 위해서

  시나리오: [시나리오명]
    전제 [전제 조건]
    일 때 [행동]
    그러면 [기대 결과]
    그리고 [추가 검증]
```

---

### AC-002: [시나리오 제목]

**요구사항 참조**: G-SFR-002, G-SFR-003

```gherkin
기능: [기능명]
  시나리오: [정상 케이스]
    전제 [전제 조건]
    일 때 [행동]
    그러면 [기대 결과]

  시나리오: [에러 케이스]
    전제 [전제 조건]
    일 때 [잘못된 행동]
    그러면 [에러 처리]
```

---

## 3. 완료 정의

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

## 4. 검증 방법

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

## 5. 추적 매트릭스

| AC ID | 요구사항 ID | 테스트 파일 | 상태 |
|-------|-------------|-------------|------|
| AC-001 | G-SFR-001 | tests/{{스펙_아이디}}/service_test.rs | ⏸️ 대기 중 |
| AC-002 | G-SFR-002, G-SFR-003 | tests/{{스펙_아이디}}/config_test.rs | ⏸️ 대기 중 |

---

## 6. TDD 인수 조건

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

#### RED 단계 (테스트 작성)
- [ ] 요구사항 ID (G-SFR-XXX)를 테스트 파일명에 포함
- [ ] 인수 조건 (AC-XXX)를 테스트 설명에 명시
- [ ] GIVEN-WHEN-THEN 구조 사용
- [ ] 실패하는 것을 확인 (테스트 실행 → 실패)

#### GREEN 단계 (최소 구현)
- [ ] 테스트를 통과하는 최소한 코드만 작성
- [ ] 과도한 구현 피하기
- [ ] 모든 테스트가 통과하는 것을 확인

#### REFACTOR 단계 (리팩터링)
- [ ] 코드 중복 제거
- [ ] 의미 있는 이름 사용
- [ ] 함수/메서드 분리
- [ ] 테스트가 여전히 통과하는 것을 확인

---

## 7. 비기능 인수 조건

### 7.1 성능 인수 조건

🟢 **[AC-PERF-001]** 성능 기준 충족
- [ ] API 응답 시간: p95 < 200ms
- [ ] 페이지 로드: < 2초
- [ ] 메모리 사용: < 512MB
- [ ] 시작 시간: < 2초

**검증 방법**:
```bash
# 부하 테스트
cargo bench --bench perf_benchmark

# 프로파일링
cargo flamegraph --bin {{스펙_아이디}}
```

### 7.2 보안 인수 조건

🟢 **[AC-SEC-001]** 보안 기준 충족
- [ ] 입력 검증: 모든 사용자 입력
- [ ] SQL Injection 방지
- [ ] XSS 방지
- [ ] CSRF 토큰 검증

**검증 방법**:
```bash
# 보안 스캔
cargo audit
# 또는
cargo install cargo-audit && cargo audit
```

### 7.3 접근성 인수 조건

🔵 **[AC-A11Y-001]** WCAG 2.1 AA 준수
- [ ] 색상 대비율: 4.5:1 이상
- [ ] 키보드 네비게이션: 모든 기능
- [ ] 스크린 리더: ARIA 라벨
- [ ] 포커스 표시: 명확한 시각적 표시

**검증 방법**:
- WAVE/WARC 자동화 도구
- 수동 키보드 탐색

### 7.4 호환성 인수 조건

🔵 **[AC-COMPAT-001]** 브라우저 호환성
- [ ] Chrome 최신 2버전
- [ ] Firefox 최신 2버전
- [ ] Safari 최신 2버전
- [ ] Edge 최신 2버전

---

## 8. 엣지 케이스 및 에러 시나리오

### 8.1 엣지 케이스

| 시나리오 | 테스트 방법 | 기대 결과 |
|----------|-------------|-----------|
| 빈 입력 | 빈 문자열 전달 | 적절한 에러 메시지 |
| 최대 입력 | 최대 길이 입력 | 정상 처리 또는 제한 |
| 특수 문자 | SQL Injection 시도 | 거부 및 로그 기록 |
| 동시 요청 | 100개 동시 요청 | 모두 처리 또는 큐잉 |

### 8.2 에러 시나리오

| 에러 타입 | HTTP 상태 | 에러 메시지 |
|-----------|-----------|-------------|
| 잘못된 입력 | 400 | `{ "error": "invalid_input", "message": "..." }` |
| 인증 실패 | 401 | `{ "error": "unauthorized", "message": "..." }` |
| 권한 없음 | 403 | `{ "error": "forbidden", "message": "..." }` |
| 리소스 없음 | 404 | `{ "error": "not_found", "message": "..." }` |
| 서버 에러 | 500 | `{ "error": "internal_error", "message": "..." }` |

---

## 9. 회귀 테스트

### 9.1 회귀 테스트 목록

기존 기능이 새로운 변경으로 인해 망가지지 않았는지 확인:

| 기능 | 테스트 케이스 | 우선순위 |
|------|-------------|----------|
| [핵심 기능 1] | 정상 입력 → 정상 출력 | 높음 |
| [핵심 기능 2] | 정상 입력 → 정상 출력 | 높음 |
| [에러 처리] | 잘못된 입력 → 에러 메시지 | 보통 |

### 9.2 스모크 테스트

```gherkin
기능: 스모크 테스트
  시나리오: 기본 기능 확인
    전제 시스템이 정상적으로 시작되면
    일 때 핵심 API를 호출하면
    그러면 정상적인 응답을 받는다
```

---

## 10. 사용자 인수 테스트

### 10.1 UAT 시나리오

실제 사용자 환경에서의 테스트 시나리오:

1. **시나리오 A: [주요 사용자 작업]**
   - **전제**: 사용자가 로그인되어 있고
   - **일 때**: [기능]을 사용하면
   - **그러면**: [기대 결과]를 확인한다

2. **시나리오 B: [복잡한 사용자 작업]**
   - **전제**: [사전 조건]
   - **일 때**: [여러 단계의 작업]을 수행하면
   - **그러면**: [최종 결과]를 얻는다

### 10.2 UAT 체크리스트

사용자 관점에서의 확인 항목:

| 항목 | 확인 내용 | 통과 |
|------|-----------|------|
| UI/UX | 사용하기 쉬운가? | ☐ |
| 기능 | 요구사항대로 동작하는가? | ☐ |
| 성능 | 충분히 빠른가? | ☐ |
| 안정성 | 에러 없이 동작하는가? | ☐ |

---

## 11. 승인 기준

### 11.1 승인자 및 역할

| 역할 | 이름 | 승인 조건 | 상태 |
|------|------|-----------|------|
| 제품 책임자 | TBD | 모든 P0 AC 통과 | ⏸️ |
| 기술 리드 | TBD | 모든 품질 게이트 통과 | ⏸️ |
| 보안 검토자 | TBD | 보안 AC 통과 | ⏸️ |
| QA 리드 | TBD | 모든 테스트 통과 | ⏸️ |

### 11.2 승인 프로세스

1. **개발 완료**: 개발자가 "완료" 상태로 변경
2. **자체 검토**: 개발자가 체크리스트 확인
3. **PR 생성**: Pull Request 생성 및 리뷰 요청
4. **코드 리뷰**: 기술 리드가 코드 리뷰
5. **QA 테스트**: QA가 인수 테스트 수행
6. **보안 검토**: 보안 검토자가 보안 검토
7. **최종 승인**: 제품 책임자가 최종 승인

---

## 12. 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-02-15 | 초안 작성 | {{작성자}} |

---

## 13. 검토 및 승인

| 항목 | 검토자 | 날짜 | 상태 |
|------|--------|------|------|
| 인수 조건 검토 | [이름] | [날짜] | ⏸️ 예정 |
| 테스트 전략 검토 | [이름] | [날짜] | ⏸️ 예정 |
| 최종 승인 | [이름] | [날짜] | ⏸️ 예정 |
---

## 초기 요구사항별 인수 시나리오

### AC-001 - context-engineering 기능 구현

**요구사항 ID**: CONT-001

```gherkin
Given 사용자가 시스템에 접근한 상태에서
When context-engineering 기능 구현을(를) 수행하면
Then 요청이 성공적으로 처리되어야 한다
And 결과가 올바르게 반환되어야 한다
```

---

## 검증 요약

| 요구사항 | 인수 조건 | 테스트 상태 | 비고 |
|----------|----------|------------|------|
| CONT-001 | AC-001 | 대기 | - |

> 추가 시나리오는 [context-engineering/acceptance.md]에서 계속 작성하세요.
