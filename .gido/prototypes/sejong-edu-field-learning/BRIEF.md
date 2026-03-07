# FDE Design Brief: 세종시교육청 장학생·현장체험학습 통합관리 시스템

> Generated: 2026-03-06
> Track: The Public Standard (주) + The Efficiency Engine (관리자 보조)
> Platform: Web (PC 중심 반응형)
> Target: 세종시교육청 사업 부서 담당자 (의사결정권자)

---

## Part 1: Track Classification (fde-triage)

### 1. 분류 결과
- **주 트랙**: The Public Standard
- **보조 트랙**: The Efficiency Engine
- **판단 근거**:
  - 공공기관(세종시교육청) 발주 시스템으로, 개인정보보호법 준수·다운로드 이력 관리·보안 취약점 점검 등 법적 요건이 설계 전반을 규율한다.
  - 실사용자가 교직원·학부모·강사 등 디지털 리터러시가 다양한 비전문 일반인을 포함하므로, 예측 가능한 단계형 흐름과 실수 방지 UI가 필수다.
  - 관리자 페이지와 심사위원 기능(회원 승인, 권한 부여, 이력 관리, 수량 차감 승인)은 내부 운영 담당자가 반복 사용하는 업무 효율 중심 화면이어서 Efficiency Engine 특성이 보조로 존재한다.
  - 신청→접수→처리중→완료의 명시적 상태 전이 프로세스는 Public Standard의 단계형 민원 처리 패턴에 해당한다.
  - 계약 규모(3억 8천만원)와 외부 보안 점검 의무는 공공 조달 요건을 충족해야 함을 시사한다.

### 2. 프로젝트 성격 정의
- **서비스 유형**: 공공기관이 다수의 외부 신청자(교직원·학부모·강사)와 내부 운영자(관리자·심사위원)를 동시에 수용하는 복합 교육 지원 신청·관리 플랫폼
- **가장 중요한 설계 원칙**:
  1. 단계형 상태 전이의 명확성 — 신청·접수·처리·완료 각 단계에서 현재 상태와 다음 행동이 오해 없이 전달
  2. 권한 분리와 데이터 보호의 가시화 — 심사 완료 후 수정 불가, 개인정보 다운로드 이력 기록 등 제약이 UI 레벨에서 명시적
  3. 사용자 유형별 최소 진입 장벽 — 교직원·학부모·강사·관리자가 각자의 역할 범위 내에서만 기능에 접근
- **과하게 넣으면 안 되는 것**:
  1. 실시간 데이터 시각화(차트·대시보드) — 핵심은 신청과 심사 프로세스
  2. 복잡한 인터랙션 패턴(드래그앤드롭, 인라인 편집, 다중 선택 대량처리) — 비전문 사용자 혼동 위험

### 3. 핵심 제약조건
- **법/규제**: 개인정보보호법, 행정기관 보안 요건, WCAG 접근성(WCAG 2.1 준용)
- **대상 사용자 특성**: 교직원(PC 익숙), 학부모(저빈도·리터러시 편차), 강사(단발성), 관리자(반복 효율)
- **기술 제약**: Java 기반, 동시접속 500명, PC 중심 반응형, 솔루션 의존성(덱스트파이브, 라온케이, 리포팅 툴), 챗봇 미확정(참고 구현)

---

## Part 2: Architecture (fde-architect)

### 적용 트랙: The Public Standard (주) + The Efficiency Engine (관리자 화면 보조)

### 1. UX 전략

- **화면 톤앤매너**: 공공 교육 기관의 신뢰감을 전달하면서도, 사용 빈도가 낮은 비전문 사용자(학부모·강사)가 첫 방문에서 신청을 완료할 수 있을 만큼 명확하고 예측 가능한 흐름을 유지한다.

