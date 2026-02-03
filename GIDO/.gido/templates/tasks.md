# {{spec_id}}: Implementation Plan & Tasks

---
spec_id: "{{spec_id}}"
phase: "tasks"
version: "1.0.0"
created_at: "{{date}}"
updated_at: "{{date}}"

# 자동화용 마일스톤 테이블
milestones:
  - { id: M1, name: Foundation, type: primary, status: pending }
  - { id: M2, name: "Core Features", type: primary, status: pending, depends_on: [M1] }
  - { id: M3, name: Integration, type: secondary, status: pending, depends_on: [M2] }
  - { id: M4, name: Polish, type: optional, status: pending, depends_on: [M3] }

# 자동화용 작업 테이블
tasks:
  - { id: TASK-001, milestone: M1, reqs: [G-SFR-001], ac: [AC-001], status: pending }
  - { id: TASK-002, milestone: M1, reqs: [G-SFR-002], ac: [AC-001], status: pending, depends_on: [TASK-001] }
  - { id: TASK-010, milestone: M2, reqs: [G-SFR-010], ac: [AC-002], status: pending, depends_on: [TASK-002] }
  - { id: TASK-011, milestone: M2, reqs: [G-SFR-011], ac: [AC-002], status: pending, depends_on: [TASK-010] }
  - { id: TASK-020, milestone: M3, reqs: [G-INR-001], ac: [AC-003], status: pending, depends_on: [TASK-011] }

# 의존성
dependencies:
  specs: []  # 의존하는 다른 SPEC ID
  external: []  # 외부 의존성

# 리스크
risks:
  - { id: RISK-001, impact: high, probability: medium, mitigation: "[완화 전략]" }
---

## 1. Implementation Overview (구현 개요)

### 1.1 목표

[SPEC의 핵심 목표 1-2문장]

### 1.2 핵심 가치

- **[가치 1]**: [설명]
- **[가치 2]**: [설명]
- **[가치 3]**: [설명]

---

## 2. Dependency Tree (의존성 트리)

### 2.1 SPEC 의존성

```mermaid
graph TD
    SPEC[{{spec_id}}]

    %% 외부 의존성 (있는 경우)
    %% DEP1[DEP-SPEC-001] --> SPEC

    classDef current fill:#4ade80,stroke:#166534
    class SPEC current
```

### 2.2 마일스톤 의존성

```mermaid
graph LR
    M1[M1: Foundation]
    M2[M2: Core Features]
    M3[M3: Integration]
    M4[M4: Polish]

    M1 --> M2
    M2 --> M3
    M3 --> M4

    classDef primary fill:#4ade80,stroke:#166534
    classDef secondary fill:#fbbf24,stroke:#b45309
    classDef optional fill:#94a3b8,stroke:#475569
    class M1,M2 primary
    class M3 secondary
    class M4 optional
```

### 2.3 태스크 의존성

```mermaid
graph TD
    T1[TASK-001]
    T2[TASK-002]
    T10[TASK-010]
    T11[TASK-011]
    T20[TASK-020]

    T1 --> T2
    T2 --> T10
    T10 --> T11
    T11 --> T20

    classDef m1 fill:#4ade80
    classDef m2 fill:#60a5fa
    classDef m3 fill:#fbbf24
    class T1,T2 m1
    class T10,T11 m2
    class T20 m3
```

---

## 3. Milestones (마일스톤)

### Milestone 1: Foundation (필수)

**목표**: 기본 구조 및 핵심 인프라 구축

**구현 항목**:
- [ ] 프로젝트 초기화
- [ ] 핵심 타입 정의
- [ ] 기본 설정 로드

**완료 기준**:
- 기본 빌드 성공
- 핵심 구조체 정의 완료

**품질 게이트**:
- 단위 테스트 커버리지 80% 이상

---

### Milestone 2: Core Features (필수)

**목표**: 핵심 기능 구현

**구현 항목**:
- [ ] 기능 A 구현
- [ ] 기능 B 구현
- [ ] 에러 처리

**완료 기준**:
- 핵심 기능 정상 동작
- 모든 에러 케이스 처리

**품질 게이트**:
- 통합 테스트 통과
- 린트 경고 0

**의존성**: Milestone 1 완료 필수

---

### Milestone 3: Integration (선택)

**목표**: 외부 시스템 연동

**구현 항목**:
- [ ] 외부 API 연동
- [ ] 데이터 동기화

**완료 기준**:
- 외부 시스템 연동 정상 동작

**품질 게이트**:
- E2E 테스트 통과

**의존성**: Milestone 2 완료 필수

---

## 4. Implementation Order (구현 순서)

