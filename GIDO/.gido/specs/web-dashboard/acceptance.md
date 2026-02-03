# Web Dashboard - 인수 조건 (Acceptance Criteria)

## 개요
본 문서는 GIDO 웹 대시보드의 인수 조건(Acceptance Criteria)을 정의합니다.

---

## 1. 서버 기능 (G-SFR-WEB-001 ~ G-SFR-WEB-004)

### G-SFR-WEB-001: 웹 서버 시작
**WHEN** 사용자가 `gido web start` 명령을 실행하면 **THE SYSTEM SHALL** 다음을 보장해야 한다 (MUST):
- [ ] 포트 5555에서 웹 서버가 시작되어야 한다
- [ ] 서버 시작 로그가 콘솔에 출력되어야 한다
- [ ] `http://localhost:5555` URL로 접속 가능해야 한다

### G-SFR-WEB-002: URL 터미널 표시
**WHEN** 웹 대시보드가 로드되면 **THE SYSTEM SHALL** 다음을 표시해야 한다 (MUST):
- [ ] 현재 프로젝트의 루트 경로
- [ ] Git 브랜치 정보
- [ ] 최신 커밋 해시

### G-SFR-WEB-003: --port 옵션
**WHEN** 사용자가 `--port 3000` 옵션을 지정하면 **THE SYSTEM SHALL** 다음을 지원해야 한다 (SHOULD):
- [ ] 지정된 포트(3000)에서 서버가 시작되어야 한다
- [ ] 포트 충돌 시 적절한 에러 메시지를 표시해야 한다

### G-SFR-WEB-004: --open 자동 열기
**WHEN** 사용자가 `--open` 옵션을 지정하면 **THE SYSTEM SHALL** 다음을 수행해야 한다 (SHOULD):
- [ ] 기본 브라우저가 자동으로 열려야 한다
- [ ] 올바른 URL(`http://localhost:5555`)로 이동해야 한다

---

## 2. 대시보드 홈 (G-SFR-DASH-001 ~ G-SFR-DASH-004)

### G-SFR-DASH-001: 프로젝트 개요 표시
**WHEN** 사용자가 대시보드 홈에 접속하면 **THE SYSTEM SHALL** 다음을 표시해야 한다 (MUST):
- [ ] 프로젝트 이름
- [ ] 전체 스펙 수
- [ ] 전체 요구사항 수
- [ ] 구현 완료율

### G-SFR-DASH-002: 최근 변경 스펙 목록
**WHEN** 사용자가 대시보드 홈을 보면 **THE SYSTEM SHALL** 최근 변경된 스펙을 표시해야 한다 (MUST):
- [ ] 최근 7일 내 수정된 스펙
- [ ] 수정일자 내림차순 정렬
- [ ] 최대 10개 표시

### G-SFR-DASH-003: 티어별 분포 차트
**WHEN** 사용자가 대시보드를 보면 **THE SYSTEM SHALL** 티어별 분포를 시각화해야 한다 (SHOULD):
- [ ] MVP/Core/Product/RFP 비율
- [ ] 도넛 차트 형태
- [ ] 색상 구분 (MVP: 초록, Core: 파랑, Product: 노랑, RFP: 빨강)

### G-SFR-DASH-004: 카테고리별 분포 차트
**WHEN** 사용자가 대시보드를 보면 **THE SYSTEM SHALL** 카테고리별 분포를 표시해야 한다 (SHOULD):
- [ ] 기능/비기능/제약사항/테스트 분류
- [ ] 바 차트 형태
- [ ] 개수 표시

---

## 3. 스펙 목록 (G-SFR-SPEC-001 ~ G-SFR-SPEC-005)

### G-SFR-SPEC-001: 스펙 테이블 표시
**WHEN** 사용자가 스펙 목록을 보면 **THE SYSTEM SHALL** 다음을 표시해야 한다 (MUST):
- [ ] 스펙 ID
- [ ] 스펙 제목
- [ ] 상태 (draft/review/approved)
- [ ] 티어 아이콘
- [ ] 요구사항 수

### G-SFR-SPEC-002: 스펙 메타정보 표시
**WHEN** 사용자가 스펙을 선택하면 **THE SYSTEM SHALL** 메타정보를 표시해야 한다 (MUST):
- [ ] 버전
- [ ] 생성일/수정일
- [ ] 우선순위
- [ ] 태그

---

## 테스트 체크리스트

### 단위 테스트
- [ ] 서버 시작/종료 로직
- [ ] 포트 바인딩
- [ ] 옵션 파싱

### 통합 테스트
- [ ] 웹 서버 ↔ API 핸들러
- [ ] 스펙 파싱 → JSON 변환
- [ ] 품질 분석 → 점수 계산

### E2E 테스트
- [ ] 대시보드 로드
- [ ] 스펙 목록 표시
- [ ] 스펙 상세 페이지
- [ ] 품질 분석 결과