- **정보 구조 원칙**:
  - 사용자 유형(교직원 / 학부모 / 강사 / 관리자 / 심사위원)이 로그인 시점에 분기되어 각자에게 필요한 메뉴만 노출. 역할 혼선은 오신청의 1순위 원인이다.
  - 신청 중인 항목의 현재 상태(신청 / 접수 / 처리중 / 완료)는 메인 화면 진입 즉시 파악 가능. 상태 확인을 위해 2depth 이상 들어가지 않도록 설계.
  - 개인정보가 포함된 영역(다운로드, 수정 가능 항목)은 시각적으로 구분된 경계(배경색 구분 또는 자물쇠 아이콘).
  - 수정 가능 필드와 수정 불가 필드는 같은 화면에 있어도 입력 스타일이 다르게 처리. (수정 불가: 읽기 전용 배경, 수정 가능: 일반 입력 테두리)
  - 게시판·공개방·안내 페이지는 인증 없이 접근 가능한 영역과 로그인 필수 영역을 URL 구조 수준에서 분리.

- **사용자 핵심 과업** (우선순위 순):
  1. 강사: 프로그램 제안서 신규 등록 및 개인정보 수정
  2. 교직원: 현장체험학습 인력풀 조회 및 사전/사후 정보 열람
  3. 학교 담당자: 수학여행 컨설팅 신청 및 진행 상태 추적
  4. 학부모: 돌봄교실 예약 가능 일정 확인 및 예약
  5. 학교 담당자: 교구·악기 대여 신청 및 반납 기한 확인
  6. 관리자: 회원 승인, 파일 다운로드 이력 확인, 게시판 설정 변경

### 2. 화면 구조 (Screen Map)

| # | 화면 ID | 화면명 | 유형 | 시연 순서 |
|---|---------|--------|------|----------|
| 1 | SCR-HOME | 통합 포털 홈 (역할별 진입점 + 공지사항 + 현황 요약) | Dashboard | 1 |
| 2 | SCR-INST-LIST | 방과후 강사 인력풀 목록 (심사 상태 뱃지 포함) | List | 4 |
| 3 | SCR-INST-FORM | 강사 제안서 등록/수정 (웹 입력 + 엑셀 업로드 탭) | Form | 5 |
| 4 | SCR-FIELD-POOL | 현장체험학습 인력풀 (안전요원/보조인력 2탭) | List | 6 |
| 5 | SCR-FIELD-BOARD | 현장체험학습 정보 공개방 (사전/사후 탭 + 길라잡이) | List/Detail | 7 |
| 6 | SCR-TOUR-APPLY | 수학여행 컨설팅 신청 (4단계 프로세스 + 매뉴얼 사이드) | Form | 2 |
| 7 | SCR-TOUR-STATUS | 수학여행 신청 현황 및 상태 추적 | List/Detail | 3 |
| 8 | SCR-RENT-APPLY | 교구·악기 대여 신청 (품목 선택 → 기간 지정 → 확인) | Form | 8 |
| 9 | SCR-RENT-STATUS | 대여 현황 (품목별 재고 + 학교별 일정 타임라인) | Monitor | 9 |
| 10 | SCR-CARE-RESERVE | 돌봄교실 예약 (월 캘린더 + 예약 가능 일 표시) | Form | 10 |
| 11 | SCR-ADMIN-DASH | 관리자 대시보드 (회원 승인 큐 + 다운로드 이력 + 배너 관리) | Dashboard | 11 |
| 12 | SCR-ADMIN-SETTINGS | 관리자 설정 (게시판 명칭 수정 + 돌봄 예약 제한일 + 심사위원 권한) | Form | 12 |

### 3. 컴포넌트 체계