```
Phase 1: Foundation (Milestone 1)
├── 1.1 프로젝트 초기화
├── 1.2 핵심 타입 정의
└── 1.3 설정 로드 로직

Phase 2: Core (Milestone 2)
├── 2.1 기능 A 구현
│   ├── 2.1.1 서브 기능 A-1
│   └── 2.1.2 서브 기능 A-2
├── 2.2 기능 B 구현
└── 2.3 에러 처리

Phase 3: Integration (Milestone 3) [선택]
├── 3.1 외부 API 연동
└── 3.2 데이터 동기화
```

---

## 5. Task List (작업 목록)

### Phase 1: Foundation

- [ ] **TASK-001**: 프로젝트 초기화
  - 설명: [상세 설명]
  - 관련: G-SFR-001
  - AC: AC-001

- [ ] **TASK-002**: 핵심 타입 정의
  - 설명: [상세 설명]
  - 관련: G-SFR-002
  - AC: AC-001
  - 선행: TASK-001

### Phase 2: Core Features

- [ ] **TASK-010**: 기능 A 구현
  - 설명: [상세 설명]
  - 관련: G-SFR-010
  - AC: AC-002
  - 선행: TASK-002

- [ ] **TASK-011**: 기능 B 구현
  - 설명: [상세 설명]
  - 관련: G-SFR-011
  - AC: AC-002
  - 선행: TASK-010

### Phase 3: Integration

- [ ] **TASK-020**: 외부 API 연동
  - 설명: [상세 설명]
  - 관련: G-INR-001
  - AC: AC-003
  - 선행: TASK-011

---

## 6. Technical Approach (기술적 접근)

### 6.1 아키텍처 설계

```
┌─────────────────────────────────────────┐
│              Entry Point                │
└─────────────────────────────────────────┘
                    │
                    ▼
┌─────────────────────────────────────────┐
│            Core Service                 │
│  ┌─────────┬─────────┬─────────┐        │
│  │ Module A│ Module B│ Module C│        │
│  └─────────┴─────────┴─────────┘        │
└─────────────────────────────────────────┘
```

### 6.2 핵심 컴포넌트

```rust
// 예시
pub struct CoreService {
    config: Config,
}

impl CoreService {
    pub fn execute(&self, input: Input) -> Result<Output> { ... }
}
```

---

## 7. Risk Management (리스크 관리)

### 7.1 기술적 리스크

| ID | 리스크 | 확률 | 영향 | 완화 전략 |
|----|--------|------|------|-----------|
| RISK-001 | [리스크 1] | Medium | High | [완화 전략] |
| RISK-002 | [리스크 2] | Low | Medium | [완화 전략] |

### 7.2 의존성 리스크

| 의존성 | 리스크 | 완화 전략 |
|--------|--------|-----------|
| [의존 SPEC] | 기능 X 불가 | 폴백 구현 |

---

## 8. Testing Strategy (테스트 전략)

### 8.1 단위 테스트

| 컴포넌트 | 테스트 범위 | 우선순위 |
|----------|-------------|----------|
| CoreService | 핵심 로직 | High |
| Config | 설정 로드/검증 | Medium |

### 8.2 통합 테스트

| 시나리오 | 테스트 범위 | 우선순위 |
|----------|-------------|----------|
| 전체 워크플로우 | A → B → C | High |
| 에러 복구 | 실패 케이스 처리 | Medium |

---

## 9. Traceability (추적성)

| Phase | Tasks | Requirements | AC |
|-------|-------|--------------|-----|
| M1 | TASK-001, TASK-002 | G-SFR-001, G-SFR-002 | AC-001 |
| M2 | TASK-010, TASK-011 | G-SFR-010, G-SFR-011 | AC-002 |
| M3 | TASK-020 | G-INR-001 | AC-003 |

---

## 10. TDD Workflow (테스트 주도 개발)

### 10.1 TDD 사이클

```
┌─────────────────────────────────────────────────────────┐
│                    1. RED                              │
│  실패하는 테스트 작성 (G-SFR-XXX → test_...)            │
└─────────────────────────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────┐
│                   2. GREEN                             │
│  테스트 통과하는 최소한의 코드 구현                     │
└─────────────────────────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────┐
│                   3. REFACTOR                          │
│  코드 리팩터링 (테스트 통과 유지)                       │
└─────────────────────────────────────────────────────────┘
```

### 10.2 테스트 작성 가이드

#### 단위 테스트 작성 순서

1. **요구사항 확인**: `requirements.md`에서 G-SFR-XXX 확인
2. **인수 조건 확인**: `acceptance.md`에서 AC-XXX 확인
3. **테스트 작성**: 실패하는 테스트 작성 (RED)
4. **코드 구현**: 테스트 통과하는 최소한 구현 (GREEN)
5. **리팩터링**: 코드 개선 (REFACTOR)

#### 테스트 파일 구조

