# edu-homepage-platform/phase-2-content: Technical Design

---
spec_id: "edu-homepage-platform/phase-2-content"
phase: "design"
version: "1.0.0"
created_at: "2026-01-27"
updated_at: "2026-01-27"

# 자동화용 컴포넌트 테이블
components:
  # Backend
  - { id: COMP-BE-001, name: MenuService, type: service, status: pending }
  - { id: COMP-BE-002, name: MenuController, type: controller, status: pending }
  - { id: COMP-BE-003, name: BoardService, type: service, status: pending }
  - { id: COMP-BE-004, name: BoardController, type: controller, status: pending }
  - { id: COMP-BE-005, name: PostService, type: service, status: pending }
  - { id: COMP-BE-006, name: PostController, type: controller, status: pending }
  - { id: COMP-BE-007, name: FileService, type: service, status: pending }
  - { id: COMP-BE-008, name: FileController, type: controller, status: pending }
  - { id: COMP-BE-009, name: ReplyService, type: service, status: pending }
  - { id: COMP-BE-010, name: StorageProvider, type: storage, status: pending }
  # Frontend
  - { id: COMP-FE-001, name: MenuTree, type: component, status: pending }
  - { id: COMP-FE-002, name: MenuForm, type: component, status: pending }
  - { id: COMP-FE-003, name: BoardList, type: component, status: pending }
  - { id: COMP-FE-004, name: PostList, type: component, status: pending }
  - { id: COMP-FE-005, name: PostView, type: component, status: pending }
  - { id: COMP-FE-006, name: PostEditor, type: component, status: pending }
  - { id: COMP-FE-007, name: FileUploader, type: component, status: pending }
  - { id: COMP-FE-008, name: CommentList, type: component, status: pending }
  - { id: COMP-FE-009, name: useMenuStore, type: store, status: pending }
  - { id: COMP-FE-010, name: useBoardStore, type: store, status: pending }

# 파일 매핑
file_mapping:
  # Backend
  - { component: COMP-BE-001, path: "src/main/java/egovframework/edu/menu/service/MenuService.java" }
  - { component: COMP-BE-002, path: "src/main/java/egovframework/edu/menu/web/MenuController.java" }
  - { component: COMP-BE-003, path: "src/main/java/egovframework/edu/board/service/BoardService.java" }
  - { component: COMP-BE-004, path: "src/main/java/egovframework/edu/board/web/BoardController.java" }
  - { component: COMP-BE-005, path: "src/main/java/egovframework/edu/post/service/PostService.java" }
  - { component: COMP-BE-006, path: "src/main/java/egovframework/edu/post/web/PostController.java" }
  - { component: COMP-BE-007, path: "src/main/java/egovframework/edu/file/service/FileService.java" }
  - { component: COMP-BE-008, path: "src/main/java/egovframework/edu/file/web/FileController.java" }
  - { component: COMP-BE-009, path: "src/main/java/egovframework/edu/post/service/ReplyService.java" }
  - { component: COMP-BE-010, path: "src/main/java/egovframework/edu/file/storage/StorageProvider.java" }
  # Frontend
  - { component: COMP-FE-001, path: "frontend/src/components/admin/MenuTree.tsx" }
  - { component: COMP-FE-002, path: "frontend/src/components/admin/MenuForm.tsx" }
  - { component: COMP-FE-003, path: "frontend/src/components/admin/BoardList.tsx" }
  - { component: COMP-FE-004, path: "frontend/src/components/board/PostList.tsx" }
  - { component: COMP-FE-005, path: "frontend/src/components/board/PostView.tsx" }
  - { component: COMP-FE-006, path: "frontend/src/components/board/PostEditor.tsx" }
  - { component: COMP-FE-007, path: "frontend/src/components/common/FileUploader.tsx" }
  - { component: COMP-FE-008, path: "frontend/src/components/board/CommentList.tsx" }
  - { component: COMP-FE-009, path: "frontend/src/stores/menuStore.ts" }
  - { component: COMP-FE-010, path: "frontend/src/stores/boardStore.ts" }

# 의존성
dependencies:
  external:
    - { name: "tiptap", version: "2.x", purpose: "WYSIWYG Editor" }
    - { name: "@dnd-kit/core", version: "6.x", purpose: "Drag and Drop" }
    - { name: "owasp-java-html-sanitizer", version: "20240325.1", purpose: "XSS Prevention" }
  internal:
    - { spec_id: "edu-homepage-platform/phase-1-auth", component: "AuthService" }
---

## 1. Architecture Overview (아키텍처 개요)

### 1.1 시스템 컨텍스트

Phase 2는 Phase 1의 인증/권한 시스템 위에 콘텐츠 관리 기능을 구축한다.

