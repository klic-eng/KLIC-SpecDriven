# Phase 2: 콘텐츠 관리 시스템

---
spec_id: "edu-homepage-platform/phase-2-content"
version: "1.0.0"
title: "콘텐츠 관리 시스템"
title_en: "Content Management System"
status: draft
priority: high
tier: MVP
created_at: "2026-01-27"
updated_at: "2026-01-27"
parent_spec: "edu-homepage-platform"
phase: 2
duration: "3주"

# 자동화용 요구사항 테이블
requirements:
  functional:
    # 메뉴 관리
    - { id: G-SFR-MN-001, tier: MVP, priority: MUST, status: pending, desc: "메뉴 목록 트리 조회" }
    - { id: G-SFR-MN-002, tier: MVP, priority: MUST, status: pending, desc: "메뉴 등록" }
    - { id: G-SFR-MN-003, tier: MVP, priority: MUST, status: pending, desc: "메뉴 수정" }
    - { id: G-SFR-MN-004, tier: MVP, priority: MUST, status: pending, desc: "메뉴 삭제" }
    - { id: G-SFR-MN-005, tier: MVP, priority: MUST, status: pending, desc: "메뉴 순서 변경" }
    - { id: G-SFR-MN-006, tier: Core, priority: SHOULD, status: pending, desc: "메뉴별 권한 설정" }
    - { id: G-SFR-MN-007, tier: Core, priority: SHOULD, status: pending, desc: "메뉴 표시/숨김" }
    # 게시판 관리
    - { id: G-SFR-BB-001, tier: MVP, priority: MUST, status: pending, desc: "게시판 목록 조회" }
    - { id: G-SFR-BB-002, tier: MVP, priority: MUST, status: pending, desc: "게시판 등록" }
    - { id: G-SFR-BB-003, tier: MVP, priority: MUST, status: pending, desc: "게시판 수정" }
    - { id: G-SFR-BB-004, tier: MVP, priority: MUST, status: pending, desc: "게시판 삭제" }
    - { id: G-SFR-BB-005, tier: MVP, priority: MUST, status: pending, desc: "게시판 유형 설정" }
    - { id: G-SFR-BB-006, tier: Core, priority: SHOULD, status: pending, desc: "게시판별 권한 설정" }
    # 게시글 관리
    - { id: G-SFR-NT-001, tier: MVP, priority: MUST, status: pending, desc: "게시글 목록 조회" }
    - { id: G-SFR-NT-002, tier: MVP, priority: MUST, status: pending, desc: "게시글 상세 조회" }
    - { id: G-SFR-NT-003, tier: MVP, priority: MUST, status: pending, desc: "게시글 작성" }
    - { id: G-SFR-NT-004, tier: MVP, priority: MUST, status: pending, desc: "게시글 수정" }
    - { id: G-SFR-NT-005, tier: MVP, priority: MUST, status: pending, desc: "게시글 삭제" }
    - { id: G-SFR-NT-006, tier: MVP, priority: MUST, status: pending, desc: "WYSIWYG 에디터" }
    - { id: G-SFR-NT-007, tier: Core, priority: SHOULD, status: pending, desc: "댓글 기능" }
    - { id: G-SFR-NT-008, tier: Core, priority: SHOULD, status: pending, desc: "공지사항 상단 고정" }
    # 파일 관리
    - { id: G-SFR-FL-001, tier: MVP, priority: MUST, status: pending, desc: "파일 업로드" }
    - { id: G-SFR-FL-002, tier: MVP, priority: MUST, status: pending, desc: "파일 다운로드" }
    - { id: G-SFR-FL-003, tier: Core, priority: SHOULD, status: pending, desc: "이미지 리사이징" }
    - { id: G-SFR-FL-004, tier: Core, priority: SHOULD, status: pending, desc: "파일 유형 검증" }
    - { id: G-SFR-FL-005, tier: Product, priority: MAY, status: pending, desc: "악성코드 검사" }
  interface:
    - { id: G-INR-001, tier: MVP, priority: MUST, status: pending, desc: "메뉴관리 REST API" }
    - { id: G-INR-002, tier: MVP, priority: MUST, status: pending, desc: "게시판관리 REST API" }
    - { id: G-INR-003, tier: MVP, priority: MUST, status: pending, desc: "게시글 REST API" }
    - { id: G-INR-004, tier: MVP, priority: MUST, status: pending, desc: "파일 REST API" }
    - { id: G-INR-005, tier: MVP, priority: MUST, status: pending, desc: "React 메뉴관리 UI" }
    - { id: G-INR-006, tier: MVP, priority: MUST, status: pending, desc: "React 게시판 UI" }
    - { id: G-INR-007, tier: MVP, priority: MUST, status: pending, desc: "React 게시글 UI" }
  data:
    - { id: G-DAR-001, tier: MVP, priority: MUST, status: pending, desc: "메뉴 테이블" }
    - { id: G-DAR-002, tier: MVP, priority: MUST, status: pending, desc: "게시판 테이블" }
    - { id: G-DAR-003, tier: MVP, priority: MUST, status: pending, desc: "게시글 테이블" }
    - { id: G-DAR-004, tier: MVP, priority: MUST, status: pending, desc: "파일 테이블" }
    - { id: G-DAR-005, tier: Core, priority: SHOULD, status: pending, desc: "댓글 테이블" }
  security:
    - { id: G-SER-001, tier: MVP, priority: MUST, status: pending, desc: "게시판 접근 권한 검증" }
    - { id: G-SER-002, tier: MVP, priority: MUST, status: pending, desc: "파일 업로드 검증" }
    - { id: G-SER-003, tier: MVP, priority: MUST, status: pending, desc: "XSS 방지" }
    - { id: G-SER-004, tier: Core, priority: SHOULD, status: pending, desc: "CSRF 방지" }
  constitution:
    - { id: G-COR-CONST-001, tier: MVP, priority: MUST, status: pending, desc: "TDD 준수" }
    - { id: G-COR-CONST-002, tier: MVP, priority: MUST, status: pending, desc: "시크릿 하드코딩 금지" }

