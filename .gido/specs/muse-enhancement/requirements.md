---
id: muse-enhancement
title: "MUSE 자기강화 학습 시스템 개선"
version: "1.0.0"

# 스펙 메타데이터
type: requirements
status: draft
priority: high
tier: mvp

# 날짜 정보
created: 2026-02-15
updated: 2026-02-15

# 의존성
depends: []

# 영향 분석용 관련 파일
related_files:
  - "GIDO/src/muse/domains.rs"
  - "GIDO/src/muse/instincts.rs"
  - "GIDO/src/muse/evolve.rs"
  - "GIDO/src/muse/generators/skill.rs"

tags: [gido, muse, learning, skill-evolution]
refs:
  - ".gido/muse/memory.md"

---

# MUSE 자기강화 학습 시스템 개선

> 스펙: muse-enhancement
> 버전: 1.0.0
> 작성일: 2026-02-15
> 상태: 초안

## 개요 (Overview)

### 목적 (Purpose)

MUSE 시스템의 스킬 진화 기준을 강화하여 불필요한 스킬 생성을 방지하고,
실제로 검증된 고빈도 패턴만 스킬로 진화하도록 한다.

### 배경

기존 MUSE 시스템은 3-5회 패턴 발생, 60% 신뢰도로 스킬 진화가 가능했으나,
이로 인해 너무 많은 저품질 스킬이 생성되는 문제가 있었다.

### 범위 (Scope)

- **포함 (In Scope)**:
  - 진화 임계값 상향 (500회+, 95%+)
  - Instinct 구조체에 occurrences 필드 추가
  - 기존 저품질 스킬 정리
  - 자동 수정 기능 강화

- **제외 (Out of Scope)**:
  - MUSE 분석 엔진 개선
  - LLM 기반 스킬 생성
  - 웹 대시보드 MUSE UI

---

## 0. 헌법 준수 (G-COR-CONST)

🟢 **[G-COR-CONST-001]** MVP
WHEN 개발자가 새로운 기능을 구현하면
THE SYSTEM SHALL 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성해야 한다 (MUST)
- K-TDD-001 준수

🟢 **[G-COR-CONST-002]** MVP
WHEN 코드가 머지 요청되면
THE SYSTEM SHALL 해당 기능에 대한 테스트 존재 여부를 검증해야 한다 (MUST)
- K-TDD-002 준수

🟢 **[G-COR-CONST-003]** MVP
WHEN 기능을 구현하면
THE SYSTEM SHALL 이 requirements.md에 명시된 요구사항만 구현해야 한다 (MUST)
- K-SPEC-001 준수

---

## 1. 기능 요구사항 (Functional Requirements)

### 1.1 진화 임계값 강화 (Evolution Thresholds)

🟢 **[G-SFR-MUSE-001]** MVP
WHEN 패턴이 스킬로 진화 가능한지 평가하면
THE SYSTEM SHALL 최소 500회 이상 발생한 패턴만 진화 대상으로 판단해야 한다 (MUST)
- **수용 기준**:
  - [ ] `evolution_thresholds::MIN_OCCURRENCES = 500`
  - [ ] occurrences < 500인 패턴은 진화 불가
  - [ ] threshold 값은 상수로 정의되어야 함

🟢 **[G-SFR-MUSE-002]** MVP
WHEN 패턴이 스킬로 진화 가능한지 평가하면
THE SYSTEM SHALL 최소 95% 이상 신뢰도를 가진 패턴만 진화 대상으로 판단해야 한다 (MUST)
- **수용 기준**:
  - [ ] `evolution_thresholds::MIN_CONFIDENCE = 0.95`
  - [ ] confidence < 0.95인 패턴은 진화 불가
  - [ ] threshold 값은 상수로 정의되어야 함

🟢 **[G-SFR-MUSE-003]** MVP
WHEN DomainClusterer가 진화 준비 상태를 확인하면
THE SYSTEM SHALL occurrences와 confidence 두 조건을 모두 충족하는지 검증해야 한다 (MUST)
- **수용 기준**:
  - [ ] `is_evolution_ready()` 메서드가 두 조건 모두 검사
  - [ ] AND 조건으로 평가 (둘 다 충족해야 함)

### 1.2 Instinct 구조체 확장

🟢 **[G-SFR-MUSE-004]** MVP
WHEN 새로운 본능(Instinct)을 생성하면
THE SYSTEM SHALL occurrences 필드를 포함하여 저장해야 한다 (MUST)
- **수용 기준**:
  - [ ] `Instinct` 구조체에 `occurrences: usize` 필드 추가
  - [ ] `#[serde(default)]` 속성으로 역호환성 보장
  - [ ] 기본값은 1

🟢 **[G-SFR-MUSE-005]** MVP
WHEN 기존 instincts.jsonl을 읽으면
THE SYSTEM SHALL occurrences 필드가 없는 레코드에 기본값 1을 할당해야 한다 (MUST)
- **수용 기준**:
  - [ ] `#[serde(default)]`로 자동 처리
  - [ ] 기존 데이터 마이그레이션 불필요

### 1.3 기존 스킬 정리

🟢 **[G-SFR-MUSE-006]** MVP
WHEN 스킬이 새 임계값을 충족하지 못하면
THE SYSTEM SHALL 해당 스킬을 삭제 대상으로 표시해야 한다 (MUST)
- **수용 기준**:
  - [ ] 95% 미만 신뢰도 스킬 삭제
  - [ ] 500회 미만 발생 스킬 삭제
  - [ ] gido-paths (627회, 98%)만 유지

