# edu-homepage-platform/phase-2-content: Implementation Plan & Tasks

---
spec_id: "edu-homepage-platform/phase-2-content"
phase: "tasks"
version: "1.0.0"
created_at: "2026-01-27"
updated_at: "2026-01-27"

# 자동화용 마일스톤 테이블
milestones:
  - { id: M1, name: "프로젝트 초기화", type: primary, status: pending }
  - { id: M2, name: "Backend 메뉴 관리", type: primary, status: pending, depends_on: [M1] }
  - { id: M3, name: "Backend 게시판 관리", type: primary, status: pending, depends_on: [M1] }
  - { id: M4, name: "Backend 게시글/파일", type: primary, status: pending, depends_on: [M3] }
  - { id: M5, name: "Frontend 메뉴 관리", type: primary, status: pending, depends_on: [M2] }
  - { id: M6, name: "Frontend 게시판", type: primary, status: pending, depends_on: [M4] }
  - { id: M7, name: "통합 테스트", type: secondary, status: pending, depends_on: [M5, M6] }

# 자동화용 작업 테이블
tasks:
  # M1: 프로젝트 초기화
  - { id: TASK-001, milestone: M1, reqs: [], ac: [], status: pending }
  - { id: TASK-002, milestone: M1, reqs: [G-DAR-001, G-DAR-002, G-DAR-003, G-DAR-004], ac: [AC-001], status: pending, depends_on: [TASK-001] }
  # M2: Backend 메뉴
  - { id: TASK-010, milestone: M2, reqs: [G-SFR-MN-001], ac: [AC-002], status: pending, depends_on: [TASK-002] }
  - { id: TASK-011, milestone: M2, reqs: [G-SFR-MN-002, G-SFR-MN-003, G-SFR-MN-004], ac: [AC-003], status: pending, depends_on: [TASK-010] }
  - { id: TASK-012, milestone: M2, reqs: [G-SFR-MN-005], ac: [AC-004], status: pending, depends_on: [TASK-011] }
  - { id: TASK-013, milestone: M2, reqs: [G-INR-001], ac: [AC-005], status: pending, depends_on: [TASK-012] }
  # M3: Backend 게시판
  - { id: TASK-020, milestone: M3, reqs: [G-SFR-BB-001], ac: [AC-006], status: pending, depends_on: [TASK-002] }
  - { id: TASK-021, milestone: M3, reqs: [G-SFR-BB-002, G-SFR-BB-003, G-SFR-BB-004, G-SFR-BB-005], ac: [AC-007], status: pending, depends_on: [TASK-020] }
  - { id: TASK-022, milestone: M3, reqs: [G-INR-002], ac: [AC-008], status: pending, depends_on: [TASK-021] }
  # M4: Backend 게시글/파일
  - { id: TASK-030, milestone: M4, reqs: [G-SFR-FL-001, G-SFR-FL-002], ac: [AC-009], status: pending, depends_on: [TASK-022] }
  - { id: TASK-031, milestone: M4, reqs: [G-SFR-FL-003, G-SFR-FL-004], ac: [AC-010], status: pending, depends_on: [TASK-030] }
  - { id: TASK-032, milestone: M4, reqs: [G-SFR-NT-001, G-SFR-NT-002], ac: [AC-011], status: pending, depends_on: [TASK-030] }
  - { id: TASK-033, milestone: M4, reqs: [G-SFR-NT-003, G-SFR-NT-004, G-SFR-NT-005], ac: [AC-012], status: pending, depends_on: [TASK-032] }
  - { id: TASK-034, milestone: M4, reqs: [G-SFR-NT-007], ac: [AC-013], status: pending, depends_on: [TASK-033] }
  - { id: TASK-035, milestone: M4, reqs: [G-INR-003, G-INR-004], ac: [AC-014], status: pending, depends_on: [TASK-034] }
  - { id: TASK-036, milestone: M4, reqs: [G-SER-001, G-SER-002, G-SER-003], ac: [AC-015], status: pending, depends_on: [TASK-035] }
  # M5: Frontend 메뉴
  - { id: TASK-040, milestone: M5, reqs: [G-INR-005], ac: [AC-016], status: pending, depends_on: [TASK-013] }
  - { id: TASK-041, milestone: M5, reqs: [G-INR-005], ac: [AC-017], status: pending, depends_on: [TASK-040] }
  # M6: Frontend 게시판
  - { id: TASK-050, milestone: M6, reqs: [G-INR-006], ac: [AC-018], status: pending, depends_on: [TASK-022] }
  - { id: TASK-051, milestone: M6, reqs: [G-INR-007], ac: [AC-019], status: pending, depends_on: [TASK-035] }
  - { id: TASK-052, milestone: M6, reqs: [G-SFR-NT-006], ac: [AC-020], status: pending, depends_on: [TASK-051] }
  - { id: TASK-053, milestone: M6, reqs: [G-INR-007], ac: [AC-021], status: pending, depends_on: [TASK-052] }
  - { id: TASK-054, milestone: M6, reqs: [G-SFR-NT-007], ac: [AC-022], status: pending, depends_on: [TASK-053] }
  # M7: 통합 테스트
  - { id: TASK-060, milestone: M7, reqs: [], ac: [AC-023], status: pending, depends_on: [TASK-041, TASK-054] }
  - { id: TASK-061, milestone: M7, reqs: [], ac: [AC-024], status: pending, depends_on: [TASK-060] }