tags: [menu, board, post, file, content, phase-2]
estimation:
  complexity: "high"
  scope: "large"
quality_gates:
  test_coverage: 80
  lint_pass: true
related_files:
  - "src/main/java/egovframework/edu/menu/"
  - "src/main/java/egovframework/edu/board/"
  - "src/main/java/egovframework/edu/post/"
  - "src/main/java/egovframework/edu/file/"
  - "frontend/src/pages/admin/menu/"
  - "frontend/src/pages/board/"
dependencies:
  - "edu-homepage-platform/phase-1-auth"
legacy_refs:
  - ".specs/legacy/klic-nforu-v3/refined/ap-menu.md"
  - ".specs/legacy/klic-nforu-v3/refined/ap-board.md"
---

## 1. 개요

### 1.1 목적

교육기관 홈페이지 플랫폼의 콘텐츠 관리 시스템을 구축한다.
- 레거시 KLIC nForU v3.3의 ap-menu, ap-board 모듈 마이그레이션
- 트리 구조 메뉴 관리
- 다양한 유형의 게시판 시스템

### 1.2 범위

| 모듈 | 레거시 | 신규 | 기능 |
|------|--------|------|------|
| 메뉴 | ap-menu | menu-service | 트리 구조 메뉴 CRUD |
| 게시판 | ap-board | board-service | 게시판 유형별 관리 |
| 게시글 | ap-board | post-service | 게시글 CRUD, 에디터 |
| 파일 | - | file-service | 파일 업로드/다운로드 |

### 1.3 기술 스택

- **Backend**: eGovFramework 5.0.0 + Spring Boot 3.x
- **Frontend**: React 19 + TipTap Editor + Zustand
- **Database**: PostgreSQL 15+ / Tibero 7
- **Storage**: Local / S3 / NAS (설정 선택)

---

## 2. 기능 요구사항

### 2.1 메뉴 관리 (G-SFR-MN-*)

#### 2.1.1 메뉴 트리 조회

🟢 **[G-SFR-MN-001]** MVP
WHEN 관리자가 메뉴 관리 페이지에 접근하면
THE SYSTEM **MUST** 트리 구조의 메뉴 목록을 표시해야 한다

```
메인 메뉴
├── 학교소개
│   ├── 인사말
│   ├── 연혁
│   └── 조직도
├── 학사안내
│   ├── 학과소개
│   └── 교육과정
└── 게시판
    ├── 공지사항
    └── 자유게시판
```

- 최대 3depth 지원
- 드래그앤드롭 순서 변경

#### 2.1.2 메뉴 CRUD

🟢 **[G-SFR-MN-002]** MVP
WHEN 관리자가 메뉴 등록을 요청하면
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다

| 필드 | 필수 | 검증 |
|------|------|------|
| MENU_NM | ✅ | 2-50자 |
| MENU_URL | - | URL 형식 또는 빈값 |
| UPPER_MENU_ID | - | 상위 메뉴 (없으면 루트) |
| MENU_ORDR | ✅ | 정수 |
| USE_AT | ✅ | Y/N |
| MENU_TY | ✅ | LINK/BOARD/PAGE |

🟢 **[G-SFR-MN-003]** MVP
WHEN 관리자가 메뉴 수정을 요청하면
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-MN-004]** MVP
WHEN 관리자가 메뉴 삭제를 요청하면
THE SYSTEM **MUST** 하위 메뉴가 없을 때만 삭제해야 한다
- 하위 메뉴 존재 시: 오류 반환
- 삭제 확인 모달 표시

#### 2.1.3 메뉴 순서/권한

🟢 **[G-SFR-MN-005]** MVP
WHEN 관리자가 메뉴 순서를 변경하면
THE SYSTEM **MUST** 드래그앤드롭으로 순서를 조정해야 한다
- 같은 레벨 내에서만 이동
- 부모 메뉴 변경 가능

🔵 **[G-SFR-MN-006]** Core
WHEN 관리자가 메뉴별 권한을 설정하면
THE SYSTEM **SHOULD** 권한 매핑을 저장해야 한다
- 메뉴 접근 권한 (전체공개/로그인/관리자)
- URL 패턴 기반 제어

🔵 **[G-SFR-MN-007]** Core
WHEN 관리자가 메뉴 표시/숨김을 설정하면
THE SYSTEM **SHOULD** USE_AT 값을 변경해야 한다
- N: 메뉴 숨김 (URL 직접 접근은 가능)

---

### 2.2 게시판 관리 (G-SFR-BB-*)

