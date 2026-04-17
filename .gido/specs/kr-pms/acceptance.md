---
id: kr-pms-acceptance
title: "kr-pms 인수 조건"
version: "1.0.0"
type: acceptance
status: draft
created: "2026-04-17"
updated: "2026-04-17"
spec_id: kr-pms
depends: [kr-pms]
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  format: gherkin
tags: [acceptance, testing, kr-pms]
---

# kr-pms 인수 조건

> Spec: kr-pms | Version: 1.0.0 | Status: Draft

## 인수 테스트 전략

### 테스트 환경

- **내부망**: 공단 폐쇄망 환경에서 MSA 서비스 배포
- **외부망**: P6 가상 서버, LAPIS 테스트 계정, X-Soft 스테이징
- **데이터**: 파일럿 프로젝트 실데이터 (과거 공사 데이터)

### 테스트 역할

| 역할 | 계정 | 테스트 범위 |
|------|------|------------|
| 공단 관리자 | admin@krcorp | 전체 조회, 최종 승인 |
| 감리단 | supervisor@krcorp | 검토, 감리 업무 |
| SPC 담당자 | spc@krcorp | 사업 관리, 산출물 등록 |
| 시공사 | builder@krcorp | 시공 실적 등록 |

---

## 초기 요구사항별 인수 시나리오

### AC-001 - P6 파일 업로드 → 신호등 표시

**요구사항 ID**: G-SFR-SCH-001

```gherkin
Given 프로젝트에 P6 .xer 파일이 준비됨
When 공정 관리자가 P6 파일을 업로드함
Then WBS가 자동 매핑되고
  And 공정별 신호등이 표시됨 (Green: ≤5%, Yellow: 5-15%, Red: >15%)
  And 부진 공정 현황이 집계됨
```

### AC-002 - CPMS 양식 CC 파일 생성

**요구사항 ID**: G-SFR-SCH-002

```gherkin
Given 공정 데이터가 시스템에 연계됨
When CPMS 양식으로 CC 파일 생성을 요청함
Then CC 파일이 생성되고
  And 프리마베라 입력 후 결과값 재업로드 워크플로우가 지원됨
```

### AC-003 - P6 API 직접 연계

**요구사항 ID**: G-SFR-SCH-003

```gherkin
Given 가상 웹 서버가 구축되어 P6와 통신 가능함
When 일자와 공정율 데이터를 P6에 전달함
Then P6에서 데이터를 수신 확인하고
  And 시스템에 결과가 반영됨
```

### AC-004 - 문서 등록 및 카테고리 분류

**요구사항 ID**: G-SFR-DOC-001

```gherkin
Given 사용자가 문서 관리 메뉴에 접근함
When 문서를 등록함
Then 카테고리 분류가 적용되고
  And 등록 안내가 표시되며
  And 통합 검색이 가능함
  And 임시 저장과 결재 케이스가 구분됨
```

### AC-005 - 준공도서 분류 체계 적용

**요구사항 ID**: G-SFR-DOC-002

```gherkin
Given 준공도서가 등록됨
When 메타데이터를 입력함
Then 분류 체계가 적용되고
  And 단계별 산출물로 관리됨
  And 공사 완료 후 60일 이내 제출 기한이 표시됨
```

### AC-006 - 기성금 청구 통합 관리

**요구사항 ID**: G-SFR-PAY-001

```gherkin
Given 검사 완료 통보된 공사 건이 존재함
When 기성금 신청을 제출함
Then 퇴직자 고용 현황 표가 자동 생성되고
  And 감독관 승인 요청이 발송되며
  And 청구→승인→지급 흐름이 추적됨
```

### AC-007 - 계약사 정보 자동 동기화

**요구사항 ID**: G-SFR-PAY-002

```gherkin
Given KR전자조달에서 계약 정보가 변경됨
When CPMS 계약사 정보 동기화가 실행됨
Then 계약사 정보가 자동 반영됨
  And 기존 CPMS의 미지원 개선사항이 해결됨
```

### AC-008 - 민자사업 5단계 관리

**요구사항 ID**: G-SFR-PFI-001

```gherkin
Given 민자사업이 등록됨
When 각 단계(계획→계약→시공→준공→운영)로 이동함
Then 단계별 산출물이 추적되고
  And 공단 최종 승인 대기 상태가 표시됨
```

