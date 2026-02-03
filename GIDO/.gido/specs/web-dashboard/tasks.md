# Web Dashboard - 구현 작업 목록

---
spec_id: "web-dashboard"
phase: "tasks"
version: "1.0.0"
---

## MVP 티어 작업

### Phase 1: 프로젝트 설정

- [x] **TASK-001**: Vite + React + TypeScript 프로젝트 초기화
  - `npm create vite@latest web -- --template react-ts`
  - 관련: G-COR-TECH-001, G-COR-TECH-002, G-COR-TECH-003

- [x] **TASK-002**: Tailwind CSS v4 설정
  - 관련: G-COR-TECH-004

- [x] **TASK-003**: React Router 설정
  - 라우트: `/`, `/specs`, `/specs/:id`, `/constitution`, `/sync`

- [x] **TASK-004**: React Query 설정
  - QueryClient 초기화
  - API 클라이언트 구성

- [x] **TASK-005**: 다크/라이트 모드 구현
  - useTheme 훅
  - Tailwind dark mode
  - 관련: G-USR-UI-001

### Phase 2: Backend API

- [x] **TASK-010**: web.rs 명령어 구조 생성
  - `gido web` 서브커맨드
  - `--port`, `--open` 옵션
  - 관련: G-SFR-WEB-001, G-SFR-WEB-002, G-SFR-WEB-003, G-SFR-WEB-004

- [x] **TASK-011**: Axum 서버 설정
  - 포트 5555 바인딩
  - CORS 설정

- [x] **TASK-012**: GET /api/dashboard 구현
  - 대시보드 요약 데이터
  - 관련: G-INR-API-001, G-DAR-API-002

- [x] **TASK-013**: GET /api/specs 구현
  - 스펙 목록 반환
  - 필터링 지원
  - 관련: G-INR-API-001, G-DAR-API-001

- [x] **TASK-014**: GET /api/specs/:id 구현
  - 스펙 상세 + 요구사항 목록
  - 마크다운 콘텐츠 반환

- [x] **TASK-015**: GET /api/constitution 구현
  - 기존 sync constitution 로직 재사용
  - 관련: G-SFR-CONST-001, G-SFR-CONST-002

- [x] **TASK-016**: GET /api/sync 구현
  - 기존 sync check 로직 재사용
  - 관련: G-SFR-SYNC-001, G-SFR-SYNC-002

- [x] **TASK-017**: 정적 파일 서빙 구현
  - include_dir! 매크로로 web/dist 임베드
  - SPA fallback (index.html)
  - 관련: G-INR-STATIC-001

### Phase 3: 레이아웃 컴포넌트

- [x] **TASK-020**: Layout 컴포넌트 구현
  - 사이드바 + 메인 콘텐츠 영역
  - 관련: G-USR-UI-002

- [x] **TASK-021**: Sidebar 컴포넌트 구현
  - 네비게이션 링크
  - 활성 상태 표시
  - 관련: G-USR-UI-003

- [x] **TASK-022**: Header 컴포넌트 구현
  - 로고/제목
  - 테마 토글 버튼
  - 검색 입력

### Phase 4: Dashboard 페이지

- [x] **TASK-030**: StatCard 컴포넌트 구현
  - 숫자 + 레이블
  - 상태별 색상 (success/warning/error)
  - 관련: G-SFR-DASH-001

- [x] **TASK-031**: Dashboard 페이지 구현
  - 스펙 수, 헌법 준수율, 동기화율 표시
  - 관련: G-SFR-DASH-001, G-SFR-DASH-002

- [x] **TASK-032**: RecentSpecs 컴포넌트 구현
  - 최근 변경 스펙 5개
  - 관련: G-SFR-DASH-002

### Phase 5: Spec 페이지

- [x] **TASK-040**: SpecTable 컴포넌트 구현
  - 테이블 형태 스펙 목록
  - 정렬 기능
  - 관련: G-SFR-SPEC-001, G-SFR-SPEC-002

- [x] **TASK-041**: TierBadge 컴포넌트 구현
  - MVP(✅초록), Core(🔵파랑), Product(🟡노랑), RFP(🔴빨강)
  - 관련: G-SFR-DETAIL-003