#### 2.2.1 게시판 목록

🟢 **[G-SFR-BB-001]** MVP
WHEN 관리자가 게시판 관리 페이지에 접근하면
THE SYSTEM **MUST** 등록된 게시판 목록을 표시해야 한다

| 필드 | 설명 | 검색 | 정렬 |
|------|------|------|------|
| BBS_ID | 게시판 ID | - | - |
| BBS_NM | 게시판명 | ✅ | ✅ |
| BBS_TY_CODE | 유형 | ✅ (필터) | - |
| NTT_CNT | 게시글 수 | - | ✅ |
| USE_AT | 사용여부 | ✅ (필터) | - |

#### 2.2.2 게시판 CRUD

🟢 **[G-SFR-BB-002]** MVP
WHEN 관리자가 게시판 등록을 요청하면
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다

| 필드 | 필수 | 검증 |
|------|------|------|
| BBS_ID | ✅ | 영문+숫자, 4-20자, 중복불가 |
| BBS_NM | ✅ | 2-100자 |
| BBS_TY_CODE | ✅ | GENERAL/GALLERY/FAQ/QNA |
| BBS_ATTRB | - | 게시판 속성 |
| USE_AT | ✅ | Y/N |
| FILE_ATCH_AT | ✅ | Y/N (첨부파일 허용) |
| REPLY_AT | ✅ | Y/N (댓글 허용) |

🟢 **[G-SFR-BB-003]** MVP
WHEN 관리자가 게시판 수정을 요청하면
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다
- 게시판 ID는 수정 불가

🟢 **[G-SFR-BB-004]** MVP
WHEN 관리자가 게시판 삭제를 요청하면
THE SYSTEM **MUST** 게시글이 없을 때만 삭제해야 한다
- 게시글 존재 시: 오류 반환 또는 논리 삭제

#### 2.2.3 게시판 설정

🟢 **[G-SFR-BB-005]** MVP
THE SYSTEM **MUST** 다음 게시판 유형을 지원해야 한다

| 유형 | 코드 | 특징 |
|------|------|------|
| 일반 | GENERAL | 기본 목록형 |
| 갤러리 | GALLERY | 썸네일 그리드 |
| FAQ | FAQ | 질문/답변 아코디언 |
| QnA | QNA | 1:1 문의 (비공개) |

🔵 **[G-SFR-BB-006]** Core
WHEN 관리자가 게시판별 권한을 설정하면
THE SYSTEM **SHOULD** 다음 권한을 설정할 수 있어야 한다
- 목록 조회 권한
- 상세 조회 권한
- 글쓰기 권한
- 수정/삭제 권한

---

### 2.3 게시글 관리 (G-SFR-NT-*)

#### 2.3.1 게시글 목록/상세

🟢 **[G-SFR-NT-001]** MVP
WHEN 사용자가 게시판에 접근하면
THE SYSTEM **MUST** 게시글 목록을 표시해야 한다

| 필드 | 설명 |
|------|------|
| NTT_NO | 글번호 |
| NTT_SJ | 제목 |
| WRTER_NM | 작성자 |
| RDCNT | 조회수 |
| FRST_REGIST_DT | 작성일 |
| 첨부 | 파일 아이콘 |

- 페이징: 기본 20건/페이지
- 검색: 제목, 내용, 작성자
- 정렬: 작성일 DESC

🟢 **[G-SFR-NT-002]** MVP
WHEN 사용자가 게시글 상세를 요청하면
THE SYSTEM **MUST** 게시글 정보를 표시해야 한다
- 제목, 작성자, 작성일, 조회수
- 본문 내용 (HTML)
- 첨부파일 목록
- 이전글/다음글 네비게이션

#### 2.3.2 게시글 CRUD

🟢 **[G-SFR-NT-003]** MVP
WHEN 사용자가 게시글 작성을 요청하면
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다

| 필드 | 필수 | 검증 |
|------|------|------|
| NTT_SJ | ✅ | 2-200자 |
| NTT_CN | ✅ | 최대 64KB |
| ATCH_FILE_ID | - | 첨부파일 그룹 ID |
| NOTICE_AT | - | Y/N (공지여부) |
| SECRET_AT | - | Y/N (비밀글) |

🟢 **[G-SFR-NT-004]** MVP
WHEN 사용자가 게시글 수정을 요청하면
THE SYSTEM **MUST** 작성자 또는 관리자만 수정 가능해야 한다

🟢 **[G-SFR-NT-005]** MVP
WHEN 사용자가 게시글 삭제를 요청하면
THE SYSTEM **MUST** 작성자 또는 관리자만 삭제 가능해야 한다
- 논리 삭제 (DEL_AT = 'Y')
- 관리자: 물리 삭제 가능

#### 2.3.3 에디터/추가 기능

🟢 **[G-SFR-NT-006]** MVP
THE SYSTEM **MUST** WYSIWYG 에디터를 제공해야 한다
- TipTap 또는 CKEditor 5 사용
- 이미지 삽입 (드래그앤드롭)
- 표, 링크, 서식

🔵 **[G-SFR-NT-007]** Core
WHEN 사용자가 댓글을 작성하면
THE SYSTEM **SHOULD** 댓글을 저장해야 한다
- 댓글 작성/수정/삭제
- 답글 (1depth)