### AC-009 - EPMS/CPMS 코드 체계 통합

**요구사항 ID**: G-SFR-INT-002

```gherkin
Given EPMS와 CPMS 데이터가 존재함
When 통합 조회를 요청함
Then 코드 체계가 공유되면서 데이터는 별도 관리되고
  And 논리적 통합 결과가 표시됨
```

### AC-010 - PIN 코드 통합 검색

**요구사항 ID**: G-SFR-COD-001

```gherkin
Given 자체 관리 PIN 코드와 공단 관리 PIN 코드가 매핑됨
When 통합 검색을 수행함
Then PIN 코드 매핑 기반으로 사업 정보가 통합 조회됨
```

### AC-011 - 역할별 권한 적용

**요구사항 ID**: G-SFR-AUT-001

```gherkin
Given 사용자가 시스템에 로그인함
When 각 역할(공단/감리단/SPC/시공사)로 접근함
Then 역할에 따라 메뉴와 기능 접근이 제어됨
  And 공단은 전체 조회 + 최종 승인
  And 감리단은 검토 + 감리 업무
  And SPC은 사업 관리 + 산출물 등록
  And 시공사는 시공 실적 등록
```

### AC-012 - 내부망/외부망 분리 구축

**요구사항 ID**: G-SFR-INT-001

```gherkin
Given 시스템이 배포됨
When 네트워크 구성을 확인함
Then 내부망(EPMS/CPMS/공정관리)과 외부망(LAPIS/BIM/문서관리)이 물리적으로 분리됨
```

### AC-013 - 통합 대시보드 응답 시간

**요구사항 ID**: G-PER-RES-001

```gherkin
Given EPMS + CPMS + 민자 데이터가 존재함
When 통합 대시보드를 로드함
Then 3초 이내에 모든 모니터링 데이터가 표시됨
```

### AC-014 - 보안 감사 로그

**요구사항 ID**: G-SER-AUD-001

```gherkin
Given 시스템이 운영 중임
When 승인 작업이 수행됨
Then 사용자 ID, 타임스탬프, 작업 내용이 로그에 기록되고
  And 로그는 변경 불가(append-only)임
```

### AC-015 - 계정 유지 (준공도서 제출)

**요구사항 ID**: G-SFR-INT-004

```gherkin
Given 공사가 종료됨
When CPMS 계정 소멸 시점이 다가옴
Then 계정이 1-2개월 자동 연장되고
  And 준공도서 제출이 가능함
```

---

## 인수 테스트 체크리스트

### MVP (Phase 1)

- [ ] AC-001: P6 파일 업로드 → 신호등 표시
- [ ] AC-004: 문서 등록 및 카테고리 분류
- [ ] AC-006: 기성금 청구 통합 관리
- [ ] AC-010: PIN 코드 통합 검색
- [ ] AC-011: 역할별 권한 적용
- [ ] AC-012: 내부망/외부망 분리 구축
- [ ] AC-013: 통합 대시보드 응답 시간
- [ ] AC-014: 보안 감사 로그

### Core (Phase 2-3)

- [ ] AC-002: CPMS 양식 CC 파일 생성
- [ ] AC-003: P6 API 직접 연계
- [ ] AC-005: 준공도서 분류 체계 적용
- [ ] AC-007: 계약사 정보 자동 동기화
- [ ] AC-008: 민자사업 5단계 관리
- [ ] AC-009: EPMS/CPMS 코드 체계 통합
- [ ] AC-015: 계정 유지 (준공도서 제출)

---

## Edge Case & Boundary 인수 시나리오

### AC-016 - P6 파일 형식 예외 처리

**요구사항 ID**: G-SFR-SCH-001

```gherkin
Given 프로젝트에 P6 .xer 파일이 준비됨
When 공정 관리자가 손상되거나 지원하지 않는 형식의 파일을 업로드함
Then 명확한 에러 메시지가 표시되고
  And 기존 데이터는 변경되지 않음
  And 지원 형식 목록이 안내됨 (.xer, .xml)
```

### AC-017 - 신호등 임계값 경계 테스트

**요구사항 ID**: G-SFR-SCH-001

```gherkin
Given 공정 지연률 데이터가 존재함
When 지연률이 정확히 5%인 공정을 확인함
Then Yellow 신호등으로 분류됨
  And 지연률이 정확히 15%인 공정은 Red로 분류됨
  And 지연률이 4.9%인 공정은 Green으로 분류됨
```

