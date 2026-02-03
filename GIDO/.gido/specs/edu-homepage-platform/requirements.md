# 교육기관 홈페이지 플랫폼

---
spec_id: "edu-homepage-platform"
version: "1.0.0"
title: "교육기관 홈페이지 플랫폼"
title_en: "Educational Institution Homepage Platform"
status: draft
priority: high
tier: MVP
created_at: "2026-01-27"
updated_at: "2026-01-27"

# 자동화용 요구사항 테이블
requirements:
  functional:
    - { id: G-SFR-001, tier: MVP, priority: MUST, status: pending, desc: "사용자 로그인/로그아웃" }
    - { id: G-SFR-002, tier: MVP, priority: MUST, status: pending, desc: "회원 CRUD 관리" }
    - { id: G-SFR-003, tier: MVP, priority: MUST, status: pending, desc: "권한 기반 접근 제어" }
    - { id: G-SFR-004, tier: MVP, priority: MUST, status: pending, desc: "메뉴 트리 관리" }
    - { id: G-SFR-005, tier: MVP, priority: MUST, status: pending, desc: "게시판 CRUD" }
    - { id: G-SFR-006, tier: MVP, priority: MUST, status: pending, desc: "게시글 CRUD" }
    - { id: G-SFR-007, tier: Core, priority: SHOULD, status: pending, desc: "콘텐츠 관리" }
    - { id: G-SFR-008, tier: Core, priority: SHOULD, status: pending, desc: "파일 업로드/다운로드" }
    - { id: G-SFR-009, tier: Core, priority: SHOULD, status: pending, desc: "팝업/배너 관리" }
    - { id: G-SFR-010, tier: Product, priority: MAY, status: pending, desc: "위젯 시스템" }
    - { id: G-SFR-011, tier: Product, priority: MAY, status: pending, desc: "통계 대시보드" }
  interface:
    - { id: G-INR-001, tier: MVP, priority: MUST, status: pending, desc: "RESTful API" }
    - { id: G-INR-002, tier: MVP, priority: MUST, status: pending, desc: "관리자 웹 UI" }
    - { id: G-INR-003, tier: MVP, priority: MUST, status: pending, desc: "사용자 웹 UI" }
  data:
    - { id: G-DAR-001, tier: MVP, priority: MUST, status: pending, desc: "회원 데이터 모델" }
    - { id: G-DAR-002, tier: MVP, priority: MUST, status: pending, desc: "권한 데이터 모델" }
    - { id: G-DAR-003, tier: MVP, priority: MUST, status: pending, desc: "게시판/게시글 모델" }
  performance:
    - { id: G-PRR-001, tier: MVP, priority: MUST, status: pending, desc: "응답시간 200ms 이하" }
  security:
    - { id: G-SER-001, tier: MVP, priority: MUST, status: pending, desc: "JWT 인증" }
    - { id: G-SER-002, tier: MVP, priority: MUST, status: pending, desc: "비밀번호 암호화" }
    - { id: G-SER-003, tier: MVP, priority: MUST, status: pending, desc: "RBAC 권한 체계" }
  constitution:
    - { id: G-COR-CONST-001, tier: MVP, priority: MUST, status: pending, desc: "GIDO 헌법 준수" }
  ai_compliance:
    - { id: G-AIC-001, tier: MVP, priority: MUST, status: pending, desc: "AI 기본법 준수" }

# 메타데이터
tags: [education, homepage, migration, legacy]
estimation:
  complexity: "high"
  scope: "large"
quality_gates:
  test_coverage: 80
  lint_pass: true
related_files:
  - "src/main/java/egovframework/edu/"
  - "src/main/webapp/"
  - "frontend/"
dependencies: []
legacy_source: "klic-nforu-v3"
---

## 1. 개요

### 1.1 배경

KLIC nForU v3.3 레거시 시스템을 현대적인 기술 스택으로 마이그레이션한다.
- **원본 시스템**: eGovFrame 3.x (Spring MVC) + Oracle
- **신규 시스템**: eGovFrame 5.0.0 + Spring Boot 3.x + React 19 + PostgreSQL/Tibero

### 1.2 목표

- 레거시 68개 모듈의 핵심 기능 마이그레이션
- 현대적인 UX/UI 제공
- 클라우드 네이티브 아키텍처
- 멀티테넌트 지원 (여러 학교 동시 운영)

### 1.3 기술 스택

- **Backend**: eGovFramework 5.0.0 + Spring Boot 3.x (Java 17+)
- **Frontend**: React 19 + Tailwind CSS
- **Database**: PostgreSQL / Tibero (선택)
- **Auth**: Spring Security + JWT
- **Storage**: S3 / NAS (선택)

### 1.4 마이그레이션 Phase

| Phase | 기능 | 기간 |
|-------|------|------|
| Phase 1 | 인증/권한 | 2주 |
| Phase 2 | 콘텐츠 관리 | 3주 |
| Phase 3 | 부가 기능 | 2주 |
| Phase 4 | 관리/운영 | 2주 |