- [x] **TASK-042**: SpecList 페이지 구현
  - 스펙 테이블
  - 클릭 시 상세 페이지 이동
  - 관련: G-SFR-SPEC-001

- [x] **TASK-043**: MarkdownRenderer 컴포넌트 구현
  - react-markdown 사용
  - 요구사항 ID 하이라이트
  - 관련: G-SFR-DETAIL-002, G-SFR-DETAIL-003

- [x] **TASK-044**: SpecDetail 페이지 구현
  - 메타데이터 헤더
  - 마크다운 렌더링
  - 관련: G-SFR-DETAIL-001, G-SFR-DETAIL-002

### Phase 6: Constitution 페이지

- [x] **TASK-050**: ComplianceGauge 컴포넌트 구현
  - 원형/반원 게이지
  - 퍼센트 표시
  - 관련: G-SFR-CONST-001

- [x] **TASK-051**: ViolationList 컴포넌트 구현
  - 심각도별 색상
  - 스펙 링크
  - 관련: G-SFR-CONST-002

- [x] **TASK-052**: Constitution 페이지 구현
  - 준수율 게이지
  - 위반 목록
  - 관련: G-SFR-CONST-001, G-SFR-CONST-002

### Phase 7: Sync 페이지

- [x] **TASK-060**: SyncProgress 컴포넌트 구현
  - 프로그레스 바
  - 구현/미구현 카운트
  - 관련: G-SFR-SYNC-001

- [x] **TASK-061**: RequirementStatus 컴포넌트 구현
  - 구현됨/미구현 탭
  - 요구사항 ID 목록
  - 관련: G-SFR-SYNC-002

- [x] **TASK-062**: SyncStatus 페이지 구현
  - 동기화율 표시
  - 구현/미구현 목록
  - 관련: G-SFR-SYNC-001, G-SFR-SYNC-002

### Phase 8: 빌드 및 테스트

- [x] **TASK-070**: 프로덕션 빌드 설정
  - Vite 빌드 최적화
  - include_dir! 경로 설정

- [ ] **TASK-071**: 초기 로딩 성능 확인
  - 3초 이내 로딩
  - 관련: G-PER-LOAD-001

- [ ] **TASK-072**: 브라우저 호환성 테스트
  - Chrome, Firefox, Safari, Edge
  - 관련: G-COR-COMPAT-001

---

## Core 티어 작업

### Phase 9: 검색 및 필터

- [ ] **TASK-080**: SearchInput 컴포넌트 구현
  - 디바운스 처리
  - 관련: G-SFR-SPEC-003

- [ ] **TASK-081**: FilterDropdown 컴포넌트 구현
  - 티어 필터
  - 상태 필터
  - 관련: G-SFR-SPEC-004

- [ ] **TASK-082**: 스펙 목록 필터링 연동
  - URL 쿼리 파라미터
  - React Query 캐시

### Phase 10: 탭 및 차트

- [x] **TASK-090**: Tabs 컴포넌트 구현
  - requirements/design/tasks 탭
  - 관련: G-SFR-DETAIL-004

- [x] **TASK-091**: TierChart 컴포넌트 구현
  - 도넛/파이 차트
  - recharts 또는 chart.js
  - 관련: G-SFR-DASH-003

- [x] **TASK-092**: CategoryChart 컴포넌트 구현
  - 바 차트
  - 12-카테고리 표시
  - 관련: G-SFR-DASH-004

### Phase 11: 실시간 업데이트

- [ ] **TASK-100**: 파일 워처 구현 (Backend)
  - notify 크레이트 사용
  - 관련: G-SFR-LIVE-001

- [ ] **TASK-101**: SSE 엔드포인트 구현
  - GET /api/events
  - 파일 변경 알림

- [ ] **TASK-102**: Frontend SSE 연동
  - EventSource 연결
  - React Query 무효화
  - 관련: G-SFR-LIVE-001

### Phase 12: UX 개선

- [ ] **TASK-110**: Breadcrumb 컴포넌트 구현
  - 현재 위치 표시
  - 관련: G-USR-UI-004

