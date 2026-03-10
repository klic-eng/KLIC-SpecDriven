# Design Brief: 공단 민자사업 통합 PMS

## 메타
- 생성일: 2026-03-07
- 인코딩: UTF-8
- 팔레트: 딥네이비 (deep-navy)
- 트랙: Efficiency Engine (주) + High-Trust Domain (보조)

---

## 서비스 에센스

> SPC·감리단·공단 담당자가 역할별 화면에서 공정 신호등과 기성 흐름을 30초 안에 파악하고,
> P6 연계부터 준공 도서 OCR까지 하나의 워크플로우로 처리하는 B2G 전문가용 민자사업 협업 관제 화면

---

## 트랙 분류

- **주 트랙**: Efficiency Engine
- **보조 트랙**: High-Trust Domain
- **서비스 유형**: 공공기관 발주 민자사업(PPP/PFI)의 공정·기성·문서·계약을 다중 역할자가 협업하는 전문가용 B2G 통합 PMS
- **시연 대상**: 공공조달 심사위원 (발주처 실무진 포함)

---

## 도메인 프로필

- **산업군**: 건설/공공인프라 + 공공/행정 (이중 도메인)
- **기관 유형**: 공공기관 (준공공, 민간 SPC와 공동 운용)
- **주 사용자**: 중간관리자(공단 PM·감리단장) + 실무자(SPC 공정·기성 담당)
- **사용 환경**: 데스크톱 전용, 사무실+현장 사무소, 상주 작업

---

## UX 전략

### 톤앤매너
공공 B2G 전문가 도구 — 절제된 신뢰감, 정보 밀도 우선, 역할별 권한 분리 엄격 적용

### 정보 구조 원칙
1. **역할 컨텍스트 항상 고정** — role-context-bar (역할명 + 사업명 + 현재 단계 배지) 최상단 sticky
2. **미처리 액션이 탐색보다 앞선다** — 역할별 미처리 카운트 배지가 우선 시선 유도
3. **상태 = 색상 + 텍스트 + 수치 동시 제공** — 신호등 색만으로 판단하게 하지 않음, 수치 병기
4. **단계 흐름이 데이터보다 상위** — 기성 4단계 진행바를 먼저 보여주고, 세부 데이터는 그 안에서 펼침
5. **역할별 차등 메뉴** — 감리단에는 결재/반려 버튼 미렌더링, 검토의견 제출만 노출

### 핵심 과업 (우선순위)
1. 공정 신호등 즉각 확인 및 지연 사업 드릴다운
2. 기성 신청 단계 현황 파악 + D+N 경과일 추적
3. P6/MSP 파일 반입 → PIN코드 매핑 현황 처리
4. 역할별 미처리 액션 처리 (결재 대기 / 검토의견 / 서류 반입)
5. 문서 OCR 신뢰도 검수 (80% 미만 집중)
6. 민자현황 5단계 타임라인 진척 확인

---

## 화면 구조 (Screen Map)

| # | 화면 ID | 화면명 | 유형 | 시연 순서 |
|---|---------|--------|------|----------|
| 1 | SCR-DASH | 사업 현황 대시보드 | Dashboard | 1 (첫인상) |
| 2 | SCR-PROG | 공정 관리 | List + Detail | 2 |
| 3 | SCR-P6MAP | P6/MSP 매핑 확인 팝업 | Modal | 2 (시연 핵심 1) |
| 4 | SCR-BILL | 기성 신청 관리 | List + Detail | 3 (시연 핵심 2) |
| 5 | SCR-BILL-ATT | 기성 첨부서류 (퇴직자 고용 현황 포함) | Form + Upload | 3-1 |
| 6 | SCR-CONTRACT | 계약 관리 (CPMS 연계 + 변경 이력) | List + Detail | 4 |
| 7 | SCR-SUBCON | 하도급 관리 | List + Detail | 4-1 |
| 8 | SCR-DESIGN | 설계 변경 관리 | List + Form | 5 |
| 9 | SCR-DOC | 문서 관리 (준공 도서 OCR) | List + Detail | 6 |
| 10 | SCR-OCR-VIEW | OCR 2분할 교정 뷰 | Split View | 6-1 |
| 11 | SCR-QUALITY | 품질·안전 관리 (현장 점검) | List + Checklist | 7 |
| 12 | SCR-PPP | 민자현황 5단계 타임라인 | Monitor | 8 |
| 13 | SCR-PPP-STAGE | 민자사업 단계별 산출물 관리 | List + Detail | 8-1 |
| 14 | SCR-SEARCH | 핀코드 통합 검색 (EPMS/CPMS 통합 조회) | Search + Result | 9 |
| 15 | SCR-ROLE | 역할별 미처리 액션 패널 | Slideover | 10 (시연 핵심 3) |
| 보조 | SCR-AUDIT | 이력 감사 로그 | List | 11 (컴플라이언스 질문 대응) |

---

## 컴포넌트 체계