---

## 2. 기능 요구사항 (G-SFR-*)

### 2.1 인증/권한 (Phase 1)

🟢 **[G-SFR-001]** MVP
WHEN 사용자가 로그인을 요청하면
THE SYSTEM **MUST** ID/비밀번호를 검증하고 JWT 토큰을 발급해야 한다
- 로그인 실패 5회 시 계정 잠금
- 비밀번호 SHA256 + Salt 암호화

🟢 **[G-SFR-002]** MVP
WHEN 관리자가 회원 관리 기능에 접근하면
THE SYSTEM **MUST** 회원 CRUD 기능을 제공해야 한다
- 회원 등록/조회/수정/삭제
- 회원 승인/반려
- 비밀번호 초기화
- 계정 잠금 해제

🟢 **[G-SFR-003]** MVP
WHEN 사용자가 리소스에 접근하면
THE SYSTEM **MUST** RBAC 기반 권한을 검증해야 한다
- 역할: 총관리자, 관리자, 일반사용자
- 메뉴별 접근 권한 설정

### 2.2 콘텐츠 관리 (Phase 2)

🟢 **[G-SFR-004]** MVP
WHEN 관리자가 메뉴를 관리하면
THE SYSTEM **MUST** 트리 구조의 메뉴 CRUD를 제공해야 한다
- 메뉴 순서 변경 (드래그앤드롭)
- 메뉴별 접근 권한 설정
- 메뉴 표시/숨김

🟢 **[G-SFR-005]** MVP
WHEN 관리자가 게시판을 관리하면
THE SYSTEM **MUST** 게시판 CRUD를 제공해야 한다
- 게시판 유형: 일반, 갤러리, FAQ, QnA
- 게시판별 권한 설정

🟢 **[G-SFR-006]** MVP
WHEN 사용자가 게시글을 작성하면
THE SYSTEM **MUST** 게시글 CRUD를 제공해야 한다
- 에디터 (WYSIWYG)
- 파일 첨부
- 댓글 (선택)

🔵 **[G-SFR-007]** Core
WHEN 관리자가 콘텐츠를 관리하면
THE SYSTEM **SHOULD** 페이지 콘텐츠 편집 기능을 제공해야 한다

🔵 **[G-SFR-008]** Core
WHEN 사용자가 파일을 업로드하면
THE SYSTEM **SHOULD** 파일을 스토리지에 저장하고 URL을 반환해야 한다
- 스토리지: S3 또는 NAS (설정으로 선택)
- 이미지 리사이징
- 악성코드 검사
- 최대 파일 크기: 100MB

### 2.3 부가 기능 (Phase 3)

🔵 **[G-SFR-009]** Core
WHEN 관리자가 팝업/배너를 관리하면
THE SYSTEM **SHOULD** 노출 기간/위치를 설정할 수 있어야 한다

🟡 **[G-SFR-010]** Product
WHEN 사용자가 메인 페이지에 접근하면
THE SYSTEM **MAY** 위젯 기반 레이아웃을 제공할 수 있다
- 공지사항, 일정, 급식 위젯

🟡 **[G-SFR-011]** Product
WHEN 관리자가 통계를 조회하면
THE SYSTEM **MAY** 방문자/게시글 통계를 제공할 수 있다

---

## 3. 인터페이스 요구사항 (G-INR-*)

### 3.1 API 인터페이스

🟢 **[G-INR-001]** MVP
THE SYSTEM **MUST** RESTful API를 제공해야 한다

| Method | Endpoint | 설명 |
|--------|----------|------|
| POST | `/api/v1/auth/login.do` | 로그인 |
| POST | `/api/v1/auth/logout.do` | 로그아웃 |
| POST | `/api/v1/auth/refresh.do` | 토큰 갱신 |
| GET | `/api/v1/mber/selectMberList.do` | 회원 목록 |
| POST | `/api/v1/mber/insertMber.do` | 회원 등록 |
| GET | `/api/v1/mber/selectMber.do` | 회원 상세 |
| PUT | `/api/v1/mber/updateMber.do` | 회원 수정 |
| DELETE | `/api/v1/mber/deleteMber.do` | 회원 삭제 |
| GET | `/api/v1/bbs/selectBbsList.do` | 게시판 목록 |
| GET | `/api/v1/ntt/selectNttList.do` | 게시글 목록 |
| POST | `/api/v1/ntt/insertNtt.do` | 게시글 작성 |
| GET | `/api/v1/menu/selectMenuList.do` | 메뉴 트리 |

### 3.2 웹 인터페이스

🟢 **[G-INR-002]** MVP
THE SYSTEM **MUST** React 19 기반 관리자용 웹 UI를 제공해야 한다
- 반응형 디자인 (Tailwind CSS)
- 다크모드 지원
- Vite 빌드 시스템

