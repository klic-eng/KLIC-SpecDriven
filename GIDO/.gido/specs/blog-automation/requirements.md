---
spec_id: "blog-automation"
version: "1.1.0"
status: draft
tier: core
created: "2026-02-01"
updated: "2026-02-01"
author: "Claude"
description: "네이버/티스토리 블로그 크로스포스팅 및 예약 발행 자동화 시스템"
standards:
  - "전자정부 표준프레임워크 4.2"
  - "NIA 소프트웨어 개발 보안 가이드"
  - "OWASP API Security Top 10"
related_files:
  - "src/commands/blog/mod.rs"
  - "src/commands/blog/handlers/accounts.rs"
  - "src/commands/blog/handlers/posts.rs"
  - "src/commands/blog/handlers/publish.rs"
  - "src/commands/blog/services/naver.rs"
  - "src/commands/blog/services/tistory.rs"
  - "src/commands/blog/db/schema.rs"
  - "web/src/pages/Blog/AccountsPage.tsx"
  - "web/src/pages/Blog/EditorPage.tsx"
  - "web/src/pages/Blog/PublishPage.tsx"
  - "web/src/pages/Blog/HistoryPage.tsx"
---

# 블로그 자동화 시스템 (Blog Automation System)

## 1. 개요

웹 대시보드 기반의 블로그 자동화 시스템으로, 네이버 블로그와 티스토리에 크로스포스팅 및 예약 발행 기능을 제공합니다.

### 1.1 표준 준수 (Standard Compliance)

| 표준 | 버전 | 적용 범위 |
|------|------|----------|
| 전자정부 표준프레임워크 | 4.2 | 보안, 로깅, 예외처리 |
| NIA 소프트웨어 개발 보안 가이드 | 2024 | 입력검증, 인증, 암호화 |
| OWASP API Security Top 10 | 2023 | API 보안 |
| OAuth 2.0 (RFC 6749) | - | 인증 프로토콜 |

## 2. 사용자 스토리 (User Stories)

### 2.1 페르소나

| 페르소나 | 설명 | 목표 |
|----------|------|------|
| 블로거 A | 개인 블로거, 다중 플랫폼 운영 | 한 번 작성으로 여러 플랫폼 발행 |
| 마케터 B | 기업 콘텐츠 담당자 | 예약 발행으로 일정 관리 |
| 개발자 C | 기술 블로거 | 마크다운으로 코드 포함 글 작성 |

### 2.2 User Story 목록

✅ **[US-001]** MVP - 계정 연동
> **As a** 블로거,
> **I want to** 네이버/티스토리 계정을 연동하여,
> **So that** 자동 발행 기능을 사용할 수 있다.

✅ **[US-002]** MVP - 글 작성
> **As a** 개발자,
> **I want to** 마크다운으로 글을 작성하여,
> **So that** 코드와 이미지를 쉽게 포함할 수 있다.

✅ **[US-003]** MVP - 단일 발행
> **As a** 블로거,
> **I want to** 작성한 글을 특정 플랫폼에 발행하여,
> **So that** 블로그에 글이 게시된다.

🔵 **[US-004]** Core - 크로스포스팅
> **As a** 블로거,
> **I want to** 한 번에 여러 플랫폼에 글을 발행하여,
> **So that** 시간을 절약할 수 있다.

🔵 **[US-005]** Core - 예약 발행
> **As a** 마케터,
> **I want to** 발행 일시를 예약하여,
> **So that** 콘텐츠 일정을 관리할 수 있다.

✅ **[US-006]** MVP - 발행 이력
> **As a** 블로거,
> **I want to** 발행 이력을 확인하여,
> **So that** 어떤 글이 어디에 발행되었는지 추적할 수 있다.

## 3. 기능 요구사항 (G-SFR)

### 3.1 계정 연동 (Account Integration)

✅ **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 네이버 블로그 연동을 요청하면,
THE SYSTEM **MUST** OAuth 2.0을 통해 네이버 블로그 API 인증을 수행해야 한다

**인수 조건 (GIVEN-WHEN-THEN):**
```gherkin
GIVEN 사용자가 계정 연동 페이지에 있고
WHEN "네이버 연동" 버튼을 클릭하면
THEN 네이버 OAuth 로그인 페이지로 리다이렉트되어야 한다

GIVEN 사용자가 네이버 OAuth 인증을 완료했고
WHEN 콜백 URL로 돌아오면
THEN 연결 상태가 "연결됨"으로 표시되어야 한다
```