# 의존성
dependencies:
  specs:
    - "edu-homepage-platform/phase-1-auth"
  external:
    - "@tiptap/core"
    - "@dnd-kit/core"
    - "owasp-java-html-sanitizer"

# 리스크
risks:
  - { id: RISK-001, impact: high, probability: medium, mitigation: "TipTap 에디터 호환성 사전 검증" }
  - { id: RISK-002, impact: medium, probability: low, mitigation: "S3 스토리지 폴백으로 Local 지원" }
  - { id: RISK-003, impact: high, probability: low, mitigation: "대용량 파일 청크 업로드 구현" }
---

## 1. Implementation Overview (구현 개요)

### 1.1 목표

교육기관 홈페이지의 핵심 콘텐츠 관리 기능을 구현한다. 메뉴 관리, 게시판/게시글 CRUD, 파일 업로드를 포함한다.

### 1.2 핵심 가치

- **유연성**: 다양한 게시판 유형 (일반, 갤러리, FAQ, QnA) 지원
- **확장성**: 스토리지 추상화로 Local/S3/NAS 자유 전환
- **사용성**: 드래그앤드롭 메뉴 관리, WYSIWYG 에디터

---

## 2. Dependency Tree (의존성 트리)

### 2.1 SPEC 의존성

```mermaid
graph TD
    SPEC[phase-2-content]
    DEP1[phase-1-auth]

    DEP1 --> SPEC

    classDef current fill:#4ade80,stroke:#166534
    classDef dep fill:#60a5fa,stroke:#2563eb
    class SPEC current
    class DEP1 dep
```

### 2.2 마일스톤 의존성

```mermaid
graph LR
    M1[M1: 프로젝트 초기화]
    M2[M2: BE 메뉴]
    M3[M3: BE 게시판]
    M4[M4: BE 게시글/파일]
    M5[M5: FE 메뉴]
    M6[M6: FE 게시판]
    M7[M7: 통합 테스트]

    M1 --> M2
    M1 --> M3
    M3 --> M4
    M2 --> M5
    M4 --> M6
    M5 --> M7
    M6 --> M7

    classDef primary fill:#4ade80,stroke:#166534
    classDef secondary fill:#fbbf24,stroke:#b45309
    class M1,M2,M3,M4,M5,M6 primary
    class M7 secondary
```

### 2.3 태스크 의존성

```mermaid
graph TD
    subgraph M1[M1: 초기화]
        T1[TASK-001<br>패키지 구조]
        T2[TASK-002<br>테이블 생성]
    end

    subgraph M2[M2: BE 메뉴]
        T10[TASK-010<br>Menu Mapper]
        T11[TASK-011<br>Menu Service]
        T12[TASK-012<br>순서 변경]
        T13[TASK-013<br>Menu Controller]
    end

    subgraph M3[M3: BE 게시판]
        T20[TASK-020<br>Board Mapper]
        T21[TASK-021<br>Board Service]
        T22[TASK-022<br>Board Controller]
    end

    subgraph M4[M4: BE 게시글]
        T30[TASK-030<br>File Service]
        T31[TASK-031<br>이미지 처리]
        T32[TASK-032<br>Post 조회]
        T33[TASK-033<br>Post CRUD]
        T34[TASK-034<br>Reply Service]
        T35[TASK-035<br>Post Controller]
        T36[TASK-036<br>보안 적용]
    end

    subgraph M5[M5: FE 메뉴]
        T40[TASK-040<br>MenuTree]
        T41[TASK-041<br>MenuForm]
    end

    subgraph M6[M6: FE 게시판]
        T50[TASK-050<br>BoardAdmin]
        T51[TASK-051<br>PostList/View]
        T52[TASK-052<br>PostEditor]
        T53[TASK-053<br>FileUploader]
        T54[TASK-054<br>CommentList]
    end

    subgraph M7[M7: 통합]
        T60[TASK-060<br>통합 테스트]
        T61[TASK-061<br>E2E 테스트]
    end

    T1 --> T2
    T2 --> T10
    T2 --> T20
    T10 --> T11 --> T12 --> T13
    T20 --> T21 --> T22
    T22 --> T30 --> T31
    T30 --> T32 --> T33 --> T34 --> T35 --> T36
    T13 --> T40 --> T41
    T22 --> T50
    T35 --> T51 --> T52 --> T53 --> T54
    T41 --> T60
    T54 --> T60
    T60 --> T61
```