---

## 비기능 요구사항

### 성능
- **IF** 페이지 로드 시간이 3초를 초과하면 **THE SYSTEM SHALL** 로딩 인디케이터를 표시해야 한다 (MUST)
- **WHEN** 스펙 목록을 필터링하면 **THE SYSTEM SHALL** 100ms 내에 결과를 표시해야 한다 (SHOULD)

### 보안
- **WHERE** 인증이 필요한 페이지에 접근할 때 **THE SYSTEM SHALL** 적절한 권한을 확인해야 한다 (MUST)
- **WHEN** XSS 공격이 감지되면 **THE SYSTEM SHALL** 요청을 거부해야 한다 (MUST)

### 접근성
- **THE SYSTEM SHALL** WCAG 2.1 AA 표준을 준수해야 한다 (SHOULD)
- **THE SYSTEM MAY** 키보드 단축키를 제공할 수 있다 (MAY)

---

## 사용자 피드백

### 기존 피드백
1. "스펙 목록이 너무 길면 스크롤이 불편함" → 페이지네이션 추가 필요
2. "다크 모드 전환 버튼을 찾기 어려움" → Header에 명시적 위치 필요
3. "필터가 복잡함" → 검색 기능 강화 필요

### 개선 계획
- [ ] 무한 스크롤 지원
- [ ] 키보드 단축키 (`/`로 검색 focus)
- [ ] 필터 Preset 저장

---

## TDD Acceptance Criteria (테스트 주도 개발 인수 조건)

### TDD 사이클

본 스펙은 TDD(Test-Driven Development) 방법론을 따라 개발됩니다.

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
│  코드 리팩터링 (테스트 통과 유지)                           │
└─────────────────────────────────────────────────────────┘
```

### TDD 테스트 작성 가이드

#### 테스트 파일 구조

```rust
// src/commands/web/service_test.rs
#[cfg(test)]
mod tests {
    use super::*;

    // G-SFR-WEB-001: WHEN gido web start THE SYSTEM SHALL start server (MUST)
    #[test]
    fn test_g_sfr_web_001_when_gido_web_start_system_shall_start_server() {
        // Given: gido web start 명령을 실행할 수 있는 환경
        // When: gido web start를 실행하면
        // Then: 포트 5555에서 서버가 시작되어야 한다
    }

    // G-SFR-WEB-002: 웹 대시보드가 로드되면 THE SYSTEM SHALL URL 표시 (MUST)
    #[test]
    fn test_g_sfr_web_002_dashboard_loaded_system_shall_display_url() {
        // Given: 웹 서버가 실행 중
        // When: 루트 URL로 접근하면
        // Then: 프로젝트 경로와 Git 정보가 표시되어야 한다
    }
}
```

#### TDD 체크리스트

**RED Phase (테스트 작성)**
- [ ] 요구사항 ID (G-SFR-XXX)를 테스트 파일명에 포함
- [ ] 인수 조건 (AC-XXX)를 테스트 설명에 명시
- [ ] GIVEN-WHEN-THEN 구조 사용
- [ ] 실패하는 것을 확인 (테스트 실행 → 실패)

**GREEN Phase (최소 구현)**
- [ ] 테스트를 통과하는 최소한 코드만 작성
- [ ] 과도한 구현 피하기
- [ ] 모든 테스트가 통과하는 것을 확인

**REFACTOR Phase (리팩터링)**
- [ ] 코드 중복 제거
- [ ] 의미 있는 이름 사용
- [ ] 함수/메서드 분리
- [ ] 테스트가 여전히 통과하는 것을 확인

---

## TDD 테스트 시나리오

### Scenario 1: 서버 시작 기능

**Gherkin Format:**

```gherkin
Feature: 웹 서버 시작
  As a 개발자
  I want to gido web start 명령으로 서버를 시작
  So that 웹 대시보드에 접근할 수 있다

  Scenario: 정상 시작
    Given gido CLI가 설치되어 있고
    When 사용자가 `gido web start`를 입력하면
    Then 포트 5555에서 서버가 시작되어야 하고
    And 시작 로그가 콘솔에 출력되어야 하고
    And `http://localhost:5555`로 접속 가능해야 한다

  Scenario: 포트 충돌
    Given 포트 5555가 이미 사용 중이고
    When 사용자가 `gido web start`를 입력하면
    Then 적절한 에러 메시지를 표시해야 하고
    And 서버는 시작되지 않아야 한다
```

---

## TDD 품질 메트릭

| 항목 | 목표 | 현재 상태 |
|------|------|----------|
| 단위 테스트 커버리지 | 80%+ | 🔄 진행 중 |
| 통합 테스트 커버리지 | 60%+ | 🔄 진행 중 |
| TDD 사이클 준수 | 100% | 🔄 진행 중 |
| RED-GREEN-REFACTOR | 모든 테스트 | 🔄 진행 중 |