🔵 **[G-SFR-NT-008]** Core
WHEN 관리자가 공지사항을 설정하면
THE SYSTEM **SHOULD** 상단에 고정 표시해야 한다
- 공지 게시글: 목록 상단 고정
- 공지 기간 설정 (선택)

---

### 2.4 파일 관리 (G-SFR-FL-*)

#### 2.4.1 파일 업로드

🟢 **[G-SFR-FL-001]** MVP
WHEN 사용자가 파일을 업로드하면
THE SYSTEM **MUST** 파일을 저장하고 ID를 반환해야 한다

```json
{
  "atchFileId": "FILE_202601270001",
  "files": [
    {
      "fileId": "1",
      "orignlFileNm": "document.pdf",
      "fileSize": 1048576,
      "fileMg": "application/pdf"
    }
  ]
}
```

- 최대 파일 크기: 100MB (설정 가능)
- 동시 업로드: 최대 5개
- 스토리지: Local / S3 / NAS

🟢 **[G-SFR-FL-002]** MVP
WHEN 사용자가 파일을 다운로드하면
THE SYSTEM **MUST** 파일을 스트림으로 반환해야 한다
- 다운로드 횟수 기록
- 원본 파일명 유지

#### 2.4.2 파일 처리

🔵 **[G-SFR-FL-003]** Core
WHEN 이미지 파일이 업로드되면
THE SYSTEM **SHOULD** 썸네일을 자동 생성해야 한다
- 썸네일 크기: 200x200, 400x400
- 원본 보존

🔵 **[G-SFR-FL-004]** Core
THE SYSTEM **SHOULD** 허용된 파일 유형만 업로드 가능해야 한다
- 허용: jpg, png, gif, pdf, doc, docx, xls, xlsx, ppt, pptx, hwp
- 금지: exe, bat, sh, js, php

🟡 **[G-SFR-FL-005]** Product
WHEN 파일이 업로드되면
THE SYSTEM **MAY** 악성코드 검사를 수행할 수 있다
- ClamAV 연동
- 감염 파일 자동 삭제

---

## 3. 인터페이스 요구사항

### 3.1 메뉴관리 API (G-INR-001)

🟢 **[G-INR-001]** MVP

| Method | Endpoint | 설명 | 권한 |
|--------|----------|------|------|
| GET | `/api/v1/menu/selectMenuList.do` | 메뉴 트리 | - |
| GET | `/api/v1/menu/selectMenu.do` | 메뉴 상세 | ADMIN |
| POST | `/api/v1/menu/insertMenu.do` | 메뉴 등록 | ADMIN |
| PUT | `/api/v1/menu/updateMenu.do` | 메뉴 수정 | ADMIN |
| DELETE | `/api/v1/menu/deleteMenu.do` | 메뉴 삭제 | ADMIN |
| PUT | `/api/v1/menu/updateMenuOrder.do` | 순서 변경 | ADMIN |

### 3.2 게시판관리 API (G-INR-002)

🟢 **[G-INR-002]** MVP

| Method | Endpoint | 설명 | 권한 |
|--------|----------|------|------|
| GET | `/api/v1/bbs/selectBbsList.do` | 게시판 목록 | ADMIN |
| GET | `/api/v1/bbs/selectBbs.do` | 게시판 상세 | ADMIN |
| POST | `/api/v1/bbs/insertBbs.do` | 게시판 등록 | ADMIN |
| PUT | `/api/v1/bbs/updateBbs.do` | 게시판 수정 | ADMIN |
| DELETE | `/api/v1/bbs/deleteBbs.do` | 게시판 삭제 | SUPER_ADMIN |

### 3.3 게시글 API (G-INR-003)

🟢 **[G-INR-003]** MVP

| Method | Endpoint | 설명 | 권한 |
|--------|----------|------|------|
| GET | `/api/v1/ntt/selectNttList.do` | 게시글 목록 | 게시판별 |
| GET | `/api/v1/ntt/selectNtt.do` | 게시글 상세 | 게시판별 |
| POST | `/api/v1/ntt/insertNtt.do` | 게시글 작성 | 게시판별 |
| PUT | `/api/v1/ntt/updateNtt.do` | 게시글 수정 | 작성자/ADMIN |
| DELETE | `/api/v1/ntt/deleteNtt.do` | 게시글 삭제 | 작성자/ADMIN |
| GET | `/api/v1/ntt/selectReplyList.do` | 댓글 목록 | 게시판별 |
| POST | `/api/v1/ntt/insertReply.do` | 댓글 작성 | 게시판별 |

### 3.4 파일 API (G-INR-004)

🟢 **[G-INR-004]** MVP

| Method | Endpoint | 설명 | 권한 |
|--------|----------|------|------|
| POST | `/api/v1/file/uploadFile.do` | 파일 업로드 | USER |
| GET | `/api/v1/file/downloadFile.do` | 파일 다운로드 | - |
| DELETE | `/api/v1/file/deleteFile.do` | 파일 삭제 | 작성자/ADMIN |
| GET | `/api/v1/file/selectFileList.do` | 파일 목록 | - |

### 3.5 React UI (G-INR-005, G-INR-006, G-INR-007)

🟢 **[G-INR-005]** MVP - 메뉴관리 UI