- [x] **TASK-111**: orphan 코드 목록 표시
  - Sync 페이지에 추가
  - 관련: G-SFR-SYNC-003

- [ ] **TASK-112**: 헌법 규칙 목록 페이지
  - 규칙별 준수 현황
  - 관련: G-SFR-CONST-004

### Phase 13: 검증 페이지 (Validation)

- [x] **TASK-120**: GET /api/validate 엔드포인트 구현
  - 기존 validate 로직 재사용
  - EARS 형식 검증 결과
  - RFC 2119 키워드 통계
  - 관련: G-SFR-VALID-001, G-SFR-VALID-002

- [x] **TASK-121**: ValidationResult 컴포넌트 구현
  - 에러/경고/통과 카운트
  - 심각도별 색상
  - 관련: G-SFR-VALID-003

- [x] **TASK-122**: Validation 페이지 구현
  - 전체 검증 현황
  - 스펙별 검증 상태 테이블
  - 관련: G-SFR-VALID-001

- [x] **TASK-123**: RFC2119Stats 컴포넌트 구현
  - MUST/SHOULD/MAY 사용 통계
  - 도넛 차트
  - 관련: G-SFR-VALID-002

### Phase 14: Gap 분석 페이지

- [x] **TASK-130**: GET /api/gap 엔드포인트 구현
  - 기존 gap analyze 로직 재사용
  - 스펙별 매치율 계산
  - 관련: G-SFR-GAP-001

- [x] **TASK-131**: GapChart 컴포넌트 구현
  - 스펙별 매치율 바 차트
  - 90%/70% 임계선 표시
  - 관련: G-SFR-GAP-002

- [x] **TASK-132**: GapDetail 컴포넌트 구현
  - 요구사항-구현 매핑 테이블
  - 누락 항목 하이라이트
  - 관련: G-SFR-GAP-003

- [x] **TASK-133**: GapAnalysis 페이지 구현
  - 전체 매치율 게이지
  - 스펙별 매치율 차트
  - 관련: G-SFR-GAP-001, G-SFR-GAP-002

### Phase 15: 품질 분석 페이지 (Quality)

- [x] **TASK-140**: GET /api/quality 엔드포인트 구현
  - 기존 quality trust 로직 재사용
  - TRUST 5 점수 계산
  - 관련: G-SFR-QUAL-001

- [x] **TASK-141**: RadarChart 컴포넌트 구현
  - recharts Radar 사용
  - TRUST 5 지표 시각화
  - 관련: G-SFR-QUAL-002

- [x] **TASK-142**: Quality 페이지 구현
  - TRUST 5 레이더 차트
  - 각 지표별 상세 점수
  - 관련: G-SFR-QUAL-001, G-SFR-QUAL-002

### Phase 16: Phase 진행 페이지

- [x] **TASK-150**: GET /api/phases 엔드포인트 구현
  - 9단계 파이프라인 상태
  - 각 단계 완료율
  - 관련: G-SFR-PHASE-001

- [x] **TASK-151**: PhaseTimeline 컴포넌트 구현
  - 9단계 타임라인 뷰
  - 현재 진행 단계 하이라이트
  - 관련: G-SFR-PHASE-001

- [x] **TASK-152**: PhaseCard 컴포넌트 구현
  - 단계별 프로그레스 바
  - 체크리스트 요약
  - 관련: G-SFR-PHASE-002

- [x] **TASK-153**: PhaseProgress 페이지 구현
  - 9단계 타임라인
  - 단계별 상세 현황
  - 관련: G-SFR-PHASE-001, G-SFR-PHASE-002

### Phase 17: 변경 이력 (Diff)

- [x] **TASK-160**: GET /api/diff/:id 엔드포인트 구현
  - 기존 diff history 로직 재사용
  - Git 기반 변경 이력
  - 관련: G-SFR-DIFF-001

- [x] **TASK-161**: DiffViewer 컴포넌트 구현
  - 추가/삭제/수정 하이라이트
  - 라인 번호 표시
  - 관련: G-SFR-DIFF-002

- [x] **TASK-162**: CommitHistory 컴포넌트 구현
  - 커밋 목록
  - 커밋 메시지 및 날짜
  - 관련: G-SFR-DIFF-001