---

## 3. Milestones (마일스톤)

### Milestone 1: 프로젝트 초기화 (필수)

**목표**: 패키지 구조 생성, 테이블 스크립트 실행

**구현 항목**:
- [ ] Backend 패키지 구조 생성 (menu, board, post, file)
- [ ] Frontend 디렉토리 구조 생성
- [ ] DDL 스크립트 실행 (메뉴, 게시판, 게시글, 파일 테이블)
- [ ] 초기 데이터 삽입

**완료 기준**:
- 빌드 성공
- 테이블 생성 확인

**품질 게이트**:
- 기존 Phase 1 테스트 통과

---

### Milestone 2: Backend 메뉴 관리 (필수)

**목표**: 메뉴 트리 CRUD, 순서 변경 API 구현

**구현 항목**:
- [ ] MenuVO, MenuMapper 생성
- [ ] MenuService 구현 (트리 조회, CRUD)
- [ ] 메뉴 순서 변경 로직
- [ ] MenuController 구현
- [ ] 단위 테스트

**완료 기준**:
- 메뉴 CRUD API 동작
- 드래그앤드롭 순서 변경 지원

**품질 게이트**:
- 단위 테스트 커버리지 80%
- 린트 경고 0

**의존성**: M1 완료 필수

---

### Milestone 3: Backend 게시판 관리 (필수)

**목표**: 게시판 CRUD, 유형별 설정 API 구현

**구현 항목**:
- [ ] BoardVO, BoardMapper 생성
- [ ] BoardService 구현
- [ ] BoardController 구현
- [ ] 단위 테스트

**완료 기준**:
- 게시판 CRUD API 동작
- 4가지 유형 (GENERAL, GALLERY, FAQ, QNA) 지원

**품질 게이트**:
- 단위 테스트 커버리지 80%

**의존성**: M1 완료 필수

---

### Milestone 4: Backend 게시글/파일 (필수)

**목표**: 게시글 CRUD, 파일 업로드/다운로드, 댓글 API 구현

**구현 항목**:
- [ ] FileService, StorageProvider 구현
- [ ] 이미지 리사이징, 파일 검증
- [ ] PostVO, PostMapper 생성
- [ ] PostService 구현 (CRUD, 조회수)
- [ ] ReplyService 구현
- [ ] PostController, FileController 구현
- [ ] XSS 방지 (HTML Sanitizer)
- [ ] 권한 검증

**완료 기준**:
- 게시글 CRUD API 동작
- 파일 업로드/다운로드 동작
- 댓글 CRUD 동작

**품질 게이트**:
- 단위 테스트 커버리지 80%
- 보안 테스트 통과

**의존성**: M3 완료 필수

---

### Milestone 5: Frontend 메뉴 관리 (필수)

**목표**: 드래그앤드롭 메뉴 트리 UI 구현

**구현 항목**:
- [ ] useMenuStore 구현
- [ ] MenuTree 컴포넌트 (dnd-kit)
- [ ] MenuForm 컴포넌트
- [ ] MenuListPage, MenuFormPage

**완료 기준**:
- 메뉴 트리 표시
- 드래그앤드롭 순서 변경

**품질 게이트**:
- 접근성 테스트 통과

**의존성**: M2 완료 필수

---

### Milestone 6: Frontend 게시판 (필수)

**목표**: 게시판 관리 UI, 게시글 목록/상세/작성 UI 구현

**구현 항목**:
- [ ] useBoardStore 구현
- [ ] BoardList, BoardConfigForm 컴포넌트
- [ ] PostList, PostView 컴포넌트
- [ ] PostEditor (TipTap)
- [ ] FileUploader 컴포넌트
- [ ] CommentList 컴포넌트

**완료 기준**:
- 게시판 관리 UI 동작
- 게시글 CRUD UI 동작
- 파일 업로드 UI 동작

