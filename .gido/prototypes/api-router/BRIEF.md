# FDE Architecture: API Router — Variant A

## 적용 트랙: Efficiency Engine (보조: High-Trust Domain)

---

## 1. UX 전략

- **화면 톤앤매너**: 기술팀 운영 도구로서, 현재 상태를 즉각 파악하고 파괴적 조작을 명시적으로 분리한 고밀도 관제 인터페이스

- **정보 구조 원칙**:
  - 전체 키/프로바이더 상태 요약을 항상 상단에 고정한다. 개별 항목 탐색보다 전체 건강 상태 인지가 선행되어야 한다.
  - 읽기(조회/모니터링)와 쓰기(생성/삭제/비활성화)를 시각적으로 분리한다. 쓰기 액션은 항상 별도 모달 또는 확인 단계가 선행된다.
  - 키 값은 기본적으로 마스킹 상태로 렌더링한다. 명시적 토글 액션이 없으면 평문을 노출하지 않는다.
  - 라우팅 규칙은 프로바이더-키 매핑의 하위가 아닌 독립 섹션으로 분리한다. 매핑과 규칙은 별개의 설정 축이다.
  - 컴플라이언스/보안 설정은 별도 화면으로 격리한다. 운영 작업 화면과 섞이면 오판 가능성이 증가한다.

- **사용자 핵심 과업** (우선순위 순):
  1. 전체 프로바이더-키 상태를 한눈에 확인한다 (정상/경고/비활성 분포)
  2. 특정 프로바이더에 키를 추가하거나 기존 키를 활성화/비활성화한다
  3. 라우팅 규칙을 생성하거나 우선순위를 조정한다
  4. API 테스트 콘솔에서 라우팅 결과를 목업으로 검증한다
  5. 컴플라이언스 정책(키 만료 주기, 마스킹 범위, 로테이션 정책)을 설정한다

- **설계에서 제외할 것**:
  - 온보딩 투어, 도움말 오버레이, "시작하기" 안내 배너
  - 장식용 애니메이션 차트 및 그라디언트 히어로 영역
  - 모바일 반응형 레이아웃 (데스크톱 전용, min-width: 1280px 기준)

---

## 2. 화면 구조 (Screen Map)

| # | 화면 ID | 화면명 | 유형 | 시연 순서 |
|---|---------|--------|------|----------|
| 1 | `SCR-01` | 오버뷰 대시보드 | Dashboard | 1 — 전체 상태 조감 |
| 2 | `SCR-02` | 프로바이더 & 키 관리 | List + Detail Panel | 2 — 프로바이더별 키 목록, 인라인 상태 전환 |
| 3 | `SCR-03` | 라우팅 규칙 설정 | List + Form | 3 — 규칙 목록, 우선순위 드래그, 규칙 생성 모달 |
| 4 | `SCR-04` | API 테스트 콘솔 | Monitor | 4 — 요청 파라미터 입력, 목업 응답 확인 |
| 5 | `SCR-05` | 보안 & 컴플라이언스 | Form + Detail | 5 — 키 마스킹 정책, 로테이션, TOS 컴플라이언스 |

**레이아웃 골격**: 260px 고정 사이드바(좌) + 메인 콘텐츠 영역(우). 사이드바는 collapse 불가(CTO 시연용으로 항상 레이블 노출). `SCR-04` 테스트 콘솔만 메인 영역을 좌(입력) / 우(응답) 수직 분할 패널로 구성한다.

---

## 3. 컴포넌트 체계