✅ **[G-SFR-AUTH-002]** MVP
WHEN 사용자가 티스토리 연동을 요청하면,
THE SYSTEM **MUST** OAuth 2.0을 통해 티스토리 API 인증을 수행해야 한다

**인수 조건 (GIVEN-WHEN-THEN):**
```gherkin
GIVEN 사용자가 계정 연동 페이지에 있고
WHEN "티스토리 연동" 버튼을 클릭하면
THEN 티스토리 OAuth 로그인 페이지로 리다이렉트되어야 한다
```

✅ **[G-SFR-AUTH-003]** MVP
WHEN OAuth 토큰이 만료되면,
THE SYSTEM **MUST** 자동으로 토큰을 갱신해야 한다

**인수 조건 (GIVEN-WHEN-THEN):**
```gherkin
GIVEN 사용자의 access_token이 만료되었고
GIVEN refresh_token이 유효하면
WHEN API 호출이 발생하면
THEN 새로운 access_token이 발급되어야 한다
```

✅ **[G-SFR-AUTH-004]** MVP
WHEN 사용자가 연결 상태를 확인하면,
THE SYSTEM **MUST** 각 플랫폼의 연결 상태를 표시해야 한다

### 3.2 글 작성 (Post Editor)

✅ **[G-SFR-EDIT-001]** MVP
WHEN 사용자가 글을 작성하면,
THE SYSTEM **MUST** 마크다운 에디터를 제공해야 한다

**인수 조건 (GIVEN-WHEN-THEN):**
```gherkin
GIVEN 사용자가 에디터 페이지에 있고
WHEN 마크다운 문법(예: # 제목)을 입력하면
THEN 미리보기 영역에 변환된 HTML이 표시되어야 한다
```

✅ **[G-SFR-EDIT-002]** MVP
WHEN 사용자가 마크다운을 입력하면,
THE SYSTEM **MUST** 실시간 미리보기를 표시해야 한다

✅ **[G-SFR-EDIT-003]** MVP
WHEN 사용자가 이미지를 드래그앤드롭하면,
THE SYSTEM **MUST** 이미지를 업로드하고 마크다운에 삽입해야 한다

**인수 조건 (GIVEN-WHEN-THEN):**
```gherkin
GIVEN 사용자가 에디터에서 글을 작성 중이고
WHEN 이미지 파일을 에디터 영역에 드래그앤드롭하면
THEN 이미지가 업로드되고 ![](url) 형식으로 삽입되어야 한다
```

🔵 **[G-SFR-EDIT-004]** Core
WHEN 사용자가 글을 작성 중이면,
THE SYSTEM **SHOULD** 30초마다 임시 저장해야 한다

### 3.3 단일 발행 (Single Publishing)

✅ **[G-SFR-PUB-001]** MVP
WHEN 사용자가 네이버 블로그 발행을 요청하면,
THE SYSTEM **MUST** 네이버 블로그 API를 통해 글을 발행해야 한다

**인수 조건 (GIVEN-WHEN-THEN):**
```gherkin
GIVEN 사용자가 네이버 계정을 연동했고
GIVEN 글 제목과 내용을 입력했고
WHEN "네이버 발행" 버튼을 클릭하면
THEN 네이버 블로그에 글이 게시되어야 한다
AND 발행된 글의 URL이 표시되어야 한다
```

✅ **[G-SFR-PUB-002]** MVP
WHEN 사용자가 티스토리 발행을 요청하면,
THE SYSTEM **MUST** 티스토리 API를 통해 글을 발행해야 한다

✅ **[G-SFR-PUB-003]** MVP
WHEN 발행이 완료되면,
THE SYSTEM **MUST** 발행된 글의 URL을 표시해야 한다

✅ **[G-SFR-PUB-004]** MVP
WHEN 발행이 실패하면,
THE SYSTEM **MUST** 오류 메시지를 표시하고 재시도 옵션을 제공해야 한다

**인수 조건 (GIVEN-WHEN-THEN):**
```gherkin
GIVEN 발행 요청이 실패했고
WHEN 오류 응답을 받으면
THEN 사용자에게 오류 메시지를 표시해야 한다
AND "재시도" 버튼을 제공해야 한다
```

### 3.4 크로스포스팅 (Cross-Posting)

🔵 **[G-SFR-CROSS-001]** Core
WHEN 사용자가 크로스포스팅을 요청하면,
THE SYSTEM **SHOULD** 선택된 모든 플랫폼에 동시에 글을 발행해야 한다

**인수 조건 (GIVEN-WHEN-THEN):**
```gherkin
GIVEN 사용자가 네이버와 티스토리를 모두 선택했고
WHEN "크로스포스팅" 버튼을 클릭하면
THEN 두 플랫폼에 동시에 발행 요청이 전송되어야 한다
AND 각 플랫폼별 발행 결과가 표시되어야 한다
```