**품질 게이트**:
- 반응형 디자인 확인
- 접근성 테스트 통과

**의존성**: M4 완료 필수

---

### Milestone 7: 통합 테스트 (선택)

**목표**: 전체 워크플로우 통합 테스트, E2E 테스트

**구현 항목**:
- [ ] 통합 테스트 시나리오 작성
- [ ] E2E 테스트 (Playwright)

**완료 기준**:
- 전체 시나리오 통과

**품질 게이트**:
- E2E 테스트 통과

**의존성**: M5, M6 완료 필수

---

## 4. Implementation Order (구현 순서)

```
Week 1: Foundation & Menu
├── Day 1-2: M1 프로젝트 초기화
│   ├── TASK-001 패키지 구조 생성
│   └── TASK-002 테이블 생성
├── Day 3-4: M2 Backend 메뉴
│   ├── TASK-010 MenuMapper
│   ├── TASK-011 MenuService
│   └── TASK-012 순서 변경
└── Day 5: M2 완료
    └── TASK-013 MenuController

Week 2: Board & File
├── Day 1-2: M3 Backend 게시판
│   ├── TASK-020 BoardMapper
│   ├── TASK-021 BoardService
│   └── TASK-022 BoardController
├── Day 3-4: M4 파일
│   ├── TASK-030 FileService
│   └── TASK-031 이미지 처리
└── Day 5: M4 게시글 조회
    └── TASK-032 Post 조회

Week 3: Post & Frontend
├── Day 1-2: M4 게시글 CRUD
│   ├── TASK-033 Post CRUD
│   ├── TASK-034 Reply Service
│   └── TASK-035 Controllers
├── Day 3: M4 보안
│   └── TASK-036 보안 적용
├── Day 4-5: M5 Frontend 메뉴
│   ├── TASK-040 MenuTree
│   └── TASK-041 MenuForm

Week 4: Frontend & Test (선택)
├── Day 1-2: M6 Frontend 게시판
│   ├── TASK-050 BoardAdmin
│   └── TASK-051 PostList/View
├── Day 3: M6 에디터
│   └── TASK-052 PostEditor
├── Day 4: M6 파일/댓글
│   ├── TASK-053 FileUploader
│   └── TASK-054 CommentList
└── Day 5: M7 통합 테스트
    ├── TASK-060 통합 테스트
    └── TASK-061 E2E 테스트
```

---

## 5. Task List (작업 목록)

### Phase 1: 프로젝트 초기화 (M1)

- [ ] **TASK-001**: 패키지 구조 생성
  - 설명: Backend/Frontend 디렉토리 구조 생성
  - Backend: menu, board, post, file 패키지
  - Frontend: pages/admin/menu, pages/board, components/board
  - AC: -

- [ ] **TASK-002**: 테이블 생성 및 초기 데이터
  - 설명: DDL 스크립트 실행 및 초기 데이터 삽입
  - COMTN_MENU, COMTN_BBS, COMTN_NTT, COMTN_ATCH_FILE, COMTN_FILE_DETAIL, COMTN_REPLY
  - 초기 게시판: NOTICE, FREE, GALLERY, FAQ
  - 관련: G-DAR-001, G-DAR-002, G-DAR-003, G-DAR-004, G-DAR-005
  - AC: AC-001
  - 선행: TASK-001

### Phase 2: Backend 메뉴 관리 (M2)

- [ ] **TASK-010**: MenuMapper 구현
  - 설명: 메뉴 트리 조회, CRUD MyBatis Mapper
  - selectMenuTree, selectMenu, insertMenu, updateMenu, deleteMenu
  - 관련: G-SFR-MN-001
  - AC: AC-002
  - 선행: TASK-002

- [ ] **TASK-011**: MenuService 구현
  - 설명: 메뉴 비즈니스 로직, 트리 구조 변환
  - 트리 구조 재귀 조회, CRUD 검증
  - 관련: G-SFR-MN-002, G-SFR-MN-003, G-SFR-MN-004
  - AC: AC-003
  - 선행: TASK-010

- [ ] **TASK-012**: 메뉴 순서 변경 로직
  - 설명: 드래그앤드롭 순서 변경 API
  - 배치 업데이트 (MENU_ORDR)
  - 관련: G-SFR-MN-005
  - AC: AC-004
  - 선행: TASK-011

- [ ] **TASK-013**: MenuController 구현
  - 설명: REST API 엔드포인트 구현
  - 권한 검증 (@PreAuthorize)
  - 관련: G-INR-001
  - AC: AC-005
  - 선행: TASK-012

### Phase 3: Backend 게시판 관리 (M3)

