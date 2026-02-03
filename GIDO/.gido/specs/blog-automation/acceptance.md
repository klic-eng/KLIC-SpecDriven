---
id: blog-automation-acceptance
title: "블로그 자동화 인수 조건"
version: "1.0.0"
type: acceptance
status: draft
created: "2026-02-02"
updated: "2026-02-02"
spec_id: blog-automation
depends: [blog-automation]
---

# 블로그 자동화 시스템 인수 조건 (Acceptance Criteria)

> 각 요구사항의 인수 조건을 Given-When-Then 형식으로 정의합니다.

---

## AC-001 - 네이버 OAuth 연동

**요구사항 ID**: G-SFR-AUTH-001

### 시나리오 1: 정상 OAuth 플로우

```gherkin
Given 사용자가 계정 연동 페이지에 있고
And 네이버 계정이 존재하고
When "네이버 연동" 버튼을 클릭하면
Then 네이버 OAuth 로그인 페이지로 리다이렉트되어야 한다
And state 파라미터가 포함되어야 한다
```

### 시나리오 2: OAuth 콜백 성공

```gherkin
Given 사용자가 네이버 OAuth 인증을 완료했고
When 콜백 URL로 돌아오면
Then access_token이 암호화되어 저장되어야 한다
And 연결 상태가 "연결됨"으로 표시되어야 한다
And 블로그 ID가 표시되어야 한다
```

### 시나리오 3: OAuth 실패

```gherkin
Given 사용자가 OAuth 인증을 취소했거나
When 오류 응답이 반환되면
Then 적절한 오류 메시지가 표시되어야 한다
And 연결 상태가 "미연결"로 유지되어야 한다
```

---

## AC-002 - 티스토리 OAuth 연동

**요구사항 ID**: G-SFR-AUTH-002

### 시나리오 1: 정상 OAuth 플로우

```gherkin
Given 사용자가 계정 연동 페이지에 있고
And 티스토리 계정이 존재하고
When "티스토리 연동" 버튼을 클릭하면
Then 티스토리 OAuth 로그인 페이지로 리다이렉트되어야 한다
```

### 시나리오 2: 다중 블로그 선택

```gherkin
Given 사용자가 여러 티스토리 블로그를 운영하고
When OAuth 인증이 완료되면
Then 블로그 목록이 표시되어야 한다
And 사용자가 대상 블로그를 선택할 수 있어야 한다
```

---

## AC-003 - 토큰 자동 갱신

**요구사항 ID**: G-SFR-AUTH-003

### 시나리오 1: 토큰 만료 시 자동 갱신

```gherkin
Given access_token이 만료되었고
And refresh_token이 유효하고
When API 호출이 발생하면
Then 자동으로 토큰이 갱신되어야 한다
And 새로운 access_token으로 요청이 재시도되어야 한다
```

### 시나리오 2: refresh_token 만료

```gherkin
Given refresh_token이 만료되었고
When API 호출이 발생하면
Then 재인증 필요 메시지가 표시되어야 한다
And 연결 상태가 "재연결 필요"로 변경되어야 한다
```

---

## AC-004 - 마크다운 에디터

**요구사항 ID**: G-SFR-EDIT-001, G-SFR-EDIT-002

### 시나리오 1: 실시간 미리보기

```gherkin
Given 사용자가 에디터 페이지에 있고
When 마크다운 문법(예: # 제목, **굵게**)을 입력하면
Then 500ms 이내에 미리보기가 업데이트되어야 한다
And HTML로 정확히 변환되어야 한다
```

### 시나리오 2: 코드 블록 지원