| 컴포넌트 | 용도 | 상태 | 비고 |
|----------|------|------|------|
| `.sidebar` + `.sidebar__item` + `.sidebar__item--active` | 5개 화면 간 글로벌 내비게이션 | default / active | 아이콘 + 레이블 항상 노출. 섹션 구분선으로 운영/보안 그룹 분리 |
| `.stat-card` + `.stat-card__value` + `.stat-card__trend` | `SCR-01` KPI 영역 — 총 키 수, 활성 키, 비활성 키, 프로바이더 수 | default / trend-up / trend-down | 4개 카드 가로 나열. `.stat-card__icon`에 프로바이더 아이콘 배치 |
| `.badge--success` / `--warning` / `--error` | 키 상태 표시 (Active / Degraded / Inactive) | 3종 고정 | 테이블 행 내 상태 컬럼에 사용. `.badge--dot` 변형으로 좌측 도트 포함 |
| `.status-dot--success` / `--warning` / `--error` | 프로바이더 헬스 인디케이터 | 3종 고정 | 사이드바 프로바이더 목록 및 `SCR-01` 프로바이더 카드에 사용 |
| `.table` + `.table--hover` + `.table__checkbox` + `.table__actions` | `SCR-02` 키 목록 테이블 | default / hover / row-selected | 체크박스 컬럼으로 다중 선택 대량 액션 지원. 키 값 컬럼은 마스킹+토글 아이콘 |
| `.form-switch` + `.form-switch__track` | 키 단위 활성화/비활성화 인라인 토글 | checked / unchecked / disabled | 비활성화 시 이중 확인 모달 선행 |
| `.modal` + `.modal--sm` + `.modal__header` + `.modal__footer` | 키 생성, 키 삭제 확인, 규칙 생성 | default / active | 삭제 모달은 `.btn--danger` + 키 이름 재입력 확인 필드 포함 |
| `.card` + `.card__header` + `.card__body` | `SCR-02` 프로바이더 선택 패널(좌), 키 목록(우) | default / card--bordered | 프로바이더 목록은 `.card--interactive`로 선택 가능 |
| `.topbar` + `.topbar__title` + `.topbar__actions` | 각 화면 상단 제목 + 주요 액션 버튼 배치 | default | "키 추가", "규칙 생성" 등 화면별 1차 액션 버튼 위치 |
| `.breadcrumb` | `SCR-02` → 프로바이더 상세 진입 시 경로 표시 | default | 최대 2단계 (프로바이더명 > 키 목록) |
| `.alert--warning` | 키 만료 임박, 프로바이더 응답 지연 경고 | default / dismissible | `SCR-01` 상단 고정 경보 영역. 복수 발생 시 스택 |
| `.dropdown` + `.dropdown__menu` + `.dropdown__item--danger` | 행 단위 컨텍스트 액션 메뉴 (편집 / 복사 / 비활성화 / 삭제) | default / active | 삭제는 `.dropdown__item--danger` 스타일 + 모달 연계 |
| `.form-input` + `.form-label` + `.form-error` | 키 생성 폼, 규칙 설정 폼, 테스트 콘솔 입력 | default / focus / error / disabled | 키 값 입력 필드는 `type="password"` + 토글 아이콘 |
| `.form-select` | 프로바이더 선택, 라우팅 조건 선택 | default / focus | `SCR-03` 규칙 생성 모달 내 조건 필드에 사용 |
| `.progress` + `.progress__bar` | `SCR-01` 프로바이더별 키 사용률 바 | default | `.stat-card` 하단에 인라인 배치 |
| `.search-box` | `SCR-02` 키 목록 필터, `SCR-03` 규칙 검색 | default / focus | 실시간 클라이언트 사이드 필터링 |
| `.chip` + `.chip__remove` | `SCR-03` 규칙에 적용된 조건 태그 표시 | default / removable | 규칙 행 내 조건 미리보기로 활용 |
| `.toast` | 조작 성공/실패 피드백 (저장 완료, 키 비활성화 완료 등) | success / error | 우측 하단 고정. 3초 자동 해제 |

---

## 4. 상태/오류/빈 화면 처리

- **로딩**: 테이블 영역에 `.card` 내부 `.skeleton` 클래스로 행 단위 스켈레톤 4줄 표시. KPI 카드는 `.stat-card__value` 위치에 너비 80px 스켈레톤 블록. 전체 페이지 스피너는 사용하지 않는다.

- **빈 상태**: 키가 0개인 프로바이더는 테이블 `.table__empty` 영역에 "이 프로바이더에 등록된 키가 없습니다. [키 추가] 버튼을 눌러 시작하세요." 텍스트 + `.btn--primary` "키 추가" 버튼을 중앙 배치한다. 프로바이더 자체가 0개이면 `SCR-01`에 `.alert--info`로 안내.

- **오류**: API 호출 실패 시 해당 카드/테이블 영역에 `.alert--error` 인라인 표시. "데이터를 불러오지 못했습니다. [다시 시도]" 패턴. 전체 화면 에러 페이지는 사용하지 않는다.

- **성공**: `.toast` (우측 하단, 3초) + 해당 행의 상태 배지를 즉시 낙관적으로 업데이트한다. 삭제 완료 시 행 페이드아웃 후 제거. 키 생성 완료 시 모달 닫힘과 동시에 새 행이 테이블 최상단에 삽입된다.

- **파괴적 조작 이중 확인**: 키 삭제, 키 전체 비활성화, 컴플라이언스 정책 초기화는 모달 내 "대상 키 이름 재입력" 또는 "DELETE 타이핑" 필드를 필수로 포함한다. 입력 일치 전까지 `.btn--danger`는 `disabled` 상태를 유지한다.

---

## 5. 인터랙션 목록