- [ ] **TASK-020**: BoardMapper 구현
  - 설명: 게시판 조회, CRUD MyBatis Mapper
  - selectBoardList, selectBoard, insertBoard, updateBoard, deleteBoard
  - 관련: G-SFR-BB-001
  - AC: AC-006
  - 선행: TASK-002

- [ ] **TASK-021**: BoardService 구현
  - 설명: 게시판 비즈니스 로직
  - 유형별 설정, 중복 ID 검증
  - 관련: G-SFR-BB-002, G-SFR-BB-003, G-SFR-BB-004, G-SFR-BB-005
  - AC: AC-007
  - 선행: TASK-020

- [ ] **TASK-022**: BoardController 구현
  - 설명: 게시판 관리 REST API
  - 관련: G-INR-002
  - AC: AC-008
  - 선행: TASK-021

### Phase 4: Backend 게시글/파일 (M4)

- [ ] **TASK-030**: FileService 구현
  - 설명: 파일 업로드/다운로드 서비스
  - StorageProvider 인터페이스 및 LocalStorageProvider 구현
  - UUID 파일명 변환, 다운로드 횟수 기록
  - 관련: G-SFR-FL-001, G-SFR-FL-002
  - AC: AC-009
  - 선행: TASK-022

- [ ] **TASK-031**: 이미지 처리 및 파일 검증
  - 설명: 이미지 리사이징, 확장자/MIME 검증
  - 썸네일 생성 (200x200, 400x400)
  - 화이트리스트 기반 확장자 필터링
  - 관련: G-SFR-FL-003, G-SFR-FL-004
  - AC: AC-010
  - 선행: TASK-030

- [ ] **TASK-032**: Post 조회 로직 구현
  - 설명: 게시글 목록/상세 조회
  - 페이징, 검색, 정렬
  - 조회수 증가, 이전/다음글
  - 관련: G-SFR-NT-001, G-SFR-NT-002
  - AC: AC-011
  - 선행: TASK-030

- [ ] **TASK-033**: Post CRUD 로직 구현
  - 설명: 게시글 작성/수정/삭제
  - 작성자/관리자 권한 검증
  - 논리 삭제 (DEL_AT)
  - 관련: G-SFR-NT-003, G-SFR-NT-004, G-SFR-NT-005
  - AC: AC-012
  - 선행: TASK-032

- [ ] **TASK-034**: ReplyService 구현
  - 설명: 댓글 CRUD
  - 답글 (1depth) 지원
  - 관련: G-SFR-NT-007
  - AC: AC-013
  - 선행: TASK-033

- [ ] **TASK-035**: PostController, FileController 구현
  - 설명: 게시글, 파일 REST API
  - 관련: G-INR-003, G-INR-004
  - AC: AC-014
  - 선행: TASK-034

- [ ] **TASK-036**: 보안 적용
  - 설명: XSS 방지, 권한 검증
  - OWASP HTML Sanitizer 적용
  - 파일 업로드 검증
  - 게시판별 접근 권한 검증
  - 관련: G-SER-001, G-SER-002, G-SER-003
  - AC: AC-015
  - 선행: TASK-035

### Phase 5: Frontend 메뉴 관리 (M5)

- [ ] **TASK-040**: MenuTree 컴포넌트 구현
  - 설명: 드래그앤드롭 메뉴 트리 UI
  - @dnd-kit 사용
  - useMenuStore 구현
  - 관련: G-INR-005
  - AC: AC-016
  - 선행: TASK-013

- [ ] **TASK-041**: MenuForm 컴포넌트 구현
  - 설명: 메뉴 등록/수정 폼
  - MenuListPage, MenuFormPage
  - 관련: G-INR-005
  - AC: AC-017
  - 선행: TASK-040

### Phase 6: Frontend 게시판 (M6)

- [ ] **TASK-050**: BoardAdmin 컴포넌트 구현
  - 설명: 게시판 관리 UI
  - BoardList, BoardConfigForm
  - BoardListPage, BoardFormPage
  - 관련: G-INR-006
  - AC: AC-018
  - 선행: TASK-022

- [ ] **TASK-051**: PostList, PostView 컴포넌트 구현
  - 설명: 게시글 목록/상세 UI
  - 페이징, 검색
  - 관련: G-INR-007
  - AC: AC-019
  - 선행: TASK-035

- [ ] **TASK-052**: PostEditor 컴포넌트 구현
  - 설명: TipTap WYSIWYG 에디터
  - 이미지 삽입, 서식
  - 관련: G-SFR-NT-006
  - AC: AC-020
  - 선행: TASK-051