```
frontend/src/
├── pages/
│   └── admin/
│       └── menu/
│           ├── MenuListPage.tsx       # 메뉴 트리
│           └── MenuFormPage.tsx       # 메뉴 등록/수정
├── components/
│   └── admin/
│       ├── MenuTree.tsx               # 드래그앤드롭 트리
│       └── MenuForm.tsx
```

🟢 **[G-INR-006]** MVP - 게시판관리 UI

```
frontend/src/
├── pages/
│   └── admin/
│       └── board/
│           ├── BoardListPage.tsx
│           └── BoardFormPage.tsx
├── components/
│   └── admin/
│       └── BoardConfigForm.tsx
```

🟢 **[G-INR-007]** MVP - 게시글 UI

```
frontend/src/
├── pages/
│   └── board/
│       ├── BoardListPage.tsx          # 게시글 목록
│       ├── BoardViewPage.tsx          # 게시글 상세
│       └── BoardWritePage.tsx         # 게시글 작성
├── components/
│   └── board/
│       ├── PostList.tsx
│       ├── PostView.tsx
│       ├── PostEditor.tsx             # TipTap 에디터
│       ├── FileUploader.tsx
│       └── CommentList.tsx
```

---

## 4. 데이터 요구사항

### 4.1 메뉴 테이블 (G-DAR-001)

🟢 **[G-DAR-001]** MVP

```sql
CREATE TABLE COMTN_MENU (
    MENU_ID         VARCHAR(20)     PRIMARY KEY,
    MENU_NM         VARCHAR(100)    NOT NULL,
    MENU_URL        VARCHAR(500),
    UPPER_MENU_ID   VARCHAR(20),
    MENU_ORDR       INT             NOT NULL DEFAULT 0,
    MENU_DPTH       INT             NOT NULL DEFAULT 1,
    MENU_TY         VARCHAR(10)     NOT NULL DEFAULT 'LINK',  -- LINK/BOARD/PAGE
    USE_AT          CHAR(1)         NOT NULL DEFAULT 'Y',
    TARGET_AT       CHAR(1)         DEFAULT 'S',  -- S:Self, B:Blank
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    LAST_UPDT_DT    TIMESTAMP,

    CONSTRAINT FK_MENU_UPPER FOREIGN KEY (UPPER_MENU_ID) REFERENCES COMTN_MENU(MENU_ID)
);

CREATE INDEX IDX_MENU_UPPER ON COMTN_MENU(UPPER_MENU_ID);
CREATE INDEX IDX_MENU_ORDR ON COMTN_MENU(MENU_DPTH, MENU_ORDR);
```

### 4.2 게시판 테이블 (G-DAR-002)

🟢 **[G-DAR-002]** MVP

```sql
CREATE TABLE COMTN_BBS (
    BBS_ID          VARCHAR(20)     PRIMARY KEY,
    BBS_NM          VARCHAR(100)    NOT NULL,
    BBS_TY_CODE     VARCHAR(10)     NOT NULL,  -- GENERAL/GALLERY/FAQ/QNA
    BBS_ATTRB       VARCHAR(20),
    USE_AT          CHAR(1)         NOT NULL DEFAULT 'Y',
    FILE_ATCH_AT    CHAR(1)         DEFAULT 'Y',
    REPLY_AT        CHAR(1)         DEFAULT 'N',
    PAGE_SIZE       INT             DEFAULT 20,
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    LAST_UPDT_DT    TIMESTAMP
);

-- 초기 데이터
INSERT INTO COMTN_BBS VALUES ('NOTICE', '공지사항', 'GENERAL', NULL, 'Y', 'Y', 'N', 20, CURRENT_TIMESTAMP, NULL);
INSERT INTO COMTN_BBS VALUES ('FREE', '자유게시판', 'GENERAL', NULL, 'Y', 'Y', 'Y', 20, CURRENT_TIMESTAMP, NULL);
INSERT INTO COMTN_BBS VALUES ('GALLERY', '갤러리', 'GALLERY', NULL, 'Y', 'Y', 'N', 16, CURRENT_TIMESTAMP, NULL);
INSERT INTO COMTN_BBS VALUES ('FAQ', 'FAQ', 'FAQ', NULL, 'Y', 'N', 'N', 20, CURRENT_TIMESTAMP, NULL);
```

### 4.3 게시글 테이블 (G-DAR-003)

🟢 **[G-DAR-003]** MVP

```sql
CREATE TABLE COMTN_NTT (
    NTT_ID          BIGSERIAL       PRIMARY KEY,
    BBS_ID          VARCHAR(20)     NOT NULL,
    NTT_NO          INT             NOT NULL,  -- 게시판별 글번호
    NTT_SJ          VARCHAR(200)    NOT NULL,
    NTT_CN          TEXT            NOT NULL,
    WRTER_ID        VARCHAR(20)     NOT NULL,
    WRTER_NM        VARCHAR(50)     NOT NULL,
    RDCNT           INT             NOT NULL DEFAULT 0,
    NOTICE_AT       CHAR(1)         DEFAULT 'N',
    SECRET_AT       CHAR(1)         DEFAULT 'N',
    ATCH_FILE_ID    VARCHAR(20),
    DEL_AT          CHAR(1)         DEFAULT 'N',
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    LAST_UPDT_DT    TIMESTAMP,

    CONSTRAINT FK_NTT_BBS FOREIGN KEY (BBS_ID) REFERENCES COMTN_BBS(BBS_ID),
    CONSTRAINT FK_NTT_MBER FOREIGN KEY (WRTER_ID) REFERENCES COMTN_MBER(MBER_ID)
);

CREATE INDEX IDX_NTT_BBS ON COMTN_NTT(BBS_ID, DEL_AT, NTT_NO DESC);
CREATE INDEX IDX_NTT_WRTER ON COMTN_NTT(WRTER_ID);
```