| 컴포넌트 | 용도 | 상태 | 비고 |
|----------|------|------|------|
| `.role-context-bar` | 역할명 + 사업명 + 단계 배지 최상단 고정 | 항상 표시 | layout.css 신규. sticky z-index |
| `.kpi-card` | 대시보드 3-zone: 공정 신호등/기성 대기/미처리 카운트 | default/warning/danger | --color-warning, --color-error 배경 |
| `.signal-light` | 공정 신호등 + 판정기준 툴팁 병기 | green/yellow/orange/red | .badge 확장. 기준 항상 툴팁 표시 |
| `.step-bar` | 기성 4단계 진행바 + 담당자명 + D+N | active/complete/pending/overdue | pages.css 신규 |
| `.table--dense` | 공정·기성·문서 목록. 50px 행 높이 | default/selected/hover/overdue | 필터바 항상 표시 |
| `.filter-bar` | 검색 + 공종/상태/기간 필터 조합 | default/active-filter | 활성 필터 태그 형태 |
| `.badge` | 사업단계/미매핑수/검수필요/OCR신뢰도 | info/success/warning/danger | .badge--danger=미매핑 |
| `.modal` | P6 매핑 확인 팝업 (SCR-P6MAP) | loading/result/error | 600px. 3-state 결과 |
| `.slideover` | 역할별 미처리 액션 패널 (SCR-ROLE) | closed/open | 우측 400px |
| `.timeline` | 민자 5단계 수평 타임라인 + 미처리 버블 | completed/current/pending | pages.css 신규 |
| `.action-btn-group` | 역할 제어 버튼 (감리단: 결재 미렌더) | role-gated/default/disabled | DOM 제거 (display:none 아님) |
| `.ocr-confidence` | OCR 신뢰도% + 시각 바 | high(>=80%)/low(<80%) | .badge--warning + 진행바 조합 |
| `.confirm-dialog` | 결재/반려 이중 확인 + 사유 입력 | idle/confirming | .modal 기반 |
| `.subpanel` | 선택 행 상세 컨텍스트 패널 | collapsed/expanded | 340px 우측 고정 |
| `.audit-log-row` | 이력 감사 로그 행 | default | .table--mono 폰트 |

---

## 상태/오류/빈 화면

- **로딩**: .skeleton (KPI 카드 3개 + 테이블 5행). P6 반입 중 모달 내 스피너 + "매핑 분석 중..."
- **빈 상태**: 역할별 안내 메시지 + 1차 액션 버튼 (감리단은 버튼 미노출)
- **오류**: P6 매핑 실패 → --color-error-bg 배너 + 파일명 + 재시도. 권한 없음 → 403 전용 화면
- **성공**: 결재 완료 → 토스트 + 대시보드 카운트 낙관적 업데이트. OCR 검수 → 배지 전환 + 행 하이라이트

---

## 인터랙션 목록 (시연 포인트 우선)

- [x] **[시연 핵심 1]** P6 파일 반입 → SCR-P6MAP 모달 자동 출현 → 매핑됨/미매핑/수동확인 3-state → 미매핑 행 PIN코드 인라인 매핑
- [x] **[시연 핵심 2]** 기성 내역서 행 클릭 → 서브패널 슬라이드인 → 4단계 진행바 + 담당자명 + D+N + 지급 예정일 (법정 기한 역산)
- [x] **[시연 핵심 3]** 미처리 배지 클릭 → SCR-ROLE 슬라이드오버 → 역할별 미처리 건 직접 처리
- [ ] 공정 신호등 클릭 → 드릴다운 + 판정 기준 툴팁 (예: 계획 대비 -5% 이상 = 황)
- [ ] 기성 결재 → .confirm-dialog 이중 확인 → 단계 진행바 애니메이션 이동
- [ ] 감리단 역할: 결재/반려 버튼 미렌더링, 검토의견 제출만 노출
- [ ] OCR 80% 미만 행 → 원문+OCR 2분할 교정 뷰 → 저장 시 "검수완료" 배지 전환
- [ ] 민자현황 타임라인 단계 클릭 → 역할별 미처리 액션 드롭다운 인라인 펼침
- [ ] 역할 컨텍스트 바 사업 드롭다운 → 다중 사업 전환 (리로드 없음)
- [ ] 다크모드 토글 → data-theme="dark" + localStorage 저장 (FOUC 방지)
- [ ] 키보드 단축키: Alt+D 대시보드, Alt+P 공정, Alt+B 기성, Alt+F 문서

---

## 디자인 토큰

| 토큰 | 값 | 비고 |
|------|-----|------|
| 팔레트 | 딥네이비 (deep-navy) | B2G 공공 발주 신뢰감. 신호등 4색이 dark 배경에서 최대 선명도 |
| font-base | 14px | 정보 밀집 테이블 최적화. 라벨 12px, 헤더 16-20px |
| spacing-unit | 4px | 테이블 셀 padding: 8px 12px (2u x 3u) |
| radius-card | 6px | 공공 시스템 최소 라운딩. 모달 8px |
| row-height-table | 50px | .table--dense 기준. P6 매핑 테이블 44px |
| sidebar-width | 240px | .nav-sidebar 고정폭 |
| subpanel-width | 340px | .subpanel 우측 고정폭 |
| role-context-bar-height | 40px | 최상단 역할 컨텍스트 바 |
| signal-dot-size | 12px | .signal-light 인디케이터 도트 |
| step-bar-height | 56px | 기성 4단계 진행바 |