- [ ] **TASK-053**: FileUploader 컴포넌트 구현
  - 설명: 드래그앤드롭 파일 업로드 UI
  - 진행률 표시, 파일 미리보기
  - 관련: G-INR-007
  - AC: AC-021
  - 선행: TASK-052

- [ ] **TASK-054**: CommentList 컴포넌트 구현
  - 설명: 댓글 목록/작성 UI
  - 답글 표시
  - 관련: G-SFR-NT-007
  - AC: AC-022
  - 선행: TASK-053

### Phase 7: 통합 테스트 (M7)

- [ ] **TASK-060**: 통합 테스트 작성
  - 설명: Backend 통합 테스트
  - 메뉴 등록 → 게시판 연결 → 게시글 작성 시나리오
  - AC: AC-023
  - 선행: TASK-041, TASK-054

- [ ] **TASK-061**: E2E 테스트 작성
  - 설명: Playwright E2E 테스트
  - 전체 사용자 시나리오
  - AC: AC-024
  - 선행: TASK-060

---

## 6. Technical Approach (기술적 접근)

### 6.1 아키텍처 설계

```
┌─────────────────────────────────────────┐
│              React Frontend              │
│  ┌────────────┬────────────┬──────────┐ │
│  │ Admin Menu │ Admin BBS  │  Board   │ │
│  └────────────┴────────────┴──────────┘ │
└─────────────────────────────────────────┘
                    │
                    ▼ REST API
┌─────────────────────────────────────────┐
│            Spring Boot Backend           │
│  ┌────────────┬────────────┬──────────┐ │
│  │   Menu     │   Board    │   Post   │ │
│  │  Service   │  Service   │ Service  │ │
│  └────────────┴────────────┴──────────┘ │
│                     │                    │
│              ┌──────┴──────┐             │
│              │ FileService │             │
│              └─────────────┘             │
└─────────────────────────────────────────┘
                    │
                    ▼
┌─────────────────────────────────────────┐
│               Storage                    │
│  ┌────────────┬────────────┬──────────┐ │
│  │   Local    │     S3     │   NAS    │ │
│  └────────────┴────────────┴──────────┘ │
└─────────────────────────────────────────┘
```

### 6.2 핵심 컴포넌트

```java
// 스토리지 추상화
public interface StorageProvider {
    String store(MultipartFile file) throws IOException;
    Resource load(String filename);
    void delete(String filename);
}

@Service
@ConditionalOnProperty(name = "storage.type", havingValue = "local")
public class LocalStorageProvider implements StorageProvider { ... }

@Service
@ConditionalOnProperty(name = "storage.type", havingValue = "s3")
public class S3StorageProvider implements StorageProvider { ... }
```

```typescript
// TipTap 에디터 설정
const editor = useEditor({
  extensions: [
    StarterKit,
    Image.configure({
      HTMLAttributes: { class: 'rounded-lg' },
    }),
    Link,
    Table,
  ],
  content: initialContent,
  onUpdate: ({ editor }) => onChange(editor.getHTML()),
});
```

---

## 7. Risk Management (리스크 관리)

### 7.1 기술적 리스크

| ID | 리스크 | 확률 | 영향 | 완화 전략 |
|----|--------|------|------|-----------|
| RISK-001 | TipTap 에디터 React 19 호환성 | Medium | High | POC 선행, CKEditor 5 대안 |
| RISK-002 | S3 연동 실패 | Low | Medium | Local 스토리지 폴백 |
| RISK-003 | 대용량 파일 업로드 실패 | Low | High | 청크 업로드, 재시도 로직 |
| RISK-004 | 이미지 리사이징 메모리 부족 | Low | Medium | 스트리밍 처리 |

### 7.2 의존성 리스크

| 의존성 | 리스크 | 완화 전략 |
|--------|--------|-----------|
| Phase 1 인증 | 토큰 검증 실패 | Phase 1 완료 후 시작 |
| @dnd-kit | 버전 호환성 | 특정 버전 고정 |

---

## 8. Testing Strategy (테스트 전략)

### 8.1 단위 테스트

| 컴포넌트 | 테스트 범위 | 우선순위 |
|----------|-------------|----------|
| MenuService | 트리 조회, CRUD | High |
| BoardService | CRUD, 유형별 설정 | High |
| PostService | CRUD, 조회수 | High |
| FileService | 업로드, 다운로드 | High |
| ReplyService | 댓글 CRUD | Medium |

### 8.2 통합 테스트