### 4.4 파일 테이블 (G-DAR-004)

🟢 **[G-DAR-004]** MVP

```sql
-- 파일 그룹
CREATE TABLE COMTN_ATCH_FILE (
    ATCH_FILE_ID    VARCHAR(20)     PRIMARY KEY,
    USE_AT          CHAR(1)         DEFAULT 'Y',
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- 개별 파일
CREATE TABLE COMTN_FILE_DETAIL (
    ATCH_FILE_ID    VARCHAR(20)     NOT NULL,
    FILE_SN         INT             NOT NULL,
    FILE_STRE_NM    VARCHAR(100)    NOT NULL,  -- 저장된 파일명 (UUID)
    ORIGNL_FILE_NM  VARCHAR(200)    NOT NULL,  -- 원본 파일명
    FILE_EXTSN      VARCHAR(10),
    FILE_SIZE       BIGINT,
    FILE_MG         VARCHAR(100),  -- MIME Type
    DOWN_CNT        INT             DEFAULT 0,
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,

    PRIMARY KEY (ATCH_FILE_ID, FILE_SN),
    CONSTRAINT FK_FILE_ATCH FOREIGN KEY (ATCH_FILE_ID) REFERENCES COMTN_ATCH_FILE(ATCH_FILE_ID) ON DELETE CASCADE
);
```

### 4.5 댓글 테이블 (G-DAR-005)

🔵 **[G-DAR-005]** Core

```sql
CREATE TABLE COMTN_REPLY (
    REPLY_ID        BIGSERIAL       PRIMARY KEY,
    NTT_ID          BIGINT          NOT NULL,
    UPPER_REPLY_ID  BIGINT,  -- 답글인 경우
    REPLY_CN        VARCHAR(1000)   NOT NULL,
    WRTER_ID        VARCHAR(20)     NOT NULL,
    WRTER_NM        VARCHAR(50)     NOT NULL,
    DEL_AT          CHAR(1)         DEFAULT 'N',
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    LAST_UPDT_DT    TIMESTAMP,

    CONSTRAINT FK_REPLY_NTT FOREIGN KEY (NTT_ID) REFERENCES COMTN_NTT(NTT_ID) ON DELETE CASCADE,
    CONSTRAINT FK_REPLY_MBER FOREIGN KEY (WRTER_ID) REFERENCES COMTN_MBER(MBER_ID)
);

CREATE INDEX IDX_REPLY_NTT ON COMTN_REPLY(NTT_ID, DEL_AT);
```

---

## 5. 보안 요구사항

### 5.1 게시판 접근 권한 (G-SER-001)

🟢 **[G-SER-001]** MVP
THE SYSTEM **MUST** 게시판별 접근 권한을 검증해야 한다

```java
@PreAuthorize("@boardAuthService.canRead(#bbsId)")
@GetMapping("/api/v1/ntt/selectNttList.do")
public ResponseEntity<?> selectNttList(@RequestParam String bbsId) { ... }
```

### 5.2 파일 업로드 검증 (G-SER-002)

🟢 **[G-SER-002]** MVP
THE SYSTEM **MUST** 업로드 파일을 검증해야 한다
- 파일 확장자 화이트리스트
- MIME Type 검증
- 파일 크기 제한

```java
private static final List<String> ALLOWED_EXTENSIONS = Arrays.asList(
    "jpg", "jpeg", "png", "gif", "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "hwp"
);
```

### 5.3 XSS 방지 (G-SER-003)

🟢 **[G-SER-003]** MVP
THE SYSTEM **MUST** XSS 공격을 방지해야 한다
- HTML Sanitize (OWASP Java HTML Sanitizer)
- 에디터 콘텐츠 필터링
- 출력 시 이스케이프

### 5.4 CSRF 방지 (G-SER-004)

🔵 **[G-SER-004]** Core
THE SYSTEM **SHOULD** CSRF 공격을 방지해야 한다
- Spring Security CSRF 토큰
- SameSite Cookie 설정

---

## 6. 헌법 준수 요구사항

🟢 **[G-COR-CONST-001]** MVP
THE SYSTEM **MUST** TDD 원칙을 준수해야 한다
- 모든 Service 메서드에 대해 테스트 코드 선작성
- 테스트 커버리지 80% 이상

🟢 **[G-COR-CONST-002]** MVP
THE SYSTEM **MUST** 시크릿을 하드코딩하지 않아야 한다
- 파일 저장 경로: 환경변수
- S3 자격증명: 환경변수 또는 IAM Role

---

## 7. 테스트 계획

### 7.1 단위 테스트

```
test/
├── java/egovframework/edu/
│   ├── menu/
│   │   └── MenuServiceTest.java
│   ├── board/
│   │   └── BoardServiceTest.java
│   ├── post/
│   │   └── PostServiceTest.java
│   └── file/
│       └── FileServiceTest.java
```