🔵 **[G-SFR-CROSS-002]** Core
WHEN 크로스포스팅 시,
THE SYSTEM **SHOULD** 각 플랫폼에 맞게 마크다운을 HTML로 변환해야 한다

🔵 **[G-SFR-CROSS-003]** Core
WHEN 일부 플랫폼에서 발행이 실패하면,
THE SYSTEM **SHOULD** 성공한 플랫폼과 실패한 플랫폼을 구분하여 표시해야 한다

### 3.5 예약 발행 (Scheduled Publishing)

🔵 **[G-SFR-SCHED-001]** Core
WHEN 사용자가 예약 발행을 설정하면,
THE SYSTEM **SHOULD** 지정된 일시에 자동으로 글을 발행해야 한다

**인수 조건 (GIVEN-WHEN-THEN):**
```gherkin
GIVEN 사용자가 발행 일시를 "2026-02-15 09:00"로 설정했고
WHEN 예약 등록 버튼을 클릭하면
THEN 예약 목록에 해당 항목이 추가되어야 한다

GIVEN 현재 시간이 예약 시간에 도달했고
WHEN 스케줄러가 실행되면
THEN 자동으로 발행이 수행되어야 한다
```

🔵 **[G-SFR-SCHED-002]** Core
WHEN 예약이 등록되면,
THE SYSTEM **SHOULD** 예약 큐에 추가하고 상태를 표시해야 한다

🔵 **[G-SFR-SCHED-003]** Core
WHEN 사용자가 예약을 취소하면,
THE SYSTEM **SHOULD** 예약 큐에서 제거해야 한다

### 3.6 발행 이력 (Publishing History)

✅ **[G-SFR-HIST-001]** MVP
WHEN 사용자가 발행 이력을 조회하면,
THE SYSTEM **MUST** 발행된 글 목록을 표시해야 한다

✅ **[G-SFR-HIST-002]** MVP
WHEN 사용자가 플랫폼별 필터를 적용하면,
THE SYSTEM **MUST** 해당 플랫폼의 글만 표시해야 한다

🔵 **[G-SFR-HIST-003]** Core
WHEN 사용자가 발행된 글을 선택하면,
THE SYSTEM **SHOULD** 발행 상세 정보(URL, 일시, 상태)를 표시해야 한다

## 4. 데이터 요구사항 (G-DAR)

✅ **[G-DAR-001]** MVP
THE SYSTEM **MUST** 블로그 계정 정보(토큰, 블로그 ID)를 안전하게 저장해야 한다
- NIA 보안 가이드: 중요 정보 암호화 저장 (AES-256)

✅ **[G-DAR-002]** MVP
THE SYSTEM **MUST** 발행된 글의 메타데이터(제목, URL, 발행일시, 플랫폼)를 저장해야 한다

🔵 **[G-DAR-003]** Core
THE SYSTEM **SHOULD** 예약 발행 큐를 영속적으로 저장해야 한다

## 5. 인터페이스 요구사항 (G-INR)

✅ **[G-INR-001]** MVP
THE SYSTEM **MUST** 네이버 블로그 API (v3)와 연동해야 한다
- 표준: REST API, JSON 응답

✅ **[G-INR-002]** MVP
THE SYSTEM **MUST** 티스토리 API (v1)와 연동해야 한다
- 표준: REST API, JSON 응답

✅ **[G-INR-003]** MVP
THE SYSTEM **MUST** GIDO 웹 대시보드 (/blog 경로)에 통합되어야 한다

## 6. 보안 요구사항 (G-SER)

✅ **[G-SER-001]** MVP
THE SYSTEM **MUST** OAuth 토큰을 암호화하여 저장해야 한다
- NIA 보안 가이드: 암호화 알고리즘 AES-256-GCM 사용

✅ **[G-SER-002]** MVP
THE SYSTEM **MUST** API 키를 환경변수로 관리해야 한다 (K-SEC-001)

✅ **[G-SER-003]** MVP
THE SYSTEM **MUST** OWASP API Security Top 10을 준수해야 한다
- API1: Broken Object Level Authorization 방지
- API2: Broken Authentication 방지
- API3: Excessive Data Exposure 방지

✅ **[G-SER-004]** MVP
THE SYSTEM **MUST** 입력값 검증을 수행해야 한다
- NIA 보안 가이드: SQL Injection, XSS 방지

## 7. 성능 요구사항 (G-PER)