```gherkin
Given 사용자가 코드 블록을 입력하고
When ```python 으로 시작하는 블록을 작성하면
Then 구문 강조가 적용된 미리보기가 표시되어야 한다
```

---

## AC-005 - 이미지 업로드

**요구사항 ID**: G-SFR-EDIT-003

### 시나리오 1: 드래그앤드롭 업로드

```gherkin
Given 사용자가 에디터에서 글을 작성 중이고
When 이미지 파일을 에디터 영역에 드래그앤드롭하면
Then 업로드 진행 표시가 나타나야 한다
And 완료 시 ![](url) 형식으로 삽입되어야 한다
```

### 시나리오 2: 이미지 크기 제한

```gherkin
Given 10MB 이상의 이미지 파일이 있고
When 업로드를 시도하면
Then "파일 크기 초과" 오류가 표시되어야 한다
```

---

## AC-006 - 네이버 블로그 발행

**요구사항 ID**: G-SFR-PUB-001

### 시나리오 1: 정상 발행

```gherkin
Given 사용자가 네이버 계정을 연동했고
And 글 제목과 내용을 입력했고
When "네이버 발행" 버튼을 클릭하면
Then 네이버 블로그에 글이 게시되어야 한다
And 발행된 글의 URL이 표시되어야 한다
And 발행 이력에 기록되어야 한다
```

### 시나리오 2: 발행 실패 및 재시도

```gherkin
Given 발행 요청이 실패했고
When 오류 응답을 받으면
Then 사용자에게 오류 메시지를 표시해야 한다
And "재시도" 버튼을 제공해야 한다
```

---

## AC-007 - 티스토리 발행

**요구사항 ID**: G-SFR-PUB-002

### 시나리오 1: 정상 발행

```gherkin
Given 사용자가 티스토리 계정을 연동했고
And 글 제목과 내용을 입력했고
When "티스토리 발행" 버튼을 클릭하면
Then 티스토리에 글이 게시되어야 한다
And 카테고리가 적용되어야 한다
```

---

## AC-008 - 크로스포스팅

**요구사항 ID**: G-SFR-CROSS-001

### 시나리오 1: 동시 발행

```gherkin
Given 사용자가 네이버와 티스토리를 모두 선택했고
When "크로스포스팅" 버튼을 클릭하면
Then 두 플랫폼에 동시에 발행 요청이 전송되어야 한다
And 각 플랫폼별 발행 결과가 표시되어야 한다
```

### 시나리오 2: 부분 실패

```gherkin
Given 크로스포스팅 요청 중
When 네이버는 성공하고 티스토리는 실패하면
Then 성공한 플랫폼(네이버)은 "발행 완료"로 표시되어야 한다
And 실패한 플랫폼(티스토리)은 "발행 실패"와 재시도 옵션이 표시되어야 한다
```

---

## AC-009 - 예약 발행

**요구사항 ID**: G-SFR-SCHED-001

### 시나리오 1: 예약 등록

```gherkin
Given 사용자가 발행 일시를 "2026-02-15 09:00"로 설정했고
When 예약 등록 버튼을 클릭하면
Then 예약 목록에 해당 항목이 추가되어야 한다
And 예약 상태가 "대기중"으로 표시되어야 한다
```

### 시나리오 2: 예약 실행

```gherkin
Given 현재 시간이 예약 시간에 도달했고
When 스케줄러가 실행되면
Then 자동으로 발행이 수행되어야 한다
And 예약 상태가 "완료"로 변경되어야 한다
And 발행 이력에 기록되어야 한다
```

### 시나리오 3: 예약 취소

```gherkin
Given 예약된 항목이 있고
When 취소 버튼을 클릭하면
Then 예약이 취소되어야 한다
And 예약 목록에서 제거되어야 한다
```

---

## AC-010 - 발행 이력 조회

**요구사항 ID**: G-SFR-HIST-001, G-SFR-HIST-002

### 시나리오 1: 이력 목록 조회

```gherkin
Given 발행된 글이 10개 이상 있고
When 발행 이력 페이지에 접근하면
Then 최근 발행 순으로 목록이 표시되어야 한다
And 페이지네이션이 적용되어야 한다
```

### 시나리오 2: 플랫폼별 필터링

```gherkin
Given 발행 이력 목록이 표시되고
When "네이버만" 필터를 선택하면
Then 네이버 블로그 발행 이력만 표시되어야 한다
```

---

## 테스트 체크리스트

> TDD 사이클: RED → GREEN → REFACTOR

### G-SFR-AUTH-001 테스트 (네이버 OAuth)

- [ ] 단위 테스트: OAuth URL 생성 (RED)
- [ ] 단위 테스트: 콜백 처리 (RED)
- [ ] 단위 테스트: 토큰 저장 (RED)
- [ ] 최소 구현 (GREEN)
- [ ] 리팩토링 (REFACTOR)
- [ ] 통합 테스트: OAuth 전체 플로우
- [ ] E2E 테스트: 실제 브라우저 테스트

### G-SFR-AUTH-002 테스트 (티스토리 OAuth)

- [ ] 단위 테스트: OAuth URL 생성 (RED)
- [ ] 단위 테스트: 콜백 처리 (RED)
- [ ] 단위 테스트: 블로그 목록 조회 (RED)
- [ ] 최소 구현 (GREEN)
- [ ] 리팩토링 (REFACTOR)
- [ ] 통합 테스트: OAuth 전체 플로우

### G-SFR-AUTH-003 테스트 (토큰 갱신)

- [ ] 단위 테스트: 토큰 만료 감지 (RED)
- [ ] 단위 테스트: refresh_token으로 갱신 (RED)
- [ ] 최소 구현 (GREEN)
- [ ] 리팩토링 (REFACTOR)
- [ ] 통합 테스트: 자동 갱신 플로우

### G-SFR-EDIT-001 테스트 (마크다운 에디터)

- [ ] 단위 테스트: 마크다운 → HTML 변환 (RED)
- [ ] 단위 테스트: 코드 블록 구문 강조 (RED)
- [ ] 최소 구현 (GREEN)
- [ ] 리팩토링 (REFACTOR)
- [ ] E2E 테스트: 실시간 미리보기

### G-SFR-EDIT-003 테스트 (이미지 업로드)

- [ ] 단위 테스트: 파일 검증 (RED)
- [ ] 단위 테스트: 업로드 처리 (RED)
- [ ] 최소 구현 (GREEN)
- [ ] 리팩토링 (REFACTOR)
- [ ] 통합 테스트: 드래그앤드롭 업로드

### G-SFR-PUB-001 테스트 (네이버 발행)

- [ ] 단위 테스트: API 요청 생성 (RED)
- [ ] 단위 테스트: 응답 처리 (RED)
- [ ] Mock 테스트: API 호출 (RED)
- [ ] 최소 구현 (GREEN)
- [ ] 리팩토링 (REFACTOR)
- [ ] 통합 테스트: 발행 전체 플로우

### G-SFR-CROSS-001 테스트 (크로스포스팅)

- [ ] 단위 테스트: 동시 요청 처리 (RED)
- [ ] 단위 테스트: 부분 실패 처리 (RED)
- [ ] 최소 구현 (GREEN)
- [ ] 리팩토링 (REFACTOR)
- [ ] 통합 테스트: 다중 플랫폼 발행

### G-SFR-SCHED-001 테스트 (예약 발행)

- [ ] 단위 테스트: 예약 등록 (RED)
- [ ] 단위 테스트: 스케줄러 실행 (RED)
- [ ] 단위 테스트: 예약 취소 (RED)
- [ ] 최소 구현 (GREEN)
- [ ] 리팩토링 (REFACTOR)
- [ ] 통합 테스트: 스케줄러 동작

---

## 검증 요약

| 요구사항 | 인수 조건 | 테스트 상태 | 비고 |
|----------|----------|------------|------|
| G-SFR-AUTH-001 | AC-001 | 대기 | OAuth 네이버 |
| G-SFR-AUTH-002 | AC-002 | 대기 | OAuth 티스토리 |
| G-SFR-AUTH-003 | AC-003 | 대기 | 토큰 갱신 |
| G-SFR-AUTH-004 | AC-001 | 대기 | 연결 상태 표시 |
| G-SFR-EDIT-001 | AC-004 | 대기 | 마크다운 에디터 |
| G-SFR-EDIT-002 | AC-004 | 대기 | 실시간 미리보기 |
| G-SFR-EDIT-003 | AC-005 | 대기 | 이미지 업로드 |
| G-SFR-PUB-001 | AC-006 | 대기 | 네이버 발행 |
| G-SFR-PUB-002 | AC-007 | 대기 | 티스토리 발행 |
| G-SFR-PUB-003 | AC-006 | 대기 | URL 표시 |
| G-SFR-PUB-004 | AC-006 | 대기 | 오류 처리 |
| G-SFR-CROSS-001 | AC-008 | 대기 | 크로스포스팅 |
| G-SFR-CROSS-002 | AC-008 | 대기 | HTML 변환 |
| G-SFR-CROSS-003 | AC-008 | 대기 | 부분 실패 처리 |
| G-SFR-SCHED-001 | AC-009 | 대기 | 예약 발행 |
| G-SFR-SCHED-002 | AC-009 | 대기 | 예약 상태 |
| G-SFR-SCHED-003 | AC-009 | 대기 | 예약 취소 |
| G-SFR-HIST-001 | AC-010 | 대기 | 이력 조회 |
| G-SFR-HIST-002 | AC-010 | 대기 | 필터링 |