### 7.2 통합 테스트

- 메뉴 등록 → 게시판 연결 → 게시글 작성
- 파일 업로드 → 게시글 첨부 → 다운로드
- 게시글 작성 → 댓글 작성 → 삭제

### 7.3 E2E 테스트

- Playwright 또는 Cypress
- 게시글 CRUD 시나리오
- 파일 업로드 시나리오

---

## 8. 레거시 참조

| 신규 | 레거시 파일 | 신뢰도 |
|------|-------------|--------|
| menu-service | ap-menu.md | 93% |
| board-service | ap-board.md | 92% |
| post-service | ap-board.md | 92% |
| file-service | - | N/A |

상세 스펙: `.specs/legacy/klic-nforu-v3/refined/`

---

## 2. 사용자 스토리 (User Stories)

### 2.1 메뉴 관리 사용자 스토리

**US-MENU-001: 메뉴 등록**
```
AS A 관리자
I WANT TO 새로운 메뉴를 등록
SO THAT 홈페이지 네비게이션 구성

Acceptance Criteria:
- 메뉴 이름, URL, 상위 메뉴를 입력할 수 있다
- 트리 구조로 최대 3depth까지 생성 가능
- 드래그앤드롭으로 순서 변경 가능
- 메뉴별 접근 권한 설정 가능
```

**US-MENU-002: 메뉴 수정/삭제**
```
AS A 관리자
I WANT TO 메뉴 정보를 수정하거나 삭제
SO THAT 메뉴 구성 변경

Acceptance Criteria:
- 메뉴 이름, URL, 순서 수정 가능
- 하위 메뉴가 있는 경우 삭제 제한
- 삭제 전 확인 모달 표시
```

### 2.2 게시판 관리 사용자 스토리

**US-BOARD-001: 게시판 생성**
```
AS A 관리자
I WANT TO 다양한 유형의 게시판을 생성
SO THAT 목적에 맞는 커뮤니티 공간 제공

Acceptance Criteria:
- 일반, 갤러리, FAQ, QnA 유형 선택 가능
- 첨부파일, 댓글 사용 여부 설정 가능
- 게시판별 접근/글쓰기 권한 설정 가능
```

**US-BOARD-002: 게시판 설정**
```
AS A 관리자
I WANT TO 게시판 속성을 설정
SO THAT 게시판 기능 제어

Acceptance Criteria:
- 페이지 크기 설정 (기본 20건)
- 파일 업로드 제한 설정
- 공지사항 상단 고정 설정
```

### 2.3 게시글 관리 사용자 스토리

**US-POST-001: 게시글 작성**
```
AS A 사용자
I WANT TO Rich Text 에디터로 게시글 작성
SO THAT 풍부한 콘텐츠 공유

Acceptance Criteria:
- WYSIWYG 에디터 제공 (TipTap)
- 이미지 드래그앤드롭 업로드
- 파일 첨부 (최대 5개, 100MB)
- 공지사항, 비밀글 설정 가능
```

**US-POST-002: 게시글 조회**
```
AS A 사용자
I WANT TO 게시글 목록과 상세를 조회
SO THAT 정보 확인

Acceptance Criteria:
- 페이징 (기본 20건/페이지)
- 검색 (제목, 내용, 작성자)
- 공지사항 상단 고정 표시
- 이전글/다음글 네비게이션
- 조회수 증가
```

### 2.4 댓글 사용자 스토리

**US-COMMENT-001: 댓글 작성**
```
AS A 사용자
I WANT TO 게시글에 댓글과 답글 작성
SO THAT 소통

Acceptance Criteria:
- 댓글 작성 (최대 1000자)
- 답글 (1depth) 작성 가능
- 본인 댓글 수정/삭제 가능
```

### 2.5 파일 관리 사용자 스토리

**US-FILE-001: 파일 업로드**
```
AS A 사용자
I WANT TO 파일을 업로드
SO THAT 파일 공유

Acceptance Criteria:
- 단일/다중 파일 업로드
- 진행률 표시
- 파일 크기 제한 (100MB)
- 허용된 파일 형식만 업로드
```

**US-FILE-002: 파일 다운로드**
```
AS A 사용자
I WANT TO 파일을 다운로드
SO THAT 파일 저장

Acceptance Criteria:
- 원본 파일명 유지
- 다운로드 횟수 기록
- 이미지 썸네일 자동 생성
```

---

## 3. 전자정부 표준 준수 (Government Standards Compliance)

### 3.1 보안 (Security)

**IF** 시스템이 전자정부 표준을 준수한다면 **THE SYSTEM SHALL** 다음 보안 요구사항을 만족해야 한다 (MUST):

| 항목 | 기준 | 준수 방법 |
|------|------|-----------|
| XSS 방지 | OWASP 기준 | HTML Sanitizer 적용 (OWASP Java HTML Sanitizer) |
| 파일 업로드 검증 | 화이트리스트 | 확장자, MIME Type, 크기 검증 |
| CSRF 방지 | 토큰 검증 | Spring Security CSRF Token |
| 접근 제어 | RBAC | 게시판별 권한 설정 (전체공개/로그인/관리자) |
| 입력 검증 | 모든 사용자 입력 | @Valid 어노테이션, SQL Injection 방지 |
| 로그 필터링 | 민감 정보 마스킹 | 비밀번호, 토큰 마스킹 |