🔵 **[G-PER-001]** Core
THE SYSTEM **SHOULD** 크로스포스팅 시 각 플랫폼에 5초 이내에 발행을 시작해야 한다

🔵 **[G-PER-002]** Core
THE SYSTEM **SHOULD** 예약 발행 시 지정 시간 ±1분 이내에 발행해야 한다

## 8. 헌법 준수 (G-COR)

✅ **[G-COR-CONST-001]** MVP
THE SYSTEM **MUST** K-TDD-001 (테스트 우선)을 준수해야 한다

✅ **[G-COR-CONST-002]** MVP
THE SYSTEM **MUST** K-SEC-001 (시크릿 하드코딩 금지)을 준수해야 한다

✅ **[G-COR-CONST-003]** MVP
THE SYSTEM **MUST** K-SPEC-001 (스펙 기반 구현)을 준수해야 한다

## 9. 테스트 요구사항 (G-TER)

### 9.1 TDD 체크리스트

✅ **[G-TER-001]** MVP
THE SYSTEM **MUST** 단위 테스트 커버리지 80% 이상을 달성해야 한다

**TDD 사이클:**
```
RED    → 실패하는 테스트 작성
GREEN  → 테스트 통과하는 최소 코드 작성
REFACTOR → 코드 품질 개선
```

✅ **[G-TER-002]** MVP
THE SYSTEM **MUST** 각 API 엔드포인트에 대한 통합 테스트를 포함해야 한다

✅ **[G-TER-003]** MVP
THE SYSTEM **MUST** OAuth 플로우에 대한 E2E 테스트를 포함해야 한다

### 9.2 테스트 케이스 매핑

| 요구사항 ID | 테스트 유형 | 테스트 케이스 |
|-------------|-------------|---------------|
| G-SFR-AUTH-001 | Unit, Integration | OAuth 인증 흐름 테스트 |
| G-SFR-AUTH-003 | Unit | 토큰 갱신 로직 테스트 |
| G-SFR-EDIT-001 | Unit, E2E | 마크다운 렌더링 테스트 |
| G-SFR-PUB-001 | Integration | 네이버 API 발행 테스트 |
| G-SFR-PUB-002 | Integration | 티스토리 API 발행 테스트 |
| G-SFR-CROSS-001 | Integration | 크로스포스팅 동시 발행 테스트 |
| G-SFR-SCHED-001 | Unit, Integration | 스케줄러 동작 테스트 |

## 10. 검증 기준

### MVP 완료 조건
- [ ] 네이버/티스토리 OAuth 연동 성공
- [ ] 마크다운 에디터로 글 작성 가능
- [ ] 단일 플랫폼 발행 성공
- [ ] 발행 이력 조회 가능
- [ ] 단위 테스트 커버리지 80% 이상
- [ ] 보안 요구사항 (G-SER-*) 충족

### Core 완료 조건
- [ ] 크로스포스팅 동작 확인
- [ ] 예약 발행 동작 확인
- [ ] 임시 저장 동작 확인
- [ ] 통합 테스트 통과

## 11. 용어 정의

| 용어 | 정의 |
|------|------|
| 크로스포스팅 | 하나의 글을 여러 블로그 플랫폼에 동시 발행 |
| 예약 발행 | 지정된 일시에 자동으로 글을 발행 |
| OAuth 2.0 | RFC 6749 표준 인증 프로토콜 |
| TDD | Test-Driven Development, 테스트 주도 개발 |

## 12. 참고 문서

- [전자정부 표준프레임워크 4.2](https://www.egovframe.go.kr/)
- [NIA 소프트웨어 개발 보안 가이드](https://www.nia.or.kr/)
- [OWASP API Security Top 10](https://owasp.org/www-project-api-security/)
- [네이버 블로그 API 문서](https://developers.naver.com/docs/blog/)
- [티스토리 API 문서](https://tistory.github.io/document-tistory-apis/)

---

## 13. 이해관계자 피드백

### 검토 상태

| 역할 | 검토자 | 상태 | 일자 |
|------|--------|------|------|
| PM | - | 대기 | - |
| 개발팀 | - | 대기 | - |
| QA | - | 대기 | - |
| 보안팀 | - | 대기 | - |

### 피드백 이력

<!-- 피드백 내용을 여기에 기록하세요 -->

| 일자 | 검토자 | 피드백 내용 | 조치 사항 | 상태 |
|------|--------|------------|----------|------|
| - | - | - | - | - |

### 승인 기록

- [ ] PM 승인
- [ ] 개발팀 리뷰 완료
- [ ] 보안팀 검토 완료
- [ ] QA 검토 완료
- [ ] 최종 승인
