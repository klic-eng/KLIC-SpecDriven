# TRUST 5 품질 프레임워크

> **Tested, Readable, Unified, Secured, Trackable**

## 개요

TRUST 5는 AI 기반 개발에서 코드 품질을 보장하기 위한 5가지 핵심 원칙입니다.

## 5가지 원칙

### 1. Tested (테스트됨)

| 항목 | 설명 |
|------|------|
| **목표** | 100% 테스트 커버리지 (AI 개발 기준) |
| **TDD** | RED → GREEN → REFACTOR 사이클 준수 |
| **품질 > 수량** | 의미 있는 테스트가 커버리지 수치보다 중요 |

```yaml
test_quality:
  specification_based: true      # 명세 기반 테스트
  meaningful_assertions: true    # 의미 있는 assertions
  avoid_implementation_coupling: true  # 구현 결합 방지
```

### 2. Readable (가독성)

| 항목 | 설명 |
|------|------|
| **네이밍** | 의도를 명확히 드러내는 이름 |
| **구조** | 함수당 단일 책임, 파일당 800줄 이하 |
| **문서화** | 복잡한 로직에만 주석 (코드가 문서) |

### 3. Unified (통일성)

| 항목 | 설명 |
|------|------|
| **코드 스타일** | 프로젝트 전체 일관된 규칙 |
| **패턴** | 동일 문제에 동일 해결책 |
| **구조** | 예측 가능한 디렉토리/파일 구조 |

### 4. Secured (보안)

| 항목 | 설명 |
|------|------|
| **시크릿** | 하드코딩 금지, 환경변수 사용 |
| **입력 검증** | 모든 외부 입력 검증 필수 |
| **의존성** | 취약점 스캔, 정기 업데이트 |

**CRITICAL 규칙 (위반 시 차단):**
- SEC_001: 하드코딩된 시크릿 금지

### 5. Trackable (추적 가능)

| 항목 | 설명 |
|------|------|
| **버전 관리** | 의미 있는 커밋 메시지 |
| **변경 이력** | 스펙 ↔ 코드 연결 |
| **로깅** | 적절한 로그 레벨 사용 |

---

## DDD 사이클 (Domain-Driven Development)

TRUST 5와 함께 사용되는 개발 방법론입니다.

### ANALYZE → PRESERVE → IMPROVE

```
1. ANALYZE (분석)
   - 기존 코드 동작 이해
   - 테스트 커버리지 확인
   - 의존성 매핑

2. PRESERVE (보존)
   - 기존 테스트 통과 유지
   - Characterization 테스트 추가
   - Behavior snapshot 생성

3. IMPROVE (개선)
   - 점진적 리팩토링
   - 한 번에 작은 변경
   - 매 변경 후 테스트 실행
```

### DDD 설정

```yaml
ddd_settings:
  require_existing_tests: true      # 리팩토링 전 테스트 필수
  characterization_tests: true      # 미커버 코드에 특성 테스트
  behavior_snapshots: true          # 복잡한 출력에 스냅샷
  max_transformation_size: small    # 변경 단위: small|medium|large
```

---

## 적용 체크리스트

### 코드 작성 시

- [ ] 테스트 먼저 작성 (TDD)
- [ ] 의미 있는 변수/함수 이름
- [ ] 단일 책임 원칙 준수
- [ ] 하드코딩된 시크릿 없음
- [ ] 외부 입력 검증 완료

### 코드 리뷰 시

- [ ] 테스트 커버리지 확인
- [ ] 코드 스타일 일관성
- [ ] 보안 취약점 점검
- [ ] 변경 이력 추적 가능

### PR 생성 시

- [ ] 관련 스펙 문서 연결
- [ ] 의미 있는 커밋 메시지
- [ ] CI 파이프라인 통과
- [ ] 리뷰어 지정

---

## 관련 명령어

| 명령어 | 설명 |
|--------|------|
| `/gido:trust` | TRUST 5 검증 실행 |
| `/gido:review` | 2단계 코드 리뷰 |
| `/gido:validate` | 스펙 검증 |

---

**Version:** 1.0.0
**Source:** MoAI-ADK TRUST 5 Framework
