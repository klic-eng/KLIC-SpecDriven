# FDE Architecture: 세종시교육청 통합관리 시스템 — Variant B

## 적용 트랙: The Efficiency Engine (주) + The Public Standard (보조)

> Variant A와의 차별화: 다크 테마 / 상단 탭바 / 정보 밀집형 / 마스터-디테일 분할 / 칸반 파이프라인

## 1. UX 전략

- **톤앤매너**: 운영 담당자가 하루 종일 사용하는 내부 관리 콘솔, 데이터와 액션이 한 화면에 집중, 클릭 수 최소화 고밀도 효율 인터페이스
- **정보 구조 원칙**:
  - 상태 숫자(대기/처리중/완료/반려)가 모든 화면 최상위 정보
  - 목록과 상세가 동일 화면에서 좌우 분할 패널(마스터-디테일)로 열림
  - 필터, 검색, 정렬은 항상 목록 상단에 인라인 고정 노출
  - 모듈 간 이동은 상단 수평 탭바, 모듈 내 깊은 단계는 브레드크럼
  - 반복 입력(엑셀 업로드, 대량 승인)은 단일 액션 트리거로 처리

## 2. 화면 구조

| # | 화면 ID | 화면명 | 유형 | 시연 순서 |
|---|---------|--------|------|-----------|
| 1 | OPS-DASH | 운영 대시보드 | Dashboard | 1 |
| 2 | AFT-LIST | 방과후 강사 목록·심사 | List + Detail Panel | 2 |
| 3 | AFT-REVIEW | 강사 제안서 심사 패널 | Detail + Action | 3 |
| 4 | FT-LIST | 현장체험학습 신청 목록 | List + Detail Panel | 4 |
| 5 | FT-SAFETY | 안전요원·보조인력 배정 | List + Inline Edit | 5 |
| 6 | TR-LIST | 수학여행 컨설팅 목록 | List + Kanban Pipeline | 6 |
| 7 | EQ-STOCK | 교구·악기 재고 현황 | Monitor + Table | 7 |
| 8 | EQ-APPROVE | 교구·악기 대여 승인 | List + Inline Approve | 8 |
| 9 | CARE-SLOT | 돌봄교실 예약 현황 | Calendar Grid + Rule | 9 |
| 10 | ADMIN-USER | 회원·권한 관리 | List + Role Editor | 10 |
| 11 | ADMIN-LOG | 다운로드 이력·감사 로그 | Log Table | 11 |
| 12 | ADMIN-CONF | 시스템 설정 | Form Grid | 12 |

## 3. 컴포넌트 체계

| 컴포넌트 | 용도 | 상태 | 비고 |
|----------|------|------|------|
| GlobalTopBar | 모듈 전환 수평 탭바 + 알림 + 사용자 | default/active-tab | 56px 높이 |
| ModuleTabBar | 모듈 내 서브 탭 | default/active/disabled | 44px 높이 |
| StatusKPIBar | 대기·처리중·완료·반려 카운터 4개 가로 | default/highlight | 72px 높이 |
| MasterDetailLayout | 좌 40% 목록 + 우 60% 상세 분할 | list-only/split | 행 클릭 시 슬라이드인 |
| DataTable | 인라인 정렬, 체크박스, 대량 액션 | default/row-selected/bulk | Tabulator |
| InlineFilterBar | 검색 + 상태 드롭다운 + 날짜 범위 | default/active-filter | 항상 노출 |
| StatusBadge | 상태 표시 | pending(amber)/inprogress(cyan)/done(emerald)/rejected(red) | 텍스트+색상 |
| BulkActionBar | 일괄 승인·반려·엑셀 다운 | hidden/visible | 체크박스 선택 시 |
| DetailPanel | 오른쪽 상세 + 액션 + 이력 | empty/populated/edit | 탭 구분 |
| ActionButton | 승인·반려·보완 | default/hover/loading | 36px 높이 |
| ConfirmDialog | 이중 확인 | idle/open | SweetAlert2 다크 |
| PipelineKanban | 수학여행 4단계 칸반 | default/drag-active | SortableJS |
| StockGauge | 재고 잔량 진행바 | normal/low/critical | CSS 진행바 |
| CalendarHeatmap | 돌봄 예약 밀도 | default/hover/blocked | 월별 그리드 |
| InlineDateBlocker | 불가 기간 드래그 설정 | idle/selecting/conflict | 충돌 시 경고 |
| RoleMatrix | 회원×모듈 권한 교차표 | view/edit | 체크박스 그리드 |
| ExcelUploadZone | 일괄 업로드 | idle/dragover/success/error | FilePond |
| AuditLogTable | 다운로드 이력 | default/filtered | 수정 불가 |
| ToastNotification | 알림 | success/error/warning | Notyf |
| ChatbotFAB | 챗봇 | idle/open | 참고 구현 |