### 1.4 스펙 자동 수정 (Spec Auto-Fix)

🟢 **[G-SFR-MUSE-007]** MVP
WHEN 스펙에 "SYSTEM SHALL" 패턴이 있으면
THE SYSTEM SHALL "THE SYSTEM SHALL"로 자동 수정해야 한다 (MUST)
- **수용 기준**:
  - [ ] `check_missing_the()` 메서드 구현
  - [ ] `auto_fixable: true` 설정
  - [ ] "THE SYSTEM SHALL (MUST)" 형식으로 수정

🟢 **[G-SFR-MUSE-008]** MVP
WHEN 스펙에 "SHALL <동사>" 패턴이 있고 RFC 2119 키워드가 없으면
THE SYSTEM SHALL 기본적으로 (MUST) 키워드를 추가해야 한다 (MUST)
- **수용 기준**:
  - [ ] `check_shall_without_keyword()` 메서드 구현
  - [ ] `auto_fixable: true` 설정
  - [ ] 대안으로 (SHOULD), (MAY) 제공

---

## 2. 비기능 요구사항 (Non-Functional Requirements)

### 2.1 성능 (G-SNR-PERF)

🟢 **[G-SNR-PERF-001]** MVP
WHEN 진화 가능성을 평가하면
THE SYSTEM SHALL 기존 성능과 동일한 수준으로 처리해야 한다 (MUST)
- **수용 기준**:
  - [ ] 임계값 확인은 O(1) 연산
  - [ ] 기존 테스트 실행 시간 증가 없음

### 2.2 호환성 (G-SNR-COMP)

🟢 **[G-SNR-COMP-001]** MVP
WHEN 기존 instincts.jsonl을 읽으면
THE SYSTEM SHALL 역직렬화 오류 없이 처리해야 한다 (MUST)
- **수용 기준**:
  - [ ] `#[serde(default)]`로 backward compatibility 보장
  - [ ] 기존 데이터 손실 없음

---

## 3. 인터페이스 요구사항 (Interface Requirements)

### 3.1 CLI 인터페이스 (G-BIR-CLI)

🟢 **[G-BIR-CLI-001]** MVP
WHEN 사용자가 `gido muse suggest`를 실행하면
THE SYSTEM SHALL 새 임계값을 적용하여 스킬 진화를 제안해야 한다 (MUST)
- **수용 기준**:
  - [ ] 500회 미만 패턴은 "진화 대기 중"으로 표시
  - [ ] 95% 미만 신뢰도는 진화 제외

### 3.2 설정 인터페이스 (G-BIR-CONFIG)

🔵 **[G-BIR-CONFIG-001]** Core
WHEN 사용자가 임계값을 변경하면
THE SYSTEM SHALL 설정 파일에서 임계값을 읽어 적용해야 한다 (SHOULD)
- **수용 기준**:
  - [ ] `evolution_thresholds` 모듈에서 상수 제공
  - [ ] 향후 설정 파일로 외부화 가능

---

## 4. 데이터 요구사항 (Data Requirements)

### 4.1 Instinct 데이터 구조 (G-DAR-INST)

| 필드 | 타입 | 필수 | 설명 |
|------|------|------|------|
| id | String | Yes | 본능 고유 ID |
| domain | String | Yes | 도메인 분류 |
| trigger | String | Yes | 트리거 조건 |
| action | String | Yes | 수행 동작 |
| confidence | f64 | Yes | 신뢰도 (0.0 ~ 1.0) |
| occurrences | usize | Yes | 발생 횟수 (기본값: 1) |
| evidence | String | No | 근거 설명 |
| source | InstinctSource | Yes | 출처 (Auto/Manual/Inherited) |

---

## 5. 티어 분류 (Tier Classification)

| 요구사항 | 티어 | 우선순위 | 비고 |
|----------|------|----------|------|
| G-SFR-MUSE-001 ~ 003 | MVP | 1 | 진화 임계값 |
| G-SFR-MUSE-004 ~ 005 | MVP | 1 | Instinct 확장 |
| G-SFR-MUSE-006 | MVP | 1 | 스킬 정리 |
| G-SFR-MUSE-007 ~ 008 | MVP | 2 | 자동 수정 |
| G-BIR-CONFIG-001 | Core | 3 | 설정 외부화 |

---

## 6. 검증 기준 (Validation Criteria)

### 6.1 단위 테스트

- [ ] `test_evolution_thresholds()` - 임계값 상수 검증
- [ ] `test_instinct_with_occurrences()` - occurrences 필드 테스트
- [ ] `test_is_evolution_ready()` - 진화 판정 로직 테스트
- [ ] `test_missing_the_detection()` - THE 누락 검사 테스트
- [ ] `test_shall_without_keyword_detection()` - 키워드 누락 검사 테스트

### 6.2 통합 테스트

- [ ] 기좢 instincts.jsonl 로드 테스트
- [ ] 스킬 진화 제안 테스트
- [ ] 스펙 자동 수정 테스트

---

## 7. 변경 이력 (Revision History)

| 버전 | 날짜 | 작성자 | 변경내용 |
|------|------|--------|----------|
| 1.0.0 | 2026-02-15 | Claude | 초기 초안 - 진화 임계값 강화 |