---

## 도메인 용어 사전 (UI 표현 기준)

| 일반 표현 | 이 도메인 표현 | 비고 |
|----------|--------------|------|
| 프로젝트 | 사업 | "프로젝트"는 IT 용어, 공공 인프라는 "사업" |
| 업로드 | 반입 / 등록 / 연계 | 소비자 앱 용어 배제 |
| 청구 | 기성 신청 | 법정 용어 준수 |
| 승인 | 결재(공단) / 검토의견 제출(감리단) | 주체에 따라 구분 |
| 진행률 | 공정률 / 기성률 / 집행률 | 혼용 금지 (감사 지적 방지) |
| 사용자 | 담당자(공단) / SPC 관계자 / 감리단원 | "회원", "사용자" 사용 금지 |

---

## 도메인 금기

1. **신호등 기준 숨기기 금지** — 색상 옆에 수치 근거 (예: "공정률 85%, 목표 대비 -12%p") 항상 병기
2. **전 역할 동일 메뉴 노출 금지** — 역할별 사이드바 메뉴 자체가 달라야 함
3. **기성 처리 승인/반려 이분법 금지** — 전체 승인 / 부분 승인 / 보완 요청 / 반려 4가지 처리 필요

---

## 프로토타입 전략

### 1차 (회의용 시연)
- `_vendor/fde/` 프레임워크 + `themes/deep-navy.css` 적용
- 신규 작성: `layout.css` (3-column 셸) + `pages.css` (role-context-bar, step-bar, timeline, ocr-confidence)
- JavaScript: 역할 전환, 탭, 모달, 슬라이드오버, 클라이언트 필터, 다크모드만
- 외부 의존성 없음 (공공망 CDN 차단 대비)

### 2차 (확장)
- 실제 P6 XML 파싱/PIN코드 매핑 → 백엔드 API 연동
- 실시간 KPI → Server-Sent Events 또는 WebSocket
- OCR 연동 → React/Svelte 전환 (현재 HTML 구조 컴포넌트 단위 분리로 마이그레이션 최소화)

### 구현 우선순위
1. `layout.css` — 3-column 셸 + role-context-bar
2. SCR-DASH — KPI 3-zone + 신호등 + 미처리 카운트
3. SCR-P6MAP 모달 — P6/MSP 매핑 3-state
4. SCR-BILL + step-bar — 기성 진행바 + D+N + 지급예정일
5. SCR-BILL-ATT — 퇴직자 고용 현황 + 첨부서류 업로드
6. SCR-ROLE 슬라이드오버 — 역할별 미처리 액션
7. SCR-PROG — 공정 목록 + 신호등 필터
8. SCR-CONTRACT — CPMS 자동 연계 + 계약 변경 이력 강조
9. SCR-SUBCON — 하도급 목록 + 지급 현황
10. SCR-DESIGN — 설계 변경 신청 + 승인 흐름
11. SCR-DOC — OCR 신뢰도 배지 + 검수필요 행 강조
12. SCR-OCR-VIEW — 원문+OCR 2분할 교정 뷰
13. SCR-QUALITY — 현장 점검 체크리스트 + 사진 첨부
14. SCR-PPP 타임라인 + SCR-PPP-STAGE — 단계별 산출물
15. SCR-SEARCH (핀코드 통합 검색) + SCR-AUDIT

---

## 벤치마크 레퍼런스

1. **Oracle Primavera P6 EPPM** — WBS 트리 + S-커브 + 간트 3단 레이아웃 (학습 비용 최소화)
2. **국토부 CALS/EC** — 준공 도서 공종 코드 분류 체계 (법정 기준 일치)
3. **한국도로공사 HCMS** — 기성 4단계 테이블+상태배지 조합 레이아웃

---

## 시연 시나리오 (심사위원 대응)

| 단계 | 시연 내용 | 예상 반응 |
|------|----------|----------|
| 1 | 대시보드 진입 → 공정 신호등 3사업 즉각 파악 | "한눈에 보이네요" |
| 2 | P6 파일 반입 → 매핑 팝업 → "매핑됨 142건/미매핑 3건" | "코드 체계 수작업이 자동으로!" |
| 3 | 기성 내역서 → 진행바 + D+7 + "지급 예정일 3월 14일" | "SPC 민원 선제 해소 가능하겠네요" |
| 4 | 미처리 배지 클릭 → 슬라이드오버 → 역할별 미처리 카운트 | "우리 엑셀이 자동으로 뽑히네요!" |
| 5 | 감리단 역할 전환 → 결재 버튼 사라짐, 검토의견 제출만 | "역할 권한이 정확히 분리됐군요" |