- [x] **TASK-163**: 스펙 상세에 History 탭 추가
  - 변경 이력 표시
  - 관련: G-SFR-DIFF-001

### Phase 18: 내보내기 (Export)

- [x] **TASK-170**: GET /api/export/:format 엔드포인트 구현
  - 기존 export 로직 재사용
  - HTML, JSON, CSV, Markdown 지원
  - 관련: G-SFR-EXPORT-001, G-SFR-EXPORT-002, G-SFR-EXPORT-003

- [x] **TASK-171**: ExportButton 컴포넌트 구현
  - 드롭다운 메뉴 (HTML/JSON/CSV/Markdown)
  - 파일 다운로드 처리
  - 관련: G-SFR-EXPORT-001

- [x] **TASK-172**: 스펙 상세에 Export 버튼 추가
  - 개별 스펙 내보내기
  - 관련: G-SFR-EXPORT-001

- [ ] **TASK-173**: 스펙 목록에 일괄 Export 추가
  - 선택된 스펙들 내보내기
  - 관련: G-SFR-EXPORT-001

### Phase 19: 고급 검색 페이지

- [x] **TASK-180**: GET /api/search 엔드포인트 구현
  - 기존 search query 로직 재사용
  - 키워드, ID, 태그 검색
  - 관련: G-SFR-SEARCH-001, G-SFR-SEARCH-002, G-SFR-SEARCH-003

- [x] **TASK-181**: SearchPage 컴포넌트 구현
  - 검색 입력
  - 필터 패널 (티어, 상태, 태그)
  - 관련: G-SFR-SEARCH-001

- [x] **TASK-182**: SearchResult 컴포넌트 구현
  - 검색 결과 목록
  - 매칭 텍스트 하이라이트
  - 관련: G-SFR-SEARCH-001

- [x] **TASK-183**: 글로벌 검색 연동
  - Header 검색창 → 검색 페이지
  - 관련: G-SFR-SEARCH-001

---

## Product 티어 작업

### Phase 20: 영향 분석 페이지 (Impact)

- [x] **TASK-200**: GET /api/impact/:id 엔드포인트 구현
  - 기존 impact 로직 재사용
  - 관련: G-SFR-IMPACT-001

- [x] **TASK-201**: ImpactGraph 컴포넌트 구현
  - Mermaid 다이어그램 렌더링
  - 관련: G-SFR-IMPACT-002

- [x] **TASK-202**: ImpactAnalysis 페이지 구현
  - 영향받는 파일 목록
  - 의존성 그래프
  - 관련: G-SFR-IMPACT-001, G-SFR-IMPACT-002

### Phase 21: AI 기본법 준법성 페이지

- [x] **TASK-210**: GET /api/compliance 엔드포인트 구현
  - 기존 compliance 로직 재사용
  - 관련: G-SFR-COMPLY-001

- [x] **TASK-211**: ComplianceCheck 컴포넌트 구현
  - PII 검사 결과
  - 딥페이크 위험도
  - 관련: G-SFR-COMPLY-002, G-SFR-COMPLY-003

- [x] **TASK-212**: AICompliance 페이지 구현
  - AI 기본법 준수 현황
  - 체크리스트
  - 관련: G-SFR-COMPLY-001

### Phase 22: 기획 페이지 (Plan)

- [x] **TASK-220**: GET /api/plan 엔드포인트 구현
  - 기획 세션 목록
  - 관련: G-SFR-PLAN-001

- [x] **TASK-221**: PlanSession 컴포넌트 구현
  - 기획 질문 진행률
  - 응답 현황
  - 관련: G-SFR-PLAN-002

- [x] **TASK-222**: Plan 페이지 구현
  - 기획 세션 목록
  - 진행 상태
  - 관련: G-SFR-PLAN-001, G-SFR-PLAN-002

### Phase 23: 코드 생성 페이지 (Amen)

- [x] **TASK-230**: GET /api/amen 엔드포인트 구현
  - 코드 생성 이력
  - 관련: G-SFR-AMEN-001

- [x] **TASK-231**: AmenHistory 컴포넌트 구현
  - 생성 이력 목록
  - 생성된 파일 목록
  - 관련: G-SFR-AMEN-002