| 컴포넌트 | 용도 | 상태 | 비고 |
|----------|------|------|------|
| RoleBadge | 사용자 역할 표시 (교직원/학부모/강사/관리자) | default | 헤더 우측 고정, 역할 혼선 방지 |
| StatusStepper | 신청 4단계 진행률 표시 (신청→접수→처리중→완료) | active/completed/pending | 수학여행·교구대여 공통 |
| StatusBadge | 목록 내 개별 건 상태 뱃지 | 신청중(blue)/처리중(orange)/완료(green)/반려(red) | 텍스트 병기 |
| StepForm | 단계형 폼 (Previous/Next 내비게이션) | step1~stepN/error | 독립 유효성 검사 |
| ReadonlyField | 수정 불가 필드 | readonly | 배경색 #F5F5F5, cursor: not-allowed |
| EditableField | 수정 가능 필드 | default/focus/error/success | 인라인 에러 하단 표시 |
| FileUploadZone | 엑셀 템플릿 업로드 (라온케이 연동) | idle/dragover/uploading/success/error | .xlsx, .xls 명시 |
| TwoTabPanel | 탭 2개 전환 UI | tab1-active/tab2-active | URL 파라미터 반영 |
| DataTable | 목록 테이블 (정렬, 필터, 페이지네이션) | default/loading/empty | 관리자: 체크박스 대량선택 |
| CalendarPicker | 월별 예약 가능일 표시 | available/unavailable/selected/today | 돌봄교실 전용 |
| InventoryCard | 교구·악기 품목별 재고 현황 카드 | available/shortage/empty | 잔여 수량 24px bold |
| NoticeBoard | 공지사항·게시판 목록 | default/pinned/new | 로그인 필요 시 자물쇠 아이콘 |
| DownloadLogRow | 개인정보 파일 다운로드 이력 행 | default | 다운로더 ID, 일시, 파일명, IP |
| ConfirmDialog | 이중 확인 다이얼로그 | default/warning | 되돌릴 수 없는 액션에만 |
| ChatbotFAB | 시나리오형 챗봇 플로팅 버튼 (영역 확보) | idle/open | 우하단 고정, 참고 구현 |
| BannerEditor | 관리자 배너 관리 | default/edit | 덱스트파이브 연동 |
| ApprovalQueue | 회원 승인 대기 목록 | default/actioned | 관리자 전용 |

### 4. 상태/오류/빈 화면 처리

- **로딩**: DataTable 내부 스켈레톤 행 3개. 페이지 전환은 상단 Progress Bar (2px, primary). 스피너는 폼 제출 버튼 내부에만 사용.
- **빈 상태**: 행동 유도 문구 + 1차 액션 버튼. 예: "등록된 제안서가 없습니다. 제안서를 등록하시겠습니까?" + [제안서 등록]. 관리자 승인 큐 빈 상태는 안내 텍스트만.
- **오류**: 폼 유효성 → 필드 하단 인라인 빨간 텍스트. 서버 500 → 중앙 오류 카드 + 담당자 연락처. 파일 업로드 실패 → FileUploadZone 내부 사유 즉시 표시.
- **성공**: 상단 토스트 3초 자동 소멸. 수학여행 최종 완료 → 신청 번호 포함 확인 화면 (인쇄 버튼). 교구 대여 → 재고 즉시 갱신.

### 5. 인터랙션 목록

- [ ] 로그인 후 역할별 메뉴 자동 분기 (강사=제안서, 학부모=돌봄 등)
- [ ] StatusStepper 현재 단계 클릭 시 처리 내역 툴팁 (처리 일시, 담당자명)
- [ ] 강사 제안서: 심사 완료 시 세부내용 ReadonlyField 전환, 개인정보만 EditableField
- [ ] 엑셀 업로드: 템플릿 다운로드 → 업로드 → 미리보기 → 최종 등록 3단계
- [ ] 현장체험학습 정보 공개방: 비로그인 접근 시 로그인 안내 모달 (페이지 이탈 없이)
- [ ] CalendarPicker: 예약 불가 일자 hover 시 "예약 불가 기간" 툴팁
- [ ] CalendarPicker: 월 이동 시 해당 월 예약 가능일 서버 재조회
- [ ] InventoryCard: 수량 선택 → 기간 지정 → 충돌 여부 실시간 체크
- [ ] 개인정보 파일 다운로드 시 ConfirmDialog → 확인 후 다운로드 + 이력 자동 기록
- [ ] 관리자: 돌봄 예약 불가 기간 캘린더 범위 설정 (기존 예약 건 있는 일자는 설정 불가 경고)
- [ ] 챗봇 FAB 클릭 → 슬라이드업 패널, 시나리오 선택형 메뉴 트리 (참고 구현)
- [ ] 관리자 ApprovalQueue: 승인 클릭 → 역할 선택 드롭다운 → 최종 승인
- [ ] 수학여행 신청 완료: 인쇄 → 공문 형식 미리보기 + 프린트 다이얼로그