```rust
// tests/{{spec_id}}/service_test.rs
#[cfg(test)]
mod tests {
    use super::*;

    // G-SFR-001: WHEN 조건 THE SYSTEM SHALL 행동 (MUST)
    #[test]
    fn test_g_sfr_001_when_condition_system_shall_action() {
        // Given: [사전 조건]
        let input = Input { ... };

        // When: [행동]
        let result = service.execute(&input);

        // Then: [기대 결과]
        assert!(result.is_ok());
        assert_eq!(result.unwrap().value, "expected");
    }

    // G-SFR-002: 시스템은 MUST 항상 기능 제공 (MUST)
    #[test]
    fn test_g_sfr_002_system_must_always_provide() {
        // Given: 항상 충족해야 하는 조건
        let service = Service::new();

        // When:任何时候调用
        let result = service.is_available();

        // Then: 항상 true
        assert!(result);
    }
}
```

### 10.3 테스트 커버리지 목표

| 항목 | 목표 | 측정 방법 |
|------|------|-----------|
| 라인 커버리지 | 80%+ | `cargo tarpaulin` |
| 분기 커버리지 | 70%+ | `cargo tarpaulin --condition-coverage` |
| 크리티컐 섹션 | 100% | Code Review |

---

## 11. Task Status Tracking (태스크 상태 추적)

### 11.1 상태 정의

| 상태 | 설명 | 아이콘 |
|------|------|------|
| pending | 시작 전 | ⏸️ |
| in_progress | 진행 중 | 🔄 |
| review | 리뷰 중 | 👀 |
| done | 완료 | ✅ |
| blocked | 차단됨 | 🚫 |
| cancelled | 취소됨 | ❌ |

### 11.2 상태 추적 테이블

| Task ID | 상태 | 담당자 | 시작일 | 완료일 | 진행률 |
|---------|------|--------|--------|--------|--------|
| TASK-001 | ⏸️ pending | TBD | TBD | TBD | 0% |
| TASK-002 | ⏸️ pending | TBD | TBD | TBD | 0% |
| TASK-010 | ⏸️ pending | TBD | TBD | TBD | 0% |
| TASK-011 | ⏸️ pending | TBD | TBD | TBD | 0% |
| TASK-020 | ⏸️ pending | TBD | TBD | TBD | 0% |

### 11.3 진행률 계산

```
전체 진행률 = (완료 Task 수 / 전체 Task 수) × 100%
Milestone 진행률 = (해당 Milestone 내 완료 Task / 해당 Milestone 전체 Task) × 100%
```

---

## 12. Sprint Planning (스프린트 계획)

### 12.1 Sprint 1 (Milestone 1)

**기간**: [시작일] ~ [종료일] (2주)

**목표**: Foundation 완료

| Task | 예상 시간 | 담당자 | 상태 |
|------|----------|--------|------|
| TASK-001 | 2일 | TBD | ⏸️ |
| TASK-002 | 3일 | TBD | ⏸️ |

### 12.2 Sprint 2 (Milestone 2)

**기간**: [시작일] ~ [종료일] (3주)

**목표**: Core Features 완료

| Task | 예상 시간 | 담당자 | 상태 |
|------|----------|--------|------|
| TASK-010 | 5일 | TBD | ⏸️ |
| TASK-011 | 5일 | TBD | ⏸️ |

---

## 13. Quality Checklist (품질 체크리스트)

### 13.1 코드 품질

- [ ] 클린 코드 원칙 준수 (의미 있는 이름, 작은 함수)
- [ ] 린트 통과 (`cargo clippy` 경고 0)
- [ ] 포맷팅 (`cargo fmt` 적용)
- [ ] 주석: 복잡한 로직에 설명 추가

### 13.2 테스트 품질

- [ ] 단위 테스트: 모든 공개 함수
- [ ] 경계 조건: null, empty, edge cases
- [ ] 에러 처리: 모든 에러 케이스 테스트
- [ ] 통합 테스트: 외부 연동 부분

### 13.3 문서 품질

- [ ] README: 설치/사용법
- [ ] API 문서: 모든 공개 함수/메서드
- [ ] 변경 로그: 버전별 변경 사항
- [ ] 코드 예제: 사용 예시

---

## 14. Deployment Checklist (배포 체크리스트)

### 14.1 배포 전

- [ ] 모든 테스트 통과 (`cargo test`)
- [ ] 린트 통과 (`cargo clippy`)
- [ ] 빌드 성공 (`cargo build --release`)
- [ ] 보안 스캔 통과
- [ ] 성능 벤치마크 기록

### 14.2 배포 후

- [ ] 모니터링 설정
- [ ] 로그 확인
- [ ] 롤백 계획 확인
- [ ] 사용자 알림

---

## 15. 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | {{date}} | 초안 작성 | {{author}} |

---

## 16. 검토 및 승인

| 항목 | 검토자 | 날짜 | 상태 |
|------|--------|------|------|
| 작업 계획 검토 | [이름] | [날짜] | ⏸️ 예정 |
| 구현 완료 검토 | [이름] | [날짜] | ⏸️ 예정 |
| 최종 승인 | [이름] | [날짜] | ⏸️ 예정 |