- [x] **TASK-232**: Amen 페이지 구현
  - 코드 생성 이력
  - 스펙별 생성 상태
  - 관련: G-SFR-AMEN-001, G-SFR-AMEN-002

---

## RFP 티어 작업 (CLI CRUD 웹 통합)

### Phase 24: 스펙 CRUD (Spec Management)

- [x] **TASK-240**: POST /api/specs 엔드포인트 구현
  - 새 스펙 생성 (CLI: `gido spec new`)
  - YAML frontmatter 자동 생성
  - 관련: G-SFR-SPEC-CREATE-001

- [x] **TASK-241**: PUT /api/specs/:id 엔드포인트 구현
  - 스펙 내용 수정 (requirements.md, design.md, tasks.md)
  - 메타데이터 업데이트
  - 관련: G-SFR-SPEC-UPDATE-001

- [x] **TASK-242**: DELETE /api/specs/:id 엔드포인트 구현
  - 스펙 삭제 (확인 다이얼로그)
  - 관련 파일 정리
  - 관련: G-SFR-SPEC-DELETE-001

- [x] **TASK-243**: SpecCreateModal 컴포넌트 구현
  - 스펙 생성 모달/폼
  - ID, 제목, 티어, 우선순위, 태그 입력
  - 관련: G-USR-SPEC-CREATE-001

- [ ] **TASK-244**: SpecEditor 컴포넌트 구현
  - 마크다운 에디터 (Monaco Editor 또는 CodeMirror)
  - 실시간 미리보기
  - 자동 저장
  - 관련: G-USR-SPEC-EDIT-001

- [x] **TASK-245**: 스펙 목록에 CRUD 버튼 추가
  - 새 스펙 생성 버튼
  - 삭제 액션 버튼 (DeleteConfirmModal)
  - 관련: G-USR-SPEC-LIST-001

### Phase 25: 기획 세션 CRUD (Plan Session Management)

- [x] **TASK-250**: POST /api/plan 엔드포인트 구현
  - 새 기획 세션 시작 (CLI: `gido plan start`)
  - 세션 이름, 프로젝트 타입 지정
  - JSON 파일로 세션 저장
  - 관련: G-SFR-PLAN-CREATE-001

- [x] **TASK-251**: PUT /api/plan/:id 엔드포인트 구현
  - 기획 세션 수정 (이름, 상태, 현재 질문, 답변)
  - 관련: G-SFR-PLAN-UPDATE-001

- [x] **TASK-252**: DELETE /api/plan/:id 엔드포인트 구현
  - 기획 세션 삭제 (JSON 파일 삭제)
  - 관련: G-SFR-PLAN-DELETE-001

- [x] **TASK-253**: PlanSessionCreateModal 컴포넌트 구현
  - 세션 생성 모달
  - 세션 이름, 프로젝트 타입 (신규/레거시) 선택
  - 관련: G-USR-PLAN-CREATE-001

- [ ] **TASK-254**: QuestionCard 컴포넌트 구현
  - 질문 표시 카드
  - 답변 입력 (텍스트, 선택, 체크박스)
  - 예시 답변 표시
  - 관련: G-USR-PLAN-QUESTION-001

- [x] **TASK-255**: Plan 페이지에 CRUD 기능 추가
  - 새 세션 시작 버튼
  - 세션 삭제 기능 (DeleteConfirmModal)
  - 관련: G-USR-PLAN-LIST-001

### Phase 26: 코드 생성 실행 (Amen Execution)

- [x] **TASK-260**: POST /api/amen 엔드포인트 구현
  - 코드 생성 실행 (CLI: `gido amen`)
  - TDD 모드 옵션 (full, tests_only, impl_only)
  - Dry run 옵션
  - 관련: G-SFR-AMEN-EXEC-001

- [ ] **TASK-261**: GET /api/amen/:id/status 엔드포인트 구현
  - 코드 생성 진행 상태
  - WebSocket 실시간 진행률
  - 관련: G-SFR-AMEN-STATUS-001

- [ ] **TASK-262**: DELETE /api/amen/:id 엔드포인트 구현
  - 생성된 코드 삭제/롤백
  - 관련: G-SFR-AMEN-DELETE-001