### 6. 디자인 토큰

| 토큰 | 값 | 비고 |
|------|-----|------|
| color-primary | #1A5CA8 | 세종시교육청 공식 색상 계열, 버튼·링크·강조 |
| color-primary-light | #EBF2FC | 선택 행 배경, 활성 탭 배경 |
| color-status-pending | #2B7FD4 | 신청중 뱃지 |
| color-status-processing | #D97706 | 처리중 뱃지 |
| color-status-complete | #15803D | 완료 뱃지 |
| color-status-rejected | #B91C1C | 반려 뱃지 |
| color-surface | #FFFFFF | 카드·폼 배경 |
| color-bg-page | #F4F6F9 | 페이지 전체 배경 |
| color-readonly-bg | #F5F5F5 | ReadonlyField 배경 |
| color-border | #D1D5DB | 기본 테두리 |
| color-text-primary | #111827 | 본문 텍스트 |
| color-text-secondary | #6B7280 | 보조 텍스트, 라벨 |
| color-error | #DC2626 | 오류 메시지 |
| color-warning | #F59E0B | 재고 부족/예약 충돌 경고 |
| font-base | 16px | 본문 최소 (WCAG AA) |
| font-label | 14px | 폼 라벨, 테이블 헤더 |
| font-heading-page | 24px | 페이지 제목 |
| font-heading-section | 18px | 섹션 제목 |
| font-weight-bold | 700 | 강조 텍스트, 버튼 |
| spacing-unit | 8px | 기본 간격 단위 |
| spacing-section | 32px | 섹션 간 여백 |
| spacing-form-gap | 24px | 폼 필드 간격 |
| radius-card | 8px | 카드·패널 |
| radius-button | 4px | 버튼 |
| radius-input | 4px | 입력 필드 |
| button-height-primary | 48px | 주요 액션 버튼 |
| button-height-secondary | 40px | 보조 버튼 |
| shadow-card | 0 1px 3px rgba(0,0,0,0.10) | 카드 기본 그림자 |
| layout-sidebar-width | 240px | 관리자 사이드 내비게이션 |
| layout-content-max | 1200px | 콘텐츠 최대 너비 |
| z-index-modal | 1000 | ConfirmDialog |
| z-index-toast | 1100 | 성공 토스트 |
| z-index-chatbot | 900 | ChatbotFAB |

### 7. 프로토타입 전략

- **1차 (회의용)**: 순수 HTML/CSS/JS로 구현 가능. 12개 화면 전체를 정적 HTML로 제작. StatusStepper 단계 전환·TwoTabPanel 탭 전환·ConfirmDialog·CalendarPicker 월 이동은 vanilla JS. 데이터는 JSON 하드코딩. 핵심 플로우(수학여행 4단계 신청 + 강사 제안서 등록 + 관리자 승인 큐)는 페이지 전환까지 연결한 클릭 가능 데모.

- **2차 (확장)**: Java 백엔드(Spring MVC/Boot) 연동 시점에 프론트엔드 전환 검토. 기존 솔루션(덱스트파이브·라온케이)이 JSP/Thymeleaf 환경 전제 가능성 높으므로, jQuery + Bootstrap 기반 점진적 개선이 현실적 경로. 챗봇·통합 검색 엔진은 iframe 또는 REST API로 영역만 확보 후 Phase 2에서 연동.