- [ ] `SCR-01` KPI 카드 클릭 시 해당 상태 필터가 적용된 `SCR-02`로 이동 (예: "비활성 키 3" 클릭 → 키 목록에 inactive 필터 자동 적용)
- [ ] `SCR-02` 프로바이더 카드 클릭 시 우측 키 목록 패널 갱신 (SPA 방식, 페이지 이동 없음)
- [ ] 키 값 컬럼 마스크 토글 버튼 클릭 시 해당 행 평문 3초 노출 후 자동 재마스킹
- [ ] `.form-switch` 토글 클릭 시 확인 모달 선행, "취소" 시 스위치 원위치
- [ ] 테이블 다중 선택 시 상단에 대량 액션 바(활성화 / 비활성화 / 삭제) 슬라이드다운 표시
- [ ] `SCR-03` 라우팅 규칙 목록 행 드래그로 우선순위 조정 (drag handle 아이콘 좌측 배치, 드롭 시 순서 즉시 반영)
- [ ] `SCR-03` 규칙 행 클릭 시 우측 서브패널에 규칙 상세 및 인라인 편집 폼 슬라이드인
- [ ] `SCR-04` "요청 전송" 클릭 시 목업 응답을 우측 패널에 JSON 포맷으로 렌더링 (어떤 키/프로바이더로 라우팅됐는지 헤더 표시)
- [ ] `SCR-05` 컴플라이언스 설정 저장 시 "적용하면 모든 키에 영향이 있습니다" 경고 모달 선행
- [ ] 사이드바 각 항목 키보드 포커스 + Enter 이동 지원 (Tab 순서 보장)
- [ ] `.alert--warning` 경보 영역 X 버튼으로 개별 해제 가능, 해제 후 재표시 없음
- [ ] 테이블 컬럼 헤더 클릭으로 오름차순/내림차순 정렬 (`.table__sort` 아이콘 상태 전환)

---

## 6. 디자인 토큰

| 토큰 | 값 | 비고 |
|------|-----|------|
| 팔레트 | 딥네이비 (deep-navy) | 기술팀 전용 운영 도구. 어두운 배경에서 상태 색(green/yellow/red)의 대비가 명확하게 분리됨 |
| font-base | 14px | 정보 밀도 우선. 테이블 행 높이를 줄이고 더 많은 항목 노출 |
| spacing-unit | 4px | `--space-*` 4px 기반. 컴팩트한 운영 도구 밀도 |
| radius-card | 6px (`--radius-md`) | 각진 느낌 유지. 장식적 곡선 배제 |
| sidebar-width | 260px | 레이블 항상 노출. collapse 없음 |
| topbar-height | 52px | 화면 낭비 최소화 |
| table-row-height | 44px | `.table--compact` 변형 적용 기준 |
| status-color-active | `--color-success` | 키 활성 상태 |
| status-color-degraded | `--color-warning` | 응답 지연/부분 장애 |
| status-color-inactive | `--color-error` | 비활성/삭제된 키 |
| dark-mode | 기본 활성화 | 기술팀 운영 도구. 다크 모드 기본값으로 시작 |

---

## 7. 프로토타입 전략

- **1차 (회의용)**: 순수 HTML/CSS/JS로 100% 구현 가능. 5개 화면을 각각 독립 HTML 파일(`index.html`, `keys.html`, `routing.html`, `console.html`, `compliance.html`)로 분리한다. `_vendor/fde/` 프레임워크에서 `.sidebar`, `.stat-card`, `.table`, `.modal`, `.form-switch`, `.badge`, `.toast`를 그대로 사용하므로 신규 CSS 작성량이 최소화된다. `layout.css`에서 사이드바-메인 2컬럼 grid를 정의하고, `pages.css`에서 화면별 특수 레이아웃(콘솔 좌우 분할, 키 마스킹 토글 스타일)만 추가 작성한다. 드래그 정렬은 `SortableJS` CDN을 사용한다.

- **2차 (확장)**: 실제 API 연동, 실시간 상태 폴링(프로바이더 헬스), 키 로테이션 자동화가 필요해지는 시점에 React + TanStack Query로 전환한다. HTML 프로토타입의 컴포넌트 구조와 `_vendor/fde/` CSS 클래스는 그대로 유지할 수 있어 마이그레이션 비용이 낮다.

- **구현 우선순위**:
  1. `SCR-02` 프로바이더 & 키 관리 — 핵심 조작 화면. 마스킹 토글, 스위치 확인 모달, 테이블 대량 액션까지 포함
  2. `SCR-01` 오버뷰 대시보드 — KPI 카드 + 경보 영역. `SCR-02` 완성 후 데이터 연결
  3. `SCR-03` 라우팅 규칙 설정 — SortableJS 드래그 + 서브패널 슬라이드인
  4. `SCR-04` API 테스트 콘솔 — 목업 응답 JSON 하드코딩으로 시연 가능
  5. `SCR-05` 보안 & 컴플라이언스 — 폼 구조 단순. 가장 마지막 구현