## 4. 상태/오류/빈 화면
- **로딩**: 스켈레톤 행 6개, KPI는 `--` 표시 후 교체
- **빈 상태**: "해당하는 항목이 없습니다" + 필터 초기화 버튼
- **오류**: Toast(error) + 이전 데이터 유지, 엑셀 오류는 인라인 테이블
- **성공**: Toast + StatusBadge 즉시 갱신

## 5. 인터랙션
- [ ] GlobalTopBar 탭 → 모듈 전환
- [ ] DataTable 행 클릭 → DetailPanel 슬라이드인
- [ ] 체크박스 선택 → BulkActionBar 노출
- [ ] 일괄 승인 → ConfirmDialog → 일괄 처리
- [ ] PipelineKanban 카드 드래그 → 단계 이동
- [ ] StockGauge 30% 이하 → amber 경고
- [ ] CalendarHeatmap 날짜 드래그 → 불가 기간 설정
- [ ] 심사완료 후 수정 시도 → ConfirmDialog 차단
- [ ] RoleMatrix 셀 토글 → 저장 버튼 클릭 시 일괄 저장
- [ ] 키보드: J/K 행이동, Enter 상세, Esc 닫기, A 승인, R 반려
- [ ] ChatbotFAB 토글

## 6. 디자인 토큰

| 토큰 | 값 | 비고 |
|------|----|------|
| color-bg-base | #0F172A | Slate-900 다크 배경 |
| color-bg-surface | #1E293B | Slate-800 카드/패널 |
| color-bg-elevated | #334155 | Slate-700 호버/선택 |
| color-border | #475569 | Slate-600 구분선 |
| color-text-primary | #F1F5F9 | Slate-100 본문 |
| color-text-secondary | #94A3B8 | Slate-400 보조 |
| color-accent | #10B981 | Emerald-500 주 액션 |
| color-accent-hover | #059669 | Emerald-600 |
| color-warning | #F59E0B | Amber-500 대기/보완 |
| color-danger | #EF4444 | Red-500 반려/오류 |
| color-info | #06B6D4 | Cyan-500 처리중 |
| color-violet | #8B5CF6 | Violet-500 심사중 |
| font-base | 14px | 정보 밀집형 |
| font-small | 12px | 보조/배지 |
| font-heading | 18px | 모듈 제목 |
| font-family | 'Noto Sans KR', sans-serif | |
| spacing-unit | 8px | 기본 간격 |
| spacing-row | 12px | 테이블 행 패딩 |
| radius-card | 4px | 각진 형태 |
| radius-badge | 3px | 상태 배지 |
| shadow-surface | 0 0 0 1px rgba(71,85,105,0.5) | 테두리 선 방식 |
| height-topbar | 56px | |
| height-module-tab | 44px | |
| height-kpi-bar | 72px | |
| height-button | 36px | 운영자용 |
| height-table-row | 48px | |
| width-master-panel | 40% | |
| width-detail-panel | 60% | |