- [x] **TASK-263**: AmenExecuteModal 컴포넌트 구현
  - 스펙 선택 드롭다운
  - 모드 선택 (TDD 전체, 테스트만, 구현만)
  - Dry run 체크박스
  - 결과 표시
  - 관련: G-USR-AMEN-EXEC-001

- [ ] **TASK-264**: GeneratedCodeViewer 컴포넌트 구현
  - 생성된 코드 미리보기
  - 파일별 diff 뷰
  - 승인/거부 기능
  - 관련: G-USR-AMEN-PREVIEW-001

- [x] **TASK-265**: Amen 페이지에 실행 기능 추가
  - 새 코드 생성 버튼
  - AmenExecuteModal 연동
  - 스펙 목록 로드
  - 관련: G-USR-AMEN-PAGE-001

### Phase 27: 스펙 에디터 고급 기능

- [ ] **TASK-270**: 마크다운 에디터 통합
  - Monaco Editor 또는 CodeMirror 6
  - 마크다운 구문 강조
  - 자동 완성 (요구사항 ID, 키워드)
  - 관련: G-USR-EDITOR-001

- [ ] **TASK-271**: 실시간 미리보기 패널
  - 에디터-미리보기 분할 뷰
  - 스크롤 동기화
  - Mermaid 다이어그램 렌더링
  - 관련: G-USR-EDITOR-PREVIEW-001

- [ ] **TASK-272**: EARS 템플릿 스니펫
  - WHEN-THEN 자동 완성
  - RFC 2119 키워드 하이라이트
  - 요구사항 ID 자동 생성
  - 관련: G-USR-EDITOR-SNIPPET-001

- [ ] **TASK-273**: 자동 저장 및 버전 관리
  - 일정 간격 자동 저장
  - 로컬 히스토리
  - Git 커밋 연동
  - 관련: G-USR-EDITOR-AUTOSAVE-001

### Phase 28: 통합 워크플로우

- [ ] **TASK-280**: 스펙 → 기획 변환
  - 기존 스펙에서 기획 세션 생성
  - 역방향 매핑
  - 관련: G-SFR-WORKFLOW-001

- [ ] **TASK-281**: 기획 → 스펙 변환
  - 기획 질문 응답 → requirements.md 생성
  - 자동 카테고리 분류
  - 관련: G-SFR-WORKFLOW-002

- [ ] **TASK-282**: 스펙 → 코드 → 테스트 파이프라인
  - 원클릭 TDD 워크플로우
  - 스펙 선택 → 코드 생성 → 테스트 실행
  - 관련: G-SFR-WORKFLOW-003

- [ ] **TASK-283**: WorkflowDashboard 컴포넌트 구현
  - 전체 워크플로우 시각화
  - 단계별 상태 표시
  - 빠른 액션 버튼
  - 관련: G-USR-WORKFLOW-001

### Phase 29: CLI UX 개선

- [x] **TASK-290**: `gido` 명령어 단독 실행 시 웹 대시보드 자동 시작
  - `main.rs`에서 `Commands`를 `Option`으로 변경
  - 서브커맨드 없으면 `WebAction::Start { port: 5555, open: true }` 기본 실행
  - 관련: G-USR-CLI-UX-001

### Phase 30: 헌법 준수 검증 연동

- [x] **TASK-300**: Amen 코드 생성 시 헌법 준수 검증 연동
  - `execute_amen_handler`에 `check_constitution_compliance` 함수 연동
  - 검증 규칙: K-TDD-001, K-TDD-002, K-SPEC-001, K-SEC-001, K-QUAL-001, KLAW_004
  - Critical 규칙 위반 시 코드 생성 실패 처리
  - 관련: G-SFR-CONST-001, G-SFR-AMEN-001

- [x] **TASK-301**: ComplianceResult 타입 정의 및 응답 포함
  - `ConstitutionCheck`, `ComplianceResult` 구조체 추가
  - `ExecuteAmenResponse`에 `compliance` 필드 추가
  - 프론트엔드 타입 업데이트 (`amen.ts`)
  - 관련: G-DAR-API-001