🟢 **[G-INR-003]** MVP
THE SYSTEM **MUST** React 19 기반 사용자용 웹 UI를 제공해야 한다
- 학교별 테마 커스터마이징
- SSR 또는 CSR 선택 가능

---

## 4. 데이터 요구사항 (G-DAR-*)

### 4.1 회원 데이터

🟢 **[G-DAR-001]** MVP
```yaml
COMTN_MBER (회원):
  MBER_ID: varchar(20) (PK)
  PASSWORD: varchar(200)
  PW_SALT: varchar(100)
  MBER_NM: varchar(50)
  MBER_EMAIL: varchar(100)
  MBTLNUM: varchar(20)
  MBER_STTUS: varchar(10) # 승인대기/정상/탈퇴
  LOGIN_FAIL_CNT: int (default: 0)
  FRST_REGIST_DT: datetime
  LAST_UPDT_DT: datetime
```

### 4.2 권한 데이터

🟢 **[G-DAR-002]** MVP
```yaml
COMTN_AUTHOR (권한):
  AUTHOR_CODE: varchar(30) (PK)
  AUTHOR_NM: varchar(60)
  AUTHOR_DC: varchar(200)
  AUTHOR_CREAT_DE: varchar(20)

COMTN_MBER_AUTHOR (회원-권한):
  MBER_ID: varchar(20) (FK)
  AUTHOR_CODE: varchar(30) (FK)
```

### 4.3 게시판/게시글 데이터

🟢 **[G-DAR-003]** MVP
```yaml
COMTN_BBS (게시판):
  BBS_ID: varchar(20) (PK)
  BBS_NM: varchar(100)
  BBS_TY_CODE: varchar(10) # 일반/갤러리/FAQ/QnA
  BBS_ATTRB: varchar(10)
  USE_AT: char(1)

COMTN_NTT (게시글):
  NTT_ID: bigint (PK)
  BBS_ID: varchar(20) (FK)
  NTT_SJ: varchar(200)
  NTT_CN: clob/text
  RDCNT: int
  WRTER_ID: varchar(20) (FK)
  FRST_REGIST_DT: datetime
  LAST_UPDT_DT: datetime
```

---

## 5. 성능 요구사항 (G-PRR-*)

🟢 **[G-PRR-001]** MVP
THE SYSTEM **MUST** 다음 성능 기준을 충족해야 한다
- API 응답 시간: < 200ms (p95)
- 페이지 로딩: < 3초
- 동시 접속: 1,000명 이상

---

## 6. 보안 요구사항 (G-SER-*)

🟢 **[G-SER-001]** MVP
THE SYSTEM **MUST** Spring Security + JWT 기반 인증을 구현해야 한다
- Access Token: 15분
- Refresh Token: 7일
- eGovFrame 표준 보안 정책 준수

🟢 **[G-SER-002]** MVP
THE SYSTEM **MUST** 비밀번호를 bcrypt 또는 SHA-256 + Salt로 암호화해야 한다

🟢 **[G-SER-003]** MVP
THE SYSTEM **MUST** RBAC 기반 권한 체계를 구현해야 한다

---

## 7. 헌법 준수 요구사항 (G-COR-CONST-*)

🟢 **[G-COR-CONST-001]** MVP
THE SYSTEM **MUST** GIDO 헌법의 다음 규칙을 준수해야 한다
- K-TDD-001: 프로덕션 코드 전 테스트 작성
- K-SPEC-001: 스펙에 없는 기능 구현 금지
- K-SEC-001: 하드코딩된 시크릿 금지

🟢 **[G-COR-CONST-002]** MVP
THE SYSTEM **MUST** 한국 AI 기본법의 다음 요구사항을 준수해야 한다
- 개인정보 보호
- 고영향 AI 시스템 관리 (해당 시)
- 투명성 확보

---

## 8. AI 준법성 요구사항 (G-AIC-*)

🟢 **[G-AIC-001]** MVP
THE SYSTEM **MUST** 한국 AI 기본법의 다음 요구사항을 준수해야 한다
- 개인정보 보호
- 고영향 AI 시스템 관리 (해당 시)
- 투명성 확보
- AI 이용자의 권리 보장

---

## 9. 용어 정의

| 용어 | 정의 |
|------|------|
| 회원 | 시스템에 가입한 사용자 |
| 관리자 | 관리 권한을 가진 회원 |
| 게시판 | 게시글을 분류하는 단위 |
| 메뉴 | 사이트 네비게이션 항목 |
| 멀티테넌트 | 여러 학교가 하나의 시스템 공유 |

---

## 10. 레거시 참조

- **원본 시스템**: KLIC nForU v3.3
- **정제 스펙 위치**: `.specs/legacy/klic-nforu-v3/refined/`
- **핵심 모듈**: co-login, ap-member, ap-authority, ap-board, ap-menu