### AC-018 - 대용량 P6 파일 업로드

**요구사항 ID**: G-PER-RES-001

```gherkin
Given 10MB 이상의 P6 .xer 파일이 준비됨
When 파일을 업로드함
Then 10초 이내에 파싱이 완료되고
  And 메모리 사용량이 512MB를 초과하지 않음
  And 진행률이 표시됨
```

### AC-019 - 동시 기성금 신청 충돌

**요구사항 ID**: G-SFR-PAY-001

```gherkin
Given 동일한 계약 건에 대해 2명의 시공사가 동시에 기성금을 신청함
When 두 신청이 거의 동시에 접수됨
Then 첫 번째 신청만 정상 처리되고
  And 두 번째 신청은 충돌 알림이 표시됨
  And 데이터 무결성이 유지됨
```

### AC-020 - 권한 없는 접근 거부

**요구사항 ID**: G-SFR-AUT-001

```gherkin
Given 시공사 계정으로 로그인됨
When 관리자 전용 기능(전체 기성금 승인)에 접근을 시도함
Then 403 Forbidden 응답이 반환되고
  And 접근 시도가 감사 로그에 기록됨 (G-SER-AUD-001)
  And 사용자에게 권한 없음 메시지가 표시됨
```

### AC-021 - 민자사업 단계 역행 방지

**요구사항 ID**: G-SFR-PFI-001

```gherkin
Given 민자사업이 '시공' 단계에 있음
When '계약' 단계로 이동을 시도함
Then 에러 메시지가 표시되고
  And 상태머신 규칙에 따라 이전 단계로 복귀가 불가함
  And 관리자만 예외적으로 단계를 조정할 수 있음
```

### AC-022 - PIN 코드 중복 매핑 감지

**요구사항 ID**: G-SFR-COD-001

```gherkin
Given 자체 PIN 코드와 공단 PIN 코드가 매핑됨
When 동일한 공단 PIN 코드에 대해 두 번째 매핑을 시도함
Then 중복 경고가 표시되고
  And 기존 매핑 정보가 함께 표시됨
  And 확인 후에만 덮어쓰기가 가능함
```

### AC-023 - 세션 만료 후 재인증

**요구사항 ID**: G-SER-AUTH-001

```gherkin
Given 사용자 세션이 30분 이상 활동 없음
When 보호된 리소스에 접근을 시도함
Then 로그인 페이지로 리다이렉트되고
  And 이전 작업 내용(임시저장)은 유지됨
  And 재인증 후 원래 페이지로 복귀됨
```

### AC-024 - 대시보드 데이터 지연 허용

**요구사항 ID**: G-PER-RES-001

```gherkin
Given EPMS/CPMS/민자 데이터 중 일부 시스템이 응답하지 않음
When 통합 대시보드를 로드함
Then 응답하는 시스템의 데이터는 3초 이내 표시되고
  And 응답하지 않는 시스템은 '데이터 로딩 중'으로 표시됨
  And 전체 대시보드가 렌더링 실패하지 않음
```

### AC-025 - 감사 로그 위변조 방지

**요구사항 ID**: G-SER-AUD-001

```gherkin
Given 감사 로그가 append-only 스토리지에 기록됨
When 관리자가 로그 수정을 시도함
Then 수정이 거부되고
  And 시도 자체가 감사 로그에 기록됨
  And 원본 로그는 변경되지 않음
```

---

## 인수 테스트 체크리스트 (Edge Case)

### MVP (Phase 1) — Edge Cases

- [ ] AC-016: P6 파일 형식 예외 처리
- [ ] AC-017: 신호등 임계값 경계 테스트
- [ ] AC-020: 권한 없는 접근 거부
- [ ] AC-023: 세션 만료 후 재인증
- [ ] AC-024: 대시보드 데이터 지연 허용

### Core (Phase 2-3) — Edge Cases

- [ ] AC-018: 대용량 P6 파일 업로드
- [ ] AC-019: 동시 기성금 신청 충돌
- [ ] AC-021: 민자사업 단계 역행 방지
- [ ] AC-022: PIN 코드 중복 매핑 감지
- [ ] AC-025: 감사 로그 위변조 방지