### 3.2 성능 (Performance)

**IF** 전자정부 성능 기준을 준수한다면 **THE SYSTEM SHALL** 다음 성능 요구사항을 만족해야 한다 (MUST):

| 항목 | 기준 | 준수 방법 |
|------|------|-----------|
| 페이지 로드 시간 | 3초 이내 | 인덱스 최적화, 캐싱 (Redis) |
| API 응답 시간 | 500ms 이내 (p95) | 쿼리 튜닝, 비동기 처리 |
| 파일 업로드 | 100MB / 5초 이내 | 청크 업로드, 재시도 로직 |
| 동시 접속자 | 1,000명 이상 | 커넥션 풀, DB 튜닝 |
| 이미지 썸네일 | 1초 이내 | 비동기 생성, 캐싱 |

### 3.3 접근성 (Accessibility)

**THE SYSTEM SHALL** 전자정부 웹 접근성 지침을 준수해야 한다 (MUST):

| 항목 | 기준 | 준수 방법 |
|------|------|-----------|
| 키보드 네비게이션 | 모든 기능 | tabindex, focus 관리 |
| 색상 대비율 | 4.5:1 이상 | WCAG 2.1 AA 준수 |
| 스크린 리더 | ARIA 라벨 | aria-label, role 속성 |
| 포커스 표시 | 명확한 시각적 표시 | outline 스타일 |
| 대체 텍스트 | 모든 이미지 | alt 속성 |

### 3.4 데이터 (Data)

**THE SYSTEM SHALL** 다음 데이터 관리 요구사항을 만족해야 한다 (MUST):

| 항목 | 기준 | 준수 방법 |
|------|------|-----------|
| 백업 | 일 1회 이상 | 자동 백업 스케줄 |
| 보관 | 2년 이상 | 로그, 게시글 보관 |
| 암호화 | 민감 데이터 | 비밀번호, 개인정보 암호화 |
| 감사 로그 | 기록 및 보관 | 접근, 수정, 삭제 로그 |

---

## 4. 사용자 피드백 (User Feedback)

### 4.1 기존 피드백

1. **"메뉴 관리가 복잡함"**
   - 문제: 트리 구조 이해 어려움
   - 개선: 시각적 트리 표현, 드래그앤드롭 개선

2. **"에디터가 불안정함"**
   - 문제: 이미지 업로드 실패, 포맷 깨짐
   - 개선: TipTap 안정화, 에러 복구 로직

3. **"파일 업로드가 느림"**
   - 문제: 대용량 파일 타임아웃
   - 개선: 청크 업로드, 진행률 표시

4. **"게시판 유형이 부족함"**
   - 문제: 일반 게시판만 존재
   - 개선: 갤러리, FAQ, QnA 유형 추가

### 4.2 개선 계획

| 우선순위 | 개선 항목 | 계획 |
|----------|-----------|------|
| High | 에디터 안정화 | TipTap v2 업그레이드, 에러 핸들링 강화 |
| High | 파일 업로드 개선 | 청크 업로드, 재시도 로직, 진행률 표시 |
| Medium | 메뉴 관리 개선 | 드래그앤드롭 개선, 시각적 피드백 |
| Medium | 검색 기능 강화 | 통합 검색, 자동완성 |
| Low | 다크 모드 | 테마 전환 기능 |

---

## 5. 품질 게이트 (Quality Gates)

### 5.1 코드 품질 기준

| 항목 | 목표 | 검증 방법 |
|------|------|-----------|
| 테스트 커버리지 | >= 80% | JaCoCo, Istanbul |
| 린트 경고 | 0 | Checkstyle, ESLint |
| TypeScript strict | 100% | tsc --noEmit |
| 문서화 | >= 80% | Javadoc, JSDoc |
| 복잡도 | CC <= 10 | PMD, SonarQube |

### 5.2 성능 기준

| 항목 | 목표 | 측정 방법 |
|------|------|-----------|
| 메뉴 조회 | < 200ms (p95) | JMeter |
| 게시글 목록 | < 300ms (p95) | JMeter |
| 게시글 상세 | < 300ms (p95) | JMeter |
| 파일 업로드 (10MB) | < 3s | 실제 업로드 테스트 |
| 이미지 썸네일 | < 1s | 벤치마크 |

### 5.3 보안 기준

| 항목 | 목표 | 검증 방법 |
|------|------|-----------|
| XSS 방지 | 100% | OWASP ZAP |
| SQL Injection 방지 | 100% | MyBatis #{} 사용 확인 |
| CSRF 방지 | 모든 상태 변경 요청 | 코드 리뷰 |
| 파일 업로드 검증 | 100% | 단위 테스트 |
| 권한 검증 | 모든 API | 통합 테스트 |

### 5.4 사용자 경험 기준

| 항목 | 목표 | 검증 방법 |
|------|------|-----------|
| Lighthouse Score | >= 90 | Lighthouse CI |
| 접근성 | WCAG 2.1 AA | axe-core |
| 모바일 반응형 | 100% | 실제 기기 테스트 |
| 브라우저 호환성 | Chrome, Firefox, Safari, Edge 최신 2버전 | Cross-Browser 테스트 |