- **구현 우선순위**:
  1. SCR-HOME — 시연 첫 화면, 전체 구조 설명
  2. SCR-TOUR-APPLY + SCR-TOUR-STATUS — 수학여행 4단계 신청 플로우 (가장 직관적)
  3. SCR-ADMIN-DASH + SCR-ADMIN-SETTINGS — "전화 의존 해소" 도입 명분 시각화
  4. SCR-INST-LIST + SCR-INST-FORM — 강사 제안서 등록, 수정 가능/불가 분리
  5. SCR-RENT-APPLY + SCR-RENT-STATUS — 교구·악기 대여, 재고·충돌 방지
  6. SCR-CARE-RESERVE — 돌봄교실 캘린더 인터랙션
  7. SCR-FIELD-POOL + SCR-FIELD-BOARD — 현장체험학습 로그인 분기

---

## 회의록 기반 핵심 요구사항 매핑

| 회의 논의 사항 | 반영 화면 | 반영 방식 |
|---------------|----------|----------|
| '강사' → '인력풀 관리'로 용어 변경 | SCR-FIELD-POOL | 안전요원/기타보조인력 2탭 분리 |
| '프로그램 신청' → '수학여행 컨설팅'으로 변경 | SCR-TOUR-APPLY | 4단계 프로세스 적용 |
| 프로그램 목록화 기능 삭제 | - | 해당 화면 없음 |
| 사진 기능 삭제 + 교직원 로그인 전용 | SCR-FIELD-POOL | 사진 필드 제거, 로그인 분기 |
| 엑셀 템플릿 업로드 기능 추가 | SCR-INST-FORM | TwoTabPanel (웹입력/엑셀업로드) |
| 심사 완료 후 수정 제한 + 개인정보만 수정 | SCR-INST-FORM | ReadonlyField + EditableField 분리 |
| 관리자 페이지 신규 구축 | SCR-ADMIN-DASH, SETTINGS | 배너·회원·권한·게시판명칭 관리 |
| 게시판 명칭 수정 권한 | SCR-ADMIN-SETTINGS | 관리자 직접 수정 UI |
| 돌봄교실 예약 불가 기간 유연 설정 | SCR-ADMIN-SETTINGS + SCR-CARE-RESERVE | CalendarPicker 범위 설정 |
| 개인정보 파일 다운로드 이력 관리 | SCR-ADMIN-DASH | DownloadLogRow 컴포넌트 |
| 챗봇 도입 (미확정) | 전체 | ChatbotFAB 영역 확보 (참고 구현) |
| 통합 검색 엔진 (미확정) | SCR-HOME | 검색 바 영역 확보 (참고 구현) |
| 기존 공문 방식 병행 운영 | SCR-RENT-APPLY | 오프라인 신청 안내 + 온라인 신청 병행 UI |
| 사전/사후 정보 공개방 | SCR-FIELD-BOARD | TwoTabPanel (사전/사후) + 길라잡이 |
| 늘봄학교 강사 모집 공고 | SCR-INST-LIST | NoticeBoard 게시판 영역 |
| 학부모 수학여행 컨설팅 신청 | SCR-TOUR-APPLY | 학부모 역할 분기, 월별/날짜별 수정 |

---

## 기술 참고 사항

| 항목 | 내용 |
|------|------|
| 총 계약금액 | 3억 8,880만원 (유지보수 16% 포함) |
| 사업기간 | 계약일로부터 180일 |
| 동시접속자 | 500명 기준 |
| 개발 언어 | Java (Spring MVC/Boot) |
| 웹 에디터 | 덱스트파이브 (Dext Five) |
| 파일 업로드 | 라온케이 (Raon-K) |
| 리포팅 툴 | 도입 예정 (OZ 등 검토) |
| 보안 점검 | 스패로우/파수 소스코드 점검 + 외부 웹 취약점 점검 |
| 개인정보보호 | 1-2년 관리 후 삭제, 다운로드 이력 기록 |
| 챗봇 (참고) | 와이즈넛/클로바X (연간 1,500~2,000만원) |
| 부하 테스트 | 500명 기준 임계치 판별 (직속기관 인프라 공유 제약) |