| 시나리오 | 테스트 범위 | 우선순위 |
|----------|-------------|----------|
| 게시글 작성 플로우 | 파일 업로드 → 게시글 작성 | High |
| 메뉴 관리 플로우 | 메뉴 등록 → 순서 변경 | High |
| 댓글 플로우 | 게시글 조회 → 댓글 작성 | Medium |

---

## 9. Traceability (추적성)

| Phase | Tasks | Requirements | AC |
|-------|-------|--------------|-----|
| M1 | TASK-001, TASK-002 | G-DAR-001~005 | AC-001 |
| M2 | TASK-010~013 | G-SFR-MN-001~005, G-INR-001 | AC-002~005 |
| M3 | TASK-020~022 | G-SFR-BB-001~005, G-INR-002 | AC-006~008 |
| M4 | TASK-030~036 | G-SFR-FL-001~004, G-SFR-NT-001~007, G-INR-003~004, G-SER-001~003 | AC-009~015 |
| M5 | TASK-040~041 | G-INR-005 | AC-016~017 |
| M6 | TASK-050~054 | G-INR-006~007, G-SFR-NT-006~007 | AC-018~022 |
| M7 | TASK-060~061 | - | AC-023~024 |

---

## 8. TDD Workflow (테스트 주도 개발)

### 8.1 TDD 사이클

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

### 8.2 테스트 작성 가이드

#### 단위 테스트 작성 순서

1. **요구사항 확인**: `requirements.md`에서 G-SFR-XXX 확인
2. **인수 조건 확인**: `acceptance.md`에서 AC-XXX 확인
3. **테스트 작성**: 실패하는 테스트 작성 (RED)
4. **코드 구현**: 테스트 통과하는 최소한 구현 (GREEN)
5. **리팩터링**: 코드 개선 (REFACTOR)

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

### 8.3 테스트 예시

#### MenuService 테스트

```java
// MenuServiceTest.java
@Test
@DisplayName("G-SFR-MN-002: WHEN 메뉴 등록 THE SYSTEM SHALL 메뉴 생성 (MUST)")
void testG_Sfr_Mn_002_WhenInsertMenu_SystemShallCreateMenu() {
    // Given: 상위 메뉴 "MENU001" 존재
    MenuVO upperMenu = new MenuVO();
    upperMenu.setMenuId("MENU001");
    when(menuMapper.selectMenuById("MENU001")).thenReturn(upperMenu);

    MenuVO newMenu = new MenuVO();
    newMenu.setMenuNm("인사말");
    newMenu.setUpperMenuId("MENU001");
    newMenu.setMenuOrdr(1);
    newMenu.setUseAt("Y");
    newMenu.setMenuTy("LINK");

    // When: 메뉴 등록 요청
    menuService.insertMenu(newMenu);

    // Then: 메뉴 생성됨
    verify(menuMapper).insertMenu(argThat(menu ->
        menu.getMenuNm().equals("인사말") &&
        menu.getUpperMenuId().equals("MENU001") &&
        menu.getMenuDpth() == 2
    ));
}

@Test
@DisplayName("G-SFR-MN-004: WHEN 하위 메뉴 있는 메뉴 삭제 THE SYSTEM SHALL 거부 (MUST)")
void testG_Sfr_Mn_004_WhenDeleteMenuWithChildren_SystemShallReject() {
    // Given: 하위 메뉴가 있는 메뉴 "MENU001"
    when(menuMapper.hasChildMenus("MENU001")).thenReturn(true);

    // When & Then: 삭제 시도 시 예외 발생
    assertThatThrownBy(() -> menuService.deleteMenu("MENU001"))
        .isInstanceOf(IllegalStateException.class)
        .hasMessage("HAS_CHILD_MENU");
}
```

#### PostService 테스트