```mermaid
graph TB
    User[사용자]
    Admin[관리자]
    Phase2[Phase 2: 콘텐츠 관리]
    Phase1[Phase 1: 인증/권한]
    Storage[Storage<br>Local/S3/NAS]
    DB[(PostgreSQL)]

    User --> Phase2
    Admin --> Phase2
    Phase2 --> Phase1
    Phase2 --> Storage
    Phase2 --> DB
```

### 1.2 고수준 설계

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           Presentation Layer                                 │
│  ┌────────────────┐  ┌────────────────┐  ┌────────────────┐                 │
│  │  Admin Pages   │  │  Board Pages   │  │   REST API     │                 │
│  │  - Menu Mgmt   │  │  - List        │  │  - /api/v1/*   │                 │
│  │  - Board Mgmt  │  │  - View        │  │                │                 │
│  └────────────────┘  │  - Write       │  └────────────────┘                 │
│                      └────────────────┘                                      │
└─────────────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                            Business Layer                                    │
│  ┌────────────┐  ┌────────────┐  ┌────────────┐  ┌────────────┐            │
│  │   Menu     │  │   Board    │  │    Post    │  │    File    │            │
│  │  Service   │  │  Service   │  │  Service   │  │  Service   │            │
│  └────────────┘  └────────────┘  └────────────┘  └────────────┘            │
│                        │               │               │                     │
│                        └───────────────┼───────────────┘                     │
│                                        ▼                                     │
│                              ┌────────────────┐                              │
│                              │ Reply Service  │                              │
│                              └────────────────┘                              │
└─────────────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                             Data Layer                                       │
│  ┌────────────┐  ┌────────────┐  ┌────────────┐  ┌────────────┐            │
│  │   Menu     │  │   Board    │  │    Post    │  │    File    │            │
│  │   Mapper   │  │   Mapper   │  │   Mapper   │  │   Mapper   │            │
│  └────────────┘  └────────────┘  └────────────┘  └────────────┘            │
│                                        │                                     │
│                                        ▼                                     │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │                        Storage Provider                                 │ │
│  │     LocalStorage  │  S3Storage  │  NASStorage                          │ │
│  └────────────────────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Component Design (컴포넌트 설계)

### 2.1 Backend 컴포넌트

```mermaid
classDiagram
    class MenuService {
        +selectMenuTree(): List~MenuVO~
        +selectMenu(menuId: String): MenuVO
        +insertMenu(menu: MenuVO): void
        +updateMenu(menu: MenuVO): void
        +deleteMenu(menuId: String): void
        +updateMenuOrder(menuList: List~MenuVO~): void
    }

    class BoardService {
        +selectBoardList(searchVO: SearchVO): List~BoardVO~
        +selectBoard(bbsId: String): BoardVO
        +insertBoard(board: BoardVO): void
        +updateBoard(board: BoardVO): void
        +deleteBoard(bbsId: String): void
    }

    class PostService {
        +selectPostList(bbsId: String, searchVO: SearchVO): List~PostVO~
        +selectPost(nttId: Long): PostVO
        +insertPost(post: PostVO): Long
        +updatePost(post: PostVO): void
        +deletePost(nttId: Long): void
        +increaseReadCount(nttId: Long): void
    }

    class FileService {
        +uploadFiles(files: MultipartFile[]): AtchFileVO
        +downloadFile(atchFileId: String, fileSn: int): Resource
        +deleteFile(atchFileId: String, fileSn: int): void
        +selectFileList(atchFileId: String): List~FileVO~
    }

    class ReplyService {
        +selectReplyList(nttId: Long): List~ReplyVO~
        +insertReply(reply: ReplyVO): Long
        +updateReply(reply: ReplyVO): void
        +deleteReply(replyId: Long): void
    }

    class StorageProvider {
        <<interface>>
        +store(file: MultipartFile): String
        +load(filename: String): Resource
        +delete(filename: String): void
    }

    class LocalStorageProvider {
        +store(file: MultipartFile): String
        +load(filename: String): Resource
        +delete(filename: String): void
    }

    class S3StorageProvider {
        +store(file: MultipartFile): String
        +load(filename: String): Resource
        +delete(filename: String): void
    }

    PostService --> BoardService
    PostService --> FileService
    PostService --> ReplyService
    FileService --> StorageProvider
    StorageProvider <|.. LocalStorageProvider
    StorageProvider <|.. S3StorageProvider
```

### 2.2 Frontend 컴포넌트

```mermaid
classDiagram
    class MenuTree {
        +menuList: MenuVO[]
        +onSelect(menu: MenuVO): void
        +onDrop(dragId: string, targetId: string): void
        +render(): JSX
    }

    class MenuForm {
        +menu: MenuVO
        +onSubmit(menu: MenuVO): void
        +render(): JSX
    }

    class PostList {
        +bbsId: string
        +posts: PostVO[]
        +pagination: Pagination
        +onPageChange(page: number): void
        +render(): JSX
    }

    class PostView {
        +post: PostVO
        +files: FileVO[]
        +onEdit(): void
        +onDelete(): void
        +render(): JSX
    }

    class PostEditor {
        +content: string
        +onChange(content: string): void
        +onImageUpload(file: File): Promise~string~
        +render(): JSX
    }

    class FileUploader {
        +files: File[]
        +maxFiles: number
        +maxSize: number
        +allowedTypes: string[]
        +onUpload(files: File[]): void
        +onRemove(index: number): void
        +render(): JSX
    }

    class CommentList {
        +nttId: number
        +comments: ReplyVO[]
        +onAdd(content: string): void
        +onEdit(replyId: number, content: string): void
        +onDelete(replyId: number): void
        +render(): JSX
    }

    class useMenuStore {
        +menuTree: MenuVO[]
        +selectedMenu: MenuVO
        +fetchMenuTree(): Promise~void~
        +createMenu(menu: MenuVO): Promise~void~
        +updateMenu(menu: MenuVO): Promise~void~
        +deleteMenu(menuId: string): Promise~void~
    }

    class useBoardStore {
        +boards: BoardVO[]
        +currentBoard: BoardVO
        +posts: PostVO[]
        +currentPost: PostVO
        +fetchBoards(): Promise~void~
        +fetchPosts(bbsId: string): Promise~void~
        +createPost(post: PostVO): Promise~void~
    }

    MenuTree --> useMenuStore
    MenuForm --> useMenuStore
    PostList --> useBoardStore
    PostView --> useBoardStore
    PostEditor --> FileUploader
    PostView --> CommentList
```

### 2.3 컴포넌트 설명

| ID | 컴포넌트 | 책임 | 의존성 |
|----|----------|------|--------|
| COMP-BE-001 | MenuService | 메뉴 트리 CRUD, 순서 변경 | MenuMapper |
| COMP-BE-002 | MenuController | 메뉴 API 엔드포인트 | MenuService |
| COMP-BE-003 | BoardService | 게시판 CRUD | BoardMapper |
| COMP-BE-004 | BoardController | 게시판 API 엔드포인트 | BoardService |
| COMP-BE-005 | PostService | 게시글 CRUD, 조회수 | PostMapper, FileService |
| COMP-BE-006 | PostController | 게시글 API 엔드포인트 | PostService |
| COMP-BE-007 | FileService | 파일 업로드/다운로드 | StorageProvider, FileMapper |
| COMP-BE-008 | FileController | 파일 API 엔드포인트 | FileService |
| COMP-BE-009 | ReplyService | 댓글 CRUD | ReplyMapper |
| COMP-BE-010 | StorageProvider | 파일 저장소 추상화 | - |
| COMP-FE-001 | MenuTree | 드래그앤드롭 트리 | @dnd-kit, useMenuStore |
| COMP-FE-002 | MenuForm | 메뉴 등록/수정 폼 | useMenuStore |
| COMP-FE-003 | BoardList | 게시판 목록 테이블 | useBoardStore |
| COMP-FE-004 | PostList | 게시글 목록 | useBoardStore |
| COMP-FE-005 | PostView | 게시글 상세 | useBoardStore |
| COMP-FE-006 | PostEditor | TipTap WYSIWYG | @tiptap, FileUploader |
| COMP-FE-007 | FileUploader | 드래그앤드롭 업로드 | - |
| COMP-FE-008 | CommentList | 댓글 목록/작성 | useBoardStore |
| COMP-FE-009 | useMenuStore | 메뉴 상태 관리 | Zustand |
| COMP-FE-010 | useBoardStore | 게시판/글 상태 관리 | Zustand |

---

## 3. Data Model (데이터 모델)

### 3.1 엔티티 설계

```mermaid
erDiagram
    COMTN_MENU {
        string MENU_ID PK
        string MENU_NM
        string MENU_URL
        string UPPER_MENU_ID FK
        int MENU_ORDR
        int MENU_DPTH
        string MENU_TY
        char USE_AT
    }

    COMTN_BBS {
        string BBS_ID PK
        string BBS_NM
        string BBS_TY_CODE
        char USE_AT
        char FILE_ATCH_AT
        char REPLY_AT
    }

    COMTN_NTT {
        bigint NTT_ID PK
        string BBS_ID FK
        int NTT_NO
        string NTT_SJ
        text NTT_CN
        string WRTER_ID FK
        int RDCNT
        char NOTICE_AT
        string ATCH_FILE_ID FK
    }

    COMTN_REPLY {
        bigint REPLY_ID PK
        bigint NTT_ID FK
        bigint UPPER_REPLY_ID FK
        string REPLY_CN
        string WRTER_ID FK
    }

    COMTN_ATCH_FILE {
        string ATCH_FILE_ID PK
        char USE_AT
    }

    COMTN_FILE_DETAIL {
        string ATCH_FILE_ID FK
        int FILE_SN
        string FILE_STRE_NM
        string ORIGNL_FILE_NM
        bigint FILE_SIZE
    }

    COMTN_MBER {
        string MBER_ID PK
        string MBER_NM
    }

    COMTN_MENU ||--o{ COMTN_MENU : "has children"
    COMTN_BBS ||--o{ COMTN_NTT : "contains"
    COMTN_NTT ||--o{ COMTN_REPLY : "has"
    COMTN_REPLY ||--o{ COMTN_REPLY : "has replies"
    COMTN_NTT }o--|| COMTN_MBER : "written by"
    COMTN_NTT }o--o| COMTN_ATCH_FILE : "attached"
    COMTN_ATCH_FILE ||--o{ COMTN_FILE_DETAIL : "contains"
```

### 3.2 VO 클래스

```java
// 메뉴 VO
@Data
public class MenuVO {
    private String menuId;
    private String menuNm;
    private String menuUrl;
    private String upperMenuId;
    private Integer menuOrdr;
    private Integer menuDpth;
    private String menuTy;  // LINK, BOARD, PAGE
    private String useAt;
    private List<MenuVO> children;  // 하위 메뉴
}

// 게시판 VO
@Data
public class BoardVO {
    private String bbsId;
    private String bbsNm;
    private String bbsTyCode;  // GENERAL, GALLERY, FAQ, QNA
    private String bbsAttrb;
    private String useAt;
    private String fileAtchAt;
    private String replyAt;
    private Integer pageSize;
    private Integer nttCnt;  // 게시글 수 (조회용)
}

// 게시글 VO
@Data
public class PostVO {
    private Long nttId;
    private String bbsId;
    private Integer nttNo;
    private String nttSj;
    private String nttCn;
    private String wrterId;
    private String wrterNm;
    private Integer rdcnt;
    private String noticeAt;
    private String secretAt;
    private String atchFileId;
    private String delAt;
    private LocalDateTime frstRegistDt;
    private List<FileVO> files;  // 첨부파일 (조회용)
    private PostVO prevPost;     // 이전글 (조회용)
    private PostVO nextPost;     // 다음글 (조회용)
}

// 파일 VO
@Data
public class FileVO {
    private String atchFileId;
    private Integer fileSn;
    private String fileStreNm;
    private String orignlFileNm;
    private String fileExtsn;
    private Long fileSize;
    private String fileMg;
    private Integer downCnt;
}

// 댓글 VO
@Data
public class ReplyVO {
    private Long replyId;
    private Long nttId;
    private Long upperReplyId;
    private String replyCn;
    private String wrterId;
    private String wrterNm;
    private String delAt;
    private LocalDateTime frstRegistDt;
    private List<ReplyVO> children;  // 답글
}
```

---

## 4. API Design (API 설계)

### 4.1 메뉴 API

```yaml
# GET /api/v1/menu/selectMenuList.do
# 메뉴 트리 조회
Response:
  status: 200
  body:
    resultCode: "0000"
    resultMsg: "성공"
    data:
      - menuId: "MENU001"
        menuNm: "학교소개"
        menuOrdr: 1
        menuDpth: 1
        children:
          - menuId: "MENU001_01"
            menuNm: "인사말"
            menuOrdr: 1
            menuDpth: 2

# POST /api/v1/menu/insertMenu.do
# 메뉴 등록
Request:
  body:
    menuNm: "새 메뉴"
    menuUrl: "/new-menu"
    upperMenuId: "MENU001"
    menuTy: "LINK"
    useAt: "Y"
Response:
  status: 201
  body:
    resultCode: "0000"
    menuId: "MENU001_03"

# PUT /api/v1/menu/updateMenuOrder.do
# 순서 변경
Request:
  body:
    menuList:
      - menuId: "MENU001_01"
        menuOrdr: 2
      - menuId: "MENU001_02"
        menuOrdr: 1
Response:
  status: 200
```

### 4.2 게시글 API

```yaml
# GET /api/v1/ntt/selectNttList.do
# 게시글 목록
Request:
  params:
    bbsId: "NOTICE"
    pageIndex: 1
    pageSize: 20
    searchCnd: "0"  # 0:제목, 1:내용, 2:작성자
    searchWrd: "검색어"
Response:
  status: 200
  body:
    resultCode: "0000"
    data:
      list:
        - nttId: 123
          nttNo: 50
          nttSj: "공지사항 제목"
          wrterNm: "관리자"
          rdcnt: 100
          frstRegistDt: "2026-01-27T10:00:00"
          hasFile: true
      pagination:
        totalCount: 100
        pageIndex: 1
        pageSize: 20

# POST /api/v1/ntt/insertNtt.do
# 게시글 작성
Request:
  body:
    bbsId: "NOTICE"
    nttSj: "게시글 제목"
    nttCn: "<p>HTML 내용</p>"
    noticeAt: "N"
    atchFileId: "FILE_202601270001"
Response:
  status: 201
  body:
    resultCode: "0000"
    nttId: 124

# GET /api/v1/ntt/selectNtt.do
# 게시글 상세
Request:
  params:
    nttId: 123
Response:
  status: 200
  body:
    resultCode: "0000"
    data:
      nttId: 123
      nttSj: "게시글 제목"
      nttCn: "<p>HTML 내용</p>"
      wrterNm: "관리자"
      rdcnt: 101
      files:
        - fileSn: 1
          orignlFileNm: "document.pdf"
          fileSize: 1048576
      prevPost:
        nttId: 122
        nttSj: "이전 글"
      nextPost:
        nttId: 124
        nttSj: "다음 글"
```

### 4.3 파일 API

```yaml
# POST /api/v1/file/uploadFile.do
# 파일 업로드 (multipart/form-data)
Request:
  files: [file1, file2]
Response:
  status: 200
  body:
    resultCode: "0000"
    data:
      atchFileId: "FILE_202601270001"
      files:
        - fileSn: 1
          orignlFileNm: "document.pdf"
          fileSize: 1048576
          fileMg: "application/pdf"
        - fileSn: 2
          orignlFileNm: "image.jpg"
          fileSize: 524288
          fileMg: "image/jpeg"

# GET /api/v1/file/downloadFile.do
# 파일 다운로드
Request:
  params:
    atchFileId: "FILE_202601270001"
    fileSn: 1
Response:
  status: 200
  headers:
    Content-Type: "application/pdf"
    Content-Disposition: 'attachment; filename="document.pdf"'
  body: [binary stream]
```

---

## 5. Flow Design (플로우 설계)

### 5.1 게시글 작성 플로우

```mermaid
sequenceDiagram
    participant User
    participant PostEditor
    participant FileUploader
    participant PostService
    participant FileService
    participant Storage
    participant DB

    User->>PostEditor: 게시글 작성

    opt 파일 첨부
        User->>FileUploader: 파일 선택
        FileUploader->>FileService: uploadFiles()
        FileService->>Storage: store(file)
        Storage-->>FileService: filename
        FileService->>DB: INSERT FILE_DETAIL
        DB-->>FileService: OK
        FileService-->>FileUploader: atchFileId
    end

    User->>PostEditor: 저장 버튼 클릭
    PostEditor->>PostService: insertPost(postVO)
    PostService->>PostService: sanitizeHtml(nttCn)
    PostService->>DB: INSERT NTT
    DB-->>PostService: nttId
    PostService-->>PostEditor: nttId
    PostEditor-->>User: 완료 & 상세 페이지 이동
```

### 5.2 메뉴 순서 변경 플로우

```mermaid
sequenceDiagram
    participant Admin
    participant MenuTree
    participant MenuService
    participant DB

    Admin->>MenuTree: 드래그 시작
    Admin->>MenuTree: 드롭 (순서 변경)
    MenuTree->>MenuTree: reorder(dragId, targetId)
    MenuTree->>MenuService: updateMenuOrder(menuList)

    loop 각 메뉴
        MenuService->>DB: UPDATE MENU_ORDR
    end

    DB-->>MenuService: OK
    MenuService-->>MenuTree: success
    MenuTree-->>Admin: 트리 갱신
```

### 5.3 파일 다운로드 플로우

```mermaid
sequenceDiagram
    participant User
    participant Browser
    participant FileController
    participant FileService
    participant Storage
    participant DB

    User->>Browser: 다운로드 클릭
    Browser->>FileController: GET /downloadFile.do
    FileController->>FileService: downloadFile(atchFileId, fileSn)
    FileService->>DB: SELECT FILE_DETAIL
    DB-->>FileService: FileVO
    FileService->>Storage: load(fileStreNm)
    Storage-->>FileService: Resource
    FileService->>DB: UPDATE DOWN_CNT
    FileService-->>FileController: Resource
    FileController-->>Browser: Stream + Headers
    Browser-->>User: 파일 저장 다이얼로그
```

---

## 6. Directory Structure (디렉토리 구조)

### 6.1 Backend

```
src/main/java/egovframework/edu/
├── menu/
│   ├── domain/
│   │   └── MenuVO.java
│   ├── service/
│   │   ├── MenuService.java
│   │   └── impl/
│   │       └── MenuServiceImpl.java
│   ├── mapper/
│   │   └── MenuMapper.java
│   └── web/
│       └── MenuController.java
├── board/
│   ├── domain/
│   │   └── BoardVO.java
│   ├── service/
│   │   ├── BoardService.java
│   │   └── impl/
│   │       └── BoardServiceImpl.java
│   ├── mapper/
│   │   └── BoardMapper.java
│   └── web/
│       └── BoardController.java
├── post/
│   ├── domain/
│   │   ├── PostVO.java
│   │   └── ReplyVO.java
│   ├── service/
│   │   ├── PostService.java
│   │   ├── ReplyService.java
│   │   └── impl/
│   │       ├── PostServiceImpl.java
│   │       └── ReplyServiceImpl.java
│   ├── mapper/
│   │   ├── PostMapper.java
│   │   └── ReplyMapper.java
│   └── web/
│       └── PostController.java
├── file/
│   ├── domain/
│   │   └── FileVO.java
│   ├── service/
│   │   ├── FileService.java
│   │   └── impl/
│   │       └── FileServiceImpl.java
│   ├── storage/
│   │   ├── StorageProvider.java
│   │   ├── LocalStorageProvider.java
│   │   └── S3StorageProvider.java
│   ├── mapper/
│   │   └── FileMapper.java
│   └── web/
│       └── FileController.java
└── common/
    └── util/
        └── HtmlSanitizer.java

src/main/resources/
├── mapper/
│   └── edu/
│       ├── MenuMapper.xml
│       ├── BoardMapper.xml
│       ├── PostMapper.xml
│       ├── ReplyMapper.xml
│       └── FileMapper.xml
└── application.yml
```

### 6.2 Frontend

```
frontend/src/
├── pages/
│   ├── admin/
│   │   ├── menu/
│   │   │   ├── MenuListPage.tsx
│   │   │   └── MenuFormPage.tsx
│   │   └── board/
│   │       ├── BoardListPage.tsx
│   │       └── BoardFormPage.tsx
│   └── board/
│       ├── [bbsId]/
│       │   ├── index.tsx           # 게시글 목록
│       │   ├── [nttId].tsx         # 게시글 상세
│       │   └── write.tsx           # 게시글 작성
│       └── gallery/
│           └── [bbsId].tsx         # 갤러리 목록
├── components/
│   ├── admin/
│   │   ├── MenuTree.tsx
│   │   ├── MenuForm.tsx
│   │   ├── BoardList.tsx
│   │   └── BoardConfigForm.tsx
│   ├── board/
│   │   ├── PostList.tsx
│   │   ├── PostView.tsx
│   │   ├── PostEditor.tsx
│   │   ├── PostForm.tsx
│   │   ├── CommentList.tsx
│   │   └── GalleryGrid.tsx
│   └── common/
│       ├── FileUploader.tsx
│       ├── Pagination.tsx
│       └── SearchForm.tsx
├── stores/
│   ├── menuStore.ts
│   └── boardStore.ts
├── api/
│   ├── menuApi.ts
│   ├── boardApi.ts
│   ├── postApi.ts
│   └── fileApi.ts
└── types/
    ├── menu.ts
    ├── board.ts
    ├── post.ts
    └── file.ts
```

---

## 7. Technology Decisions (기술 결정)

| 결정 | 선택 | 대안 | 선택 이유 |
|------|------|------|-----------|
| WYSIWYG Editor | TipTap 2.x | CKEditor 5, Quill | 경량, React 친화적, 확장성 |
| Drag & Drop | @dnd-kit | react-beautiful-dnd | 접근성, 성능, 유지보수 |
| HTML Sanitizer | OWASP Java HTML Sanitizer | Jsoup | 보안 전문 라이브러리, XSS 방지 |
| 파일 스토리지 | Strategy Pattern | 하드코딩 | 환경별 스토리지 교체 용이 |
| 상태 관리 | Zustand | Redux, Recoil | 간결함, 보일러플레이트 최소 |

---

## 8. Security Considerations (보안 고려사항)

| 위협 | 완화 방안 |
|------|-----------|
| XSS (Stored) | OWASP HTML Sanitizer로 게시글 내용 필터링 |
| 파일 업로드 공격 | 확장자 화이트리스트, MIME 검증, 파일명 UUID 변환 |
| 경로 탐색 (Path Traversal) | 파일명에서 ../.. 제거, 저장 경로 고정 |
| 무단 접근 | 게시판별 권한 검증, @PreAuthorize 적용 |
| CSRF | Spring Security CSRF 토큰 |

---

## 9. Performance Considerations (성능 고려사항)

| 지표 | 목표 | 측정 방법 |
|------|------|-----------|
| 게시글 목록 응답 | < 100ms (p95) | 인덱스 활용, 페이징 |
| 파일 업로드 | < 5초 (100MB) | 비동기 처리, 청크 업로드 |
| 메뉴 트리 조회 | < 50ms | 캐시 적용 (Redis) |
| 이미지 썸네일 | < 1초 | 비동기 생성, CDN |

### 9.1 인덱스 전략

```sql
-- 게시글 목록 조회 최적화
CREATE INDEX IDX_NTT_LIST ON COMTN_NTT(BBS_ID, DEL_AT, NOTICE_AT DESC, NTT_NO DESC);

-- 메뉴 트리 조회 최적화
CREATE INDEX IDX_MENU_TREE ON COMTN_MENU(USE_AT, MENU_DPTH, MENU_ORDR);

-- 파일 조회 최적화
CREATE INDEX IDX_FILE_ATCH ON COMTN_FILE_DETAIL(ATCH_FILE_ID, FILE_SN);
```

### 9.2 캐시 전략

```java
@Cacheable(value = "menuTree", key = "'all'")
public List<MenuVO> selectMenuTree() { ... }

@CacheEvict(value = "menuTree", allEntries = true)
public void updateMenu(MenuVO menu) { ... }
```

---

## 10. Requirements Traceability Matrix (요구사항 추적 매트릭스)

### 10.1 RTM 개요

| 구분 | 전체 | 완료 | 진행 중 | 미완료 | 완료율 |
|------|------|------|---------|--------|--------|
| 기능 요구사항 (G-SFR-*) | 27 | 0 | 0 | 27 | 0% |
| 인터페이스 (G-INR-*) | 7 | 0 | 0 | 7 | 0% |
| 데이터 (G-DAR-*) | 5 | 0 | 0 | 5 | 0% |
| 보안 (G-SER-*) | 4 | 0 | 0 | 4 | 0% |
| 헌법 (G-COR-*) | 2 | 0 | 0 | 2 | 0% |
| **합계** | **45** | **0** | **0** | **45** | **0%** |

### 10.2 요구사항 → 컴포넌트 매핑

| 요구사항 ID | 컴포넌트 | 상태 |
|-------------|---------|------|
| G-SFR-MN-001 | COMP-BE-001 (MenuService) | pending |
| G-SFR-MN-002 | COMP-BE-001 (MenuService) | pending |
| G-SFR-MN-003 | COMP-BE-001 (MenuService) | pending |
| G-SFR-MN-004 | COMP-BE-001 (MenuService) | pending |
| G-SFR-MN-005 | COMP-BE-001 (MenuService) | pending |
| G-SFR-MN-006 | COMP-BE-001 (MenuService) | pending |
| G-SFR-MN-007 | COMP-BE-001 (MenuService) | pending |
| G-SFR-BB-001 | COMP-BE-003 (BoardService) | pending |
| G-SFR-BB-002 | COMP-BE-003 (BoardService) | pending |
| G-SFR-BB-003 | COMP-BE-003 (BoardService) | pending |
| G-SFR-BB-004 | COMP-BE-003 (BoardService) | pending |
| G-SFR-BB-005 | COMP-BE-003 (BoardService) | pending |
| G-SFR-BB-006 | COMP-BE-003 (BoardService) | pending |
| G-SFR-NT-001 | COMP-BE-005 (PostService) | pending |
| G-SFR-NT-002 | COMP-BE-005 (PostService) | pending |
| G-SFR-NT-003 | COMP-BE-005 (PostService) | pending |
| G-SFR-NT-004 | COMP-BE-005 (PostService) | pending |
| G-SFR-NT-005 | COMP-BE-005 (PostService) | pending |
| G-SFR-NT-006 | COMP-FE-006 (PostEditor) | pending |
| G-SFR-NT-007 | COMP-BE-009 (ReplyService) | pending |
| G-SFR-NT-008 | COMP-BE-005 (PostService) | pending |
| G-SFR-FL-001 | COMP-BE-007 (FileService) | pending |
| G-SFR-FL-002 | COMP-BE-007 (FileService) | pending |
| G-SFR-FL-003 | COMP-BE-007 (FileService) | pending |
| G-SFR-FL-004 | COMP-BE-007 (FileService) | pending |
| G-SFR-FL-005 | COMP-BE-007 (FileService) | pending |
| G-INR-001 | COMP-BE-002 (MenuController) | pending |
| G-INR-002 | COMP-BE-004 (BoardController) | pending |
| G-INR-003 | COMP-BE-006 (PostController) | pending |
| G-INR-004 | COMP-BE-008 (FileController) | pending |
| G-INR-005 | COMP-FE-001 (MenuTree), COMP-FE-002 (MenuForm) | pending |
| G-INR-006 | COMP-FE-003 (BoardList) | pending |
| G-INR-007 | COMP-FE-004 (PostList), COMP-FE-005 (PostView) | pending |
| G-DAR-001 | COMTN_MENU 테이블 | pending |
| G-DAR-002 | COMTN_BBS 테이블 | pending |
| G-DAR-003 | COMTN_NTT 테이블 | pending |
| G-DAR-004 | COMTN_ATCH_FILE, COMTN_FILE_DETAIL 테이블 | pending |
| G-DAR-005 | COMTN_REPLY 테이블 | pending |
| G-SER-001 | Spring Security Config | pending |
| G-SER-002 | FileService 검증 로직 | pending |
| G-SER-003 | HtmlSanitizer | pending |
| G-SER-004 | CSRF Token | pending |
| G-COR-CONST-001 | 단위 테스트 | pending |
| G-COR-CONST-002 | 환경변수 설정 | pending |

### 10.3 컴포넌트 → 파일 매핑 (구현 추적)

| 컴포넌트 | 파일 경로 | 상태 |
|---------|-----------|------|
| COMP-BE-001 | src/main/java/egovframework/edu/menu/service/MenuService.java | pending |
| COMP-BE-002 | src/main/java/egovframework/edu/menu/web/MenuController.java | pending |
| COMP-BE-003 | src/main/java/egovframework/edu/board/service/BoardService.java | pending |
| COMP-BE-004 | src/main/java/egovframework/edu/board/web/BoardController.java | pending |
| COMP-BE-005 | src/main/java/egovframework/edu/post/service/PostService.java | pending |
| COMP-BE-006 | src/main/java/egovframework/edu/post/web/PostController.java | pending |
| COMP-BE-007 | src/main/java/egovframework/edu/file/service/FileService.java | pending |
| COMP-BE-008 | src/main/java/egovframework/edu/file/web/FileController.java | pending |
| COMP-BE-009 | src/main/java/egovframework/edu/post/service/ReplyService.java | pending |
| COMP-BE-010 | src/main/java/egovframework/edu/file/storage/StorageProvider.java | pending |
| COMP-FE-001 | frontend/src/components/admin/MenuTree.tsx | pending |
| COMP-FE-002 | frontend/src/components/admin/MenuForm.tsx | pending |
| COMP-FE-003 | frontend/src/components/admin/BoardList.tsx | pending |
| COMP-FE-004 | frontend/src/components/board/PostList.tsx | pending |
| COMP-FE-005 | frontend/src/components/board/PostView.tsx | pending |
| COMP-FE-006 | frontend/src/components/board/PostEditor.tsx | pending |
| COMP-FE-007 | frontend/src/components/common/FileUploader.tsx | pending |
| COMP-FE-008 | frontend/src/components/board/CommentList.tsx | pending |
| COMP-FE-009 | frontend/src/stores/menuStore.ts | pending |
| COMP-FE-010 | frontend/src/stores/boardStore.ts | pending |

### 10.4 테스트 커버리지 매트릭스

| 컴포넌트 | 단위 테스트 | 통합 테스트 | E2E 테스트 | 커버리지 |
|---------|-----------|-------------|-----------|----------|
| MenuService | 0% | 0% | 0% | 0% |
| BoardService | 0% | 0% | 0% | 0% |
| PostService | 0% | 0% | 0% | 0% |
| FileService | 0% | 0% | 0% | 0% |
| ReplyService | 0% | 0% | 0% | 0% |
| MenuTree | 0% | 0% | 0% | 0% |
| PostEditor | 0% | 0% | 0% | 0% |
| **전체** | **0/45** | **0/45** | **0/45** | **0%** |

---

## 11. Design Review Checklist (설계 검토 체크리스트)

### 11.1 아키텍처 검토

- [ ] 계층별 책임 분리 (Presentation → Business → Data)
- [ ] 의존성 방향 (상위 계층 → 하위 계층)
- [ ] 인터페이스 추상화 (StorageProvider)
- [ ] 순환 의존성 없음

### 11.2 데이터 모델 검토

- [ ] 정규화 (제1정규형, 제2정규형, 제3정규형)
- [ ] 기본키 설정 (단일 컬럼, 조합)
- [ ] 외래키 제약조건
- [ ] 인덱스 전략 (조회 쿼리 기반)
- [ ] 삭제 전략 (물리 삭제 vs 논리 삭제)

### 11.3 API 설계 검토

- [ ] RESTful 원칙 준수
- [ ] HTTP 메서드 적절성 (GET, POST, PUT, DELETE)
- [ ] 응답 코드 일관성 (200, 201, 400, 401, 403, 404, 500)
- [ ] 요청/응답 포맷 (JSON)
- [ ] 에러 처리 일관성

### 11.4 보안 설계 검토

- [ ] 인증/권한 검증 (@PreAuthorize)
- [ ] 입력 검증 (@Valid, @NotNull)
- [ ] XSS 방지 (HTML Sanitizer)
- [ ] SQL Injection 방지 (MyBatis #{})
- [ ] 파일 업로드 검증 (확장자, MIME, 크기)

### 11.5 성능 설계 검토

- [ ] N+1 쿼리 방지
- [ ] 인덱스 활용
- [ ] 페이징 처리
- [ ] 캐싱 전략 (Redis)
- [ ] 비동기 처리 (파일 업로드)

### 11.6 UI/UX 설계 검토

- [ ] 반응형 디자인 (모바일 지원)
- [ ] 접근성 (WCAG 2.1 AA)
- [ ] 키보드 네비게이션
- [ ] 로딩 상태 표시
- [ ] 에러 메시지 사용자 친화적