- [x] **TASK-302**: AmenExecuteModal에 헌법 준수 결과 표시
  - 성공 시: 녹색 ShieldCheck 아이콘, 통과율 표시
  - 실패 시: 빨간색 ShieldAlert 아이콘, 위반 항목 상세 표시
  - severity별 색상 구분 (critical: red, high: orange)
  - 관련: G-USR-AMEN-COMPLIANCE-001

### Phase 31: 백그라운드 실행 지원

- [x] **TASK-310**: `gido web start -b` 백그라운드 실행 옵션 추가
  - `--background` (`-b`) 플래그 추가
  - `libc::setsid()` 로 데몬화 (Unix)
  - PID 파일 관리 (`.gido/web.pid`)
  - 로그 파일 (`.gido/web.log`)
  - 관련: G-USR-CLI-UX-002

- [x] **TASK-311**: `gido web stop` 명령어 구현
  - PID 파일에서 프로세스 ID 읽기
  - `libc::kill()` 로 프로세스 종료
  - PID 파일 정리
  - 관련: G-USR-CLI-UX-003

- [x] **TASK-312**: `gido web status` 명령어 구현
  - 웹 대시보드 실행 상태 확인
  - PID 및 프로세스 활성 여부 표시
  - 관련: G-USR-CLI-UX-004

---

## 의존성

```
TASK-001 ─┬─> TASK-002 ─> TASK-003 ─> TASK-004 ─> TASK-005
          │
          └─> TASK-020 ─> TASK-021 ─> TASK-022

TASK-010 ─> TASK-011 ─┬─> TASK-012
                      ├─> TASK-013
                      ├─> TASK-014
                      ├─> TASK-015
                      ├─> TASK-016
                      └─> TASK-017

TASK-004 ─┬─> TASK-030 ─> TASK-031 ─> TASK-032
          ├─> TASK-040 ─> TASK-041 ─> TASK-042 ─> TASK-043 ─> TASK-044
          ├─> TASK-050 ─> TASK-051 ─> TASK-052
          └─> TASK-060 ─> TASK-061 ─> TASK-062

TASK-017 + TASK-062 ─> TASK-070 ─> TASK-071 ─> TASK-072
```

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 |
|------|------|----------|
| 1.0.0 | 2026-01-25 | 초안 작성 |
| 1.1.0 | 2026-01-25 | MVP Phase 1-8 구현 완료, Core Phase 10 차트 구현 |
| 1.2.0 | 2026-01-25 | CLI 기능 분석 후 Phase 13-23 추가 (검증, Gap, 품질, Phase, Diff, Export, 검색, 영향분석, 준법성, 기획, Amen) |
| 1.3.0 | 2026-01-25 | Core Phase 13-19 구현 완료 (Validation, GapAnalysis, Quality, Phases, Diff, Export, Search 페이지) |
| 1.4.0 | 2026-01-25 | Product Phase 20-23 구현 완료 (Impact, Compliance, Plan, Amen 페이지) - 전체 대시보드 기능 완료 |
| 1.5.0 | 2026-01-25 | RFP Phase 24-28 추가 (CLI CRUD 웹 통합: 스펙 CRUD, 기획 세션 CRUD, 코드 생성 실행, 에디터, 워크플로우) |
| 1.6.0 | 2026-01-25 | RFP Phase 24-26 구현 완료: Spec CRUD (생성/수정/삭제 API+모달), Plan Session CRUD (생성/수정/삭제 API+모달), Amen 실행 (코드 생성 API+모달) |
| 1.7.0 | 2026-01-25 | CLI UX 개선: `gido` 명령어 단독 실행 시 웹 대시보드 자동 시작 (port:5555, auto-open:true) |
| 1.8.0 | 2026-01-25 | 헌법 준수 검증 연동: Amen 코드 생성 시 6개 규칙(K-TDD-001, K-TDD-002, K-SPEC-001, K-SEC-001, K-QUAL-001, KLAW_004) 자동 검증, UI에 결과 표시 |
| 1.9.0 | 2026-01-25 | 백그라운드 실행: `gido web start -b` 옵션, `gido web stop/status` 명령어, PID 파일 관리, 로그 파일 지원 |
