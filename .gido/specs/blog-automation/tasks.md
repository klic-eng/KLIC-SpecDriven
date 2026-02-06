---
spec_id: "blog-automation"
version: "1.0.0"
status: in_progress
---

# 블로그 자동화 시스템 - 태스크 목록

## Phase 0: 스펙 및 설계 (완료)

### 0.1 요구사항 분석
- [x] 요구사항 정의 (requirements.md)
- [x] 설계 문서 작성 (design.md)
- [x] 인수 조건 정의 (acceptance.md)
- [x] RTM 작성

### 0.2 아키텍처 설계
- [x] 시스템 아키텍처 정의
- [x] 데이터 모델 설계
- [x] API 엔드포인트 설계
- [x] 프론트엔드 컴포넌트 구조 설계

---

## Section 2: 의존성 (Dependency Tree)

```mermaid
graph TD
    subgraph Frontend["Frontend Modules"]
        AccountsPage["AccountsPage"]
        EditorPage["EditorPage"]
        PublishPage["PublishPage"]
        HistoryPage["HistoryPage"]
    end

    subgraph Backend["Backend Modules"]
        AccountHandler["accounts.rs"]
        PostHandler["posts.rs"]
        PublishHandler["publish.rs"]
        ScheduleHandler["schedule.rs"]
    end

    subgraph Services["Services"]
        NaverService["naver.rs"]
        TistoryService["tistory.rs"]
        DBSchema["db/schema.rs"]
    end

    AccountsPage --> AccountHandler
    EditorPage --> PostHandler
    PublishPage --> PublishHandler
    HistoryPage --> PostHandler

    AccountHandler --> DBSchema
    PostHandler --> DBSchema
    PublishHandler --> NaverService
    PublishHandler --> TistoryService
    ScheduleHandler --> PublishHandler
```

---

## Phase 1: MVP (✅)

### 1.1 프로젝트 설정
- [ ] 백엔드 모듈 구조 생성 (src/commands/blog/)
- [ ] 프론트엔드 라우트 추가 (/blog)
- [ ] SQLite 테이블 마이그레이션

### 1.2 계정 연동 (G-SFR-AUTH-*)
- [ ] 네이버 OAuth 2.0 클라이언트 구현
- [ ] 티스토리 OAuth 2.0 클라이언트 구현
- [ ] 토큰 암호화 저장/갱신 로직
- [ ] 계정 연동 UI 컴포넌트

### 1.3 글 작성 에디터 (G-SFR-EDIT-*)
- [ ] 마크다운 에디터 컴포넌트 (react-md-editor)
- [ ] 실시간 미리보기
- [ ] 이미지 업로드 (드래그앤드롭)
- [ ] 글 CRUD API

### 1.4 단일 발행 (G-SFR-PUB-*)
- [ ] 네이버 블로그 발행 API 연동
- [ ] 티스토리 발행 API 연동
- [ ] 발행 결과 처리 (성공/실패)
- [ ] 발행 UI

### 1.5 발행 이력 (G-SFR-HIST-*)
- [ ] 발행 이력 조회 API
- [ ] 플랫폼별 필터링
- [ ] 이력 목록 UI

---

## Phase 2: Core (🔵)

### 2.1 크로스포스팅 (G-SFR-CROSS-*)
- [ ] 다중 플랫폼 동시 발행 로직
- [ ] 플랫폼별 HTML 변환
- [ ] 부분 성공 처리
- [ ] 크로스포스팅 UI

### 2.2 예약 발행 (G-SFR-SCHED-*)
- [ ] 예약 큐 DB 스키마
- [ ] Tokio 기반 스케줄러
- [ ] 예약 등록/취소 API
- [ ] 예약 관리 UI

### 2.3 임시 저장 (G-SFR-EDIT-004)
- [ ] 자동 저장 로직 (30초)
- [ ] 임시 저장 복구 UI

---

## 진행 상황

| Phase | 완료 | 전체 | 진행률 |
|-------|------|------|--------|
| 스펙/설계 | 8 | 8 | 100% |
| MVP | 0 | 17 | 0% |
| Core | 0 | 10 | 0% |
| **전체** | 8 | 35 | 23% |