```java
// PostServiceTest.java
@Test
@DisplayName("G-SFR-NT-001: WHEN 게시글 목록 조회 THE SYSTEM SHALL 페이징된 목록 반환 (MUST)")
void testG_Sfr_Nt_001_WhenSelectPostList_SystemShallReturnPagedList() {
    // Given: 게시판 "NOTICE"에 게시글 25개 존재
    when(postMapper.selectPostCount(eq("NOTICE"), any())).thenReturn(25L);
    when(postMapper.selectPostList(any(), any()))
        .thenReturn(IntStream.rangeClosed(1, 20)
            .mapToObj(i -> createPostVO(i))
            .collect(Collectors.toList()));

    SearchVO searchVO = new SearchVO();
    searchVO.setPageIndex(1);
    searchVO.setPageSize(20);

    // When: 게시글 목록 조회
    PaginatedResult<PostVO> result = postService.selectPostList("NOTICE", searchVO);

    // Then: 20개 게시글 반환, 2페이지
    assertThat(result.getList()).hasSize(20);
    assertThat(result.getPagination().getTotalCount()).isEqualTo(25);
    assertThat(result.getPagination().getTotalPages()).isEqualTo(2);
}

@Test
@DisplayName("G-SFR-NT-003: WHEN 게시글 작성 THE SYSTEM SHALL 게시글 생성 (MUST)")
void testG_Sfr_Nt_003_WhenInsertPost_SystemShallCreatePost() {
    // Given: 게시판 "NOTICE", 사용자 "user001"
    PostVO post = new PostVO();
    post.setBbsId("NOTICE");
    post.setNttSj("공지사항 제목");
    post.setNttCn("<p>내용</p>");
    post.setWrterId("user001");
    post.setNoticeAt("N");

    when(postMapper.selectMaxNttNo("NOTICE")).thenReturn(99);
    when(postMapper.insertPost(any())).thenReturn(1L);

    // When: 게시글 작성
    Long nttId = postService.insertPost(post);

    // Then: 게시글 생성됨, NTT_NO 부여됨
    assertThat(nttId).isNotNull();
    verify(postMapper).insertPost(argThat(p ->
        p.getBbsId().equals("NOTICE") &&
        p.getNttSj().equals("공지사항 제목") &&
        p.getNttNo() == 100
    ));
}
```

#### FileService 테스트

```java
// FileServiceTest.java
@Test
@DisplayName("G-SFR-FL-001: WHEN 파일 업로드 THE SYSTEM SHALL 파일 저장 및 ID 반환 (MUST)")
void testG_Sfr_Fl_001_WhenUploadFile_SystemShallStoreFileAndReturnId() {
    // Given: PDF 파일 1MB
    MockMultipartFile file = new MockMultipartFile(
        "file", "document.pdf", "application/pdf", new byte[1024 * 1024]
    );

    when(fileValidationService.isValidExtension("pdf")).thenReturn(true);
    when(fileValidationService.isValidMimeType("application/pdf", "pdf")).thenReturn(true);
    when(storageProvider.store(any())).thenReturn("uuid-filename.pdf");
    when(fileMapper.insertAtchFile(any())).thenReturn(1);

    // When: 파일 업로드
    AtchFileVO result = fileService.uploadFiles(Arrays.asList(file));

    // Then: ATCH_FILE_ID 생성
    assertThat(result.getAtchFileId()).isNotNull();
    assertThat(result.getFiles()).hasSize(1);
    verify(storageProvider).store(any());
    verify(fileMapper).insertFileDetail(any());
}

@Test
@DisplayName("G-SFR-FL-004: WHEN 금지된 파일 확장자 업로드 THE SYSTEM SHALL 거부 (MUST)")
void testG_Sfr_Fl_004_WhenUploadInvalidExtension_SystemShallReject() {
    // Given: .sh 파일
    MockMultipartFile file = new MockMultipartFile(
        "file", "script.sh", "application/x-shellscript", new byte[100]
    );

    when(fileValidationService.isValidExtension("sh")).thenReturn(false);

    // When & Then: 파일 업로드 시 예외 발생
    assertThatThrownBy(() -> fileService.uploadFiles(Arrays.asList(file)))
        .isInstanceOf(IllegalArgumentException.class)
        .hasMessage("INVALID_FILE_TYPE");
}
```

### 8.4 테스트 커버리지 목표

| 컴포넌트 | 목표 커버리지 | 현재 | 상태 |
|----------|--------------|------|------|
| MenuService | 80% | 0% | 🔄 |
| BoardService | 80% | 0% | 🔄 |
| PostService | 80% | 0% | 🔄 |
| FileService | 80% | 0% | 🔄 |
| ReplyService | 80% | 0% | 🔄 |
| MenuTree (React) | 80% | 0% | 🔄 |
| PostEditor (React) | 80% | 0% | 🔄 |
| **전체** | **80%** | **0%** | 🔄 |

### 8.5 TDD 품질 메트릭

| 항목 | 목표 | 현재 상태 |
|------|------|----------|
| RED-GREEN-REFACTOR 준수 | 100% | 🔄 진행 중 |
| 단위 테스트 커버리지 | 80%+ | 🔄 진행 중 |
| 통합 테스트 커버리지 | 60%+ | 🔄 진행 중 |
| 테스트 실행 시간 | < 5분 | 🔄 진행 중 |
| Flaky 테스트 | 0개 | 🔄 진행 중 |
