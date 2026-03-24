# analyze:learn v2 — FDE 기반 인터랙티브 강좌 생성기

> 코드베이스를 분석하여 FDE 프레임워크 기반의 폴더형 인터랙티브 강좌를 생성한다.

## 변경 동기

v1의 퀴즈가 토큰 대비 학습 효과가 낮다. 퀴즈에 소비되던 토큰을 시각화(차트, 아키텍처 맵, 채팅 시뮬레이션)로 재투자하고, FDE 디자인 시스템을 적용하여 프로토타입 수준의 비주얼 품질을 달성한다.

## v1 대비 변경 요약

### 삭제

| 항목 | 이유 |
|------|------|
| 퀴즈(Multiple-Choice, Scenario Quiz) 전체 | 토큰 절약 → 시각화로 재투자 |
| 단일 HTML 출력 규칙 | 폴더 구조로 전환 |
| 자체 CSS/JS 인라인 규칙 | FDE 프레임워크 사용 |
| `interactive-elements.md` 퀴즈 패턴 | 불필요 |

### 추가

| 항목 | 내용 |
|------|------|
| 출력 구조 | `index.html` + `css/` + `js/` + `components/` (FDE mirror) |
| 모듈 수 | 5~8개 → 10~12개 (코드베이스에 따라 유동) |
| 4대 시각화 | ApexCharts, Vis-network, Group Chat, Fullpage.js |
| 테마 자동 선택 | 9개 팔레트 중 코드베이스 성격 기반 매칭 |
| `data.js` 스키마 | `APP_DATA.modules[]`, `APP_DATA.chats[]`, `APP_DATA.archMap`, `APP_DATA.charts[]` |
| 신규 모듈 4개 | 보안, 테스트, 설정/환경, 확장 포인트 |
| v1 design-system.md | FDE 시맨틱 변수로 대체 (v1 CSS 변수 폐기) |
| SKILL.md 재작성 | 구현 시 v2 내용으로 전면 교체 필요 |

### 유지

| 항목 | 비고 |
|------|------|
| 코드↔한국어 나란히 번역 | 핵심, 변경 없음 |
| 용어집 Tippy 툴팁 | FDE Tippy.js로 업그레이드 |
| "Show, don't tell" 원칙 | 강화 (시각화 4종 추가) |
| 커스텀 은유 (모듈당 1개) | 유지 |
| 4단계 프로세스 | 유지, 빌드 단계에 components/ 복사 추가 |

---

## 1. 출력 폴더 구조

```
.gido/courses/<project-name>/
├── index.html                  ← Fullpage.js SPA, 모듈별 <section>
├── css/
│   └── course.css              ← 강좌 전용 커스텀 스타일 (max 2 파일)
├── js/
│   ├── data.js                 ← APP_DATA: 모듈, 액터, 의존성, 채팅 시나리오
│   ├── components.js           ← renderArchMap(), renderChat(), renderChart()
│   ├── interactions.js         ← 이벤트 핸들러, Vis-network 클릭, 채팅 재생
│   └── app.js                  ← Fullpage.js 초기화 + 네비게이션 + 다크모드
└── components/
    ├── css/                    ← .gido/prototypes/_vendor/fde/에서 복사
    │   ├── reset.css
    │   ├── tokens.css
    │   ├── typography.css
    │   ├── components.css
    │   ├── utilities.css
    │   ├── animations.css
    │   ├── vendor-overrides.css  ← ApexCharts 등 벤더 스타일 오버라이드
    │   └── themes/<auto-selected>.css
    ├── js/                     ← .gido/prototypes/_vendor/js/에서 선별 복사
    │   ├── fullpage.min.js     ← 풀스크린 섹션 전환
    │   ├── vis-network.min.js  ← 인터랙티브 아키텍처 맵
    │   ├── apexcharts.min.js   ← 데이터 흐름 차트
    │   ├── tippy-bundle.umd.min.js  ← 용어집 툴팁 (Popper v1 내장 번들)
    │   ├── gsap.min.js         ← 스크롤 애니메이션
    │   ├── gsap-scroll.min.js  ← ScrollTrigger
    │   └── anime.min.js        ← Group Chat 타이핑 애니메이션
    └── dark-mode.js            ← FDE 다크모드 토글 스크립트
```

### 규칙

- **CSS 소스**: `components/css/`는 `.gido/prototypes/_vendor/fde/`에서 복사 (심볼릭 링크 아님, WSL 호환)
- **JS 소스**: `components/js/`는 `.gido/prototypes/_vendor/js/`에서 7개만 선별 복사 (~2MB)
- **Tippy.js**: 반드시 `tippy-bundle.umd.min.js` (Popper v1 내장) 사용. Popper v2와 동시 로드 금지 (크래시 발생)
- **vendor-overrides.css**: ApexCharts, Tippy 등 벤더 라이브러리의 FDE 테마 호환 오버라이드. 반드시 포함
- **dark-mode.js**: FDE 표준 다크모드 토글. `app.js`에서 별도 구현하지 않고 이 스크립트를 사용
- `course.css`는 FDE `@layer custom { }` 래퍼로 감싸야 컴포넌트 오버라이드가 올바르게 동작
- `components/css/components.css` 이름 중복 허용 (경로가 다르므로 무관)

### CSS 변수 체계

v2는 **FDE 시맨틱 변수만 사용**한다. v1의 `references/design-system.md` CSS 변수(`--color-bg`, `--color-accent` 등)는 폐기한다.

- FDE 변수: `--color-primary`, `--color-background`, `--color-surface` 등 35개 시맨틱 변수
- 테마 전환: `[data-theme="dark"]` 셀렉터로 35개 변수 일괄 오버라이드
- `course.css`에서 v1 변수를 사용하지 않는다

---

## 2. 모듈 구조 (10~12개)

각 모듈에 최소 2개 시각화 요소를 포함한다. 최소 8개, 최대 12개.

**스킵 vs 적응 규칙**:
- M1~M5, M8, M11, M12: 핵심 모듈 — 스킵 불가 (최소 8개 보장)
- M6(보안), M7(테스트), M9(설정), M10(확장): 해당 영역이 없으면 **적응** (예: M6 → "이 프로젝트에 인증이 없는 이유 — 언제 추가해야 하는가")
- 적응해도 의미가 없으면 스킵 가능하나, 최소 8개 미만으로 떨어지지 않는다

```
M1:  이 앱이 뭘 하는가 (사용자 여정)
     → Group Chat: 사용자 ↔ 시스템 대화 시뮬레이션
     → ApexCharts: 주요 기능별 코드량 비교 바 차트

M2:  등장인물 소개 (핵심 컴포넌트/액터)
     → Vis-network: 전체 아키텍처 맵 (클릭 탐색)
     → 코드↔한국어 번역 블록

M3:  대화 방법 (데이터 흐름)
     → Group Chat: 컴포넌트 A → B → C 메시지 릴레이
     → ApexCharts: 이벤트/호출 흐름 타임라인

M4:  외부 세계 (API, DB, 서드파티)
     → Vis-network: 내부↔외부 경계 맵
     → 코드↔한국어 번역 블록

M5:  영리한 트릭 (캐싱, 에러 처리, 최적화)
     → ApexCharts: 성능 비교 before/after
     → Group Chat: 에러 발생 시 컴포넌트 반응 시뮬레이션

M6:  보안과 권한 (인증, 인가, 시크릿 관리)
     → Vis-network: 인증 흐름 맵 (토큰/세션/미들웨어)
     → Group Chat: 권한 없는 요청 → 거부 시나리오

M7:  테스트 전략 (무엇을 어떻게 검증하는가)
     → ApexCharts: 테스트 커버리지 히트맵/모듈별 비교
     → 코드↔한국어: 테스트 코드 읽기

M8:  고장 시나리오 (디버깅 직감)
     → Group Chat: 버그 발생 → 추적 과정 대화
     → Vis-network: 영향 범위(blast radius) 시각화

M9:  설정과 환경 (config, env, 빌드 파이프라인)
     → ApexCharts: 빌드/배포 파이프라인 흐름도
     → 코드↔한국어: 설정 파일 해독

M10: 확장 포인트 (플러그인, 훅, 미들웨어)
     → Vis-network: 확장 지점 맵 (어디에 꽂을 수 있는가)
     → Group Chat: 플러그인 등록 → 실행 시뮬레이션

M11: 전체 그림 (아키텍처 종합)
     → Vis-network: 풀 아키텍처 맵 (M2 확장판, 전체 연결)
     → ApexCharts: 모듈별 복잡도/의존성 요약

M12: 다음 단계 (AI에게 지시하는 법)
     → 프롬프트 템플릿: "이 코드에서 X를 바꾸려면"
     → 코드↔한국어: 변경 시 영향받는 파일 가이드
```

---

## 3. 4대 시각화 요소

### 3.0 APP_DATA.modules[] 스키마

모듈 목록 메타데이터. 커리큘럼 설계 단계에서 생성:

```javascript
APP_DATA.modules = [
  { id: "m1",  title: "이 앱이 뭘 하는가",      subtitle: "사용자 여정",           metaphor: "택배 추적",  skip: false },
  { id: "m2",  title: "등장인물 소개",           subtitle: "핵심 컴포넌트",          metaphor: "회사 조직도", skip: false },
  { id: "m6",  title: "보안과 권한",             subtitle: "인증, 인가, 시크릿",     metaphor: "건물 출입증", skip: false },
  { id: "m6",  title: "이 프로젝트에 인증이 없는 이유", subtitle: "언제 추가해야 하는가", metaphor: "열린 사무실", skip: false, adapted: true }
  // adapted: true → 해당 영역이 없어서 적응된 모듈
];
```

### 3.1 ApexCharts 데이터 흐름 차트

| 용도 | 차트 유형 | 모듈 |
|------|----------|------|
| 기능별 코드량 비교 | 수평 바 차트 | M1 |
| 이벤트/호출 흐름 타임라인 | 라인 차트 | M3 |
| 성능 비교 before/after | 그룹 바 차트 | M5 |
| 테스트 커버리지 | 히트맵 / 도넛 | M7 |
| 빌드 파이프라인 | 타임라인 차트 | M9 |
| 모듈별 복잡도 | 레이더 차트 | M11 |

`data.js` 구조:

```javascript
APP_DATA.charts = [
  {
    id: "code-volume",
    module: "m1",
    type: "bar",
    title: "기능별 코드량",
    data: {
      categories: ["Router", "Auth", "Database", "API"],
      series: [{ name: "줄 수", data: [85, 142, 210, 67] }]
    }
  }
];
```

### 3.2 Vis-network 인터랙티브 아키텍처 맵

3단계 줌 레벨:

| 모듈 | 맵 유형 | 노드 수 | 설명 |
|------|---------|---------|------|
| M2 | 전체 개요 | 5~10 | 핵심 액터만, 그룹 박스로 레이어 구분 |
| M4 | 경계 맵 | 8~15 | 내부(파란) ↔ 외부(주황) 영역 분리 |
| M6 | 인증 흐름 | 6~12 | 토큰/세션/미들웨어 경로 강조 |
| M8 | 영향 범위 | 전체 | 장애 노드 빨간색 → 전파 경로 애니메이션 |
| M10 | 확장 지점 | 전체 | 플러그인/훅 포인트를 초록 별표로 표시 |
| M11 | 풀 맵 | 전체 | M2~M10 모든 노드 통합, 레이어 토글 |

구현 규칙:
- 노드 클릭 → Tippy 팝업 (파일명, 줄 수, 역할, 의존성)
- 엣지 = 의존 관계, 두께 = 호출 빈도 (`data.js`에서 weight)
- 레이어 토글 체크박스: 코어/인프라/외부/테스트 등 on/off
- 줌/팬: Vis-network 내장
- 노드 색상 = Group Chat 액터 색상과 통일

`data.js` 구조:

```javascript
APP_DATA.archMap = {
  nodes: [
    { id: "router",  label: "Router",      group: "core",     file: "src/router.ts",  lines: 85,  role: "HTTP 요청 라우팅" },
    { id: "auth",    label: "AuthService", group: "core",     file: "src/auth.ts",    lines: 142, role: "JWT 검증 + 세션관리" },
    { id: "db",      label: "Database",    group: "infra",    file: "src/db.ts",      lines: 210, role: "PostgreSQL 접속" },
    { id: "stripe",  label: "Stripe API",  group: "external", file: null,             lines: 0,   role: "결제 처리" }
  ],
  edges: [
    { from: "router", to: "auth",   weight: 3, label: "인증 미들웨어" },
    { from: "auth",   to: "db",     weight: 2, label: "사용자 조회" },
    { from: "auth",   to: "stripe", weight: 1, label: "결제 검증" }
  ],
  groups: {
    core:     { color: "#60a5fa", label: "코어" },
    infra:    { color: "#fbbf24", label: "인프라" },
    external: { color: "#fb923c", label: "외부" },
    test:     { color: "#34d399", label: "테스트" }
  }
};
```

### 3.3 Group Chat 시뮬레이션

컴포넌트가 "사람처럼" 대화하는 형식으로 데이터 흐름을 보여준다.

구현 규칙:
- 각 컴포넌트 = 고유 색상 + 아이콘 (Vis-network 액터 색상과 동일)
- 메시지는 Anime.js로 타이핑 효과 (한 글자씩 등장, 300ms 간격)
- 재생/일시정지/다시재생 컨트롤
- 각 메시지에 Tippy 툴팁: 실제 코드에서 이 동작이 일어나는 `파일:라인` 표시
- 한국어로 대화, 기술 용어에는 용어집 툴팁 자동 적용

`data.js` 구조:

```javascript
APP_DATA.chats = [
  {
    id: "auth-flow",
    module: "m1",
    title: "로그인 요청이 들어오면",
    messages: [
      { actor: "Router",         color: "#60a5fa", msg: "사용자가 /login 으로 왔어",  file: "src/router.ts:42" },
      { actor: "AuthController", color: "#34d399", msg: "알겠어, 토큰 검증할게",      file: "src/auth.ts:15" },
      { actor: "Database",       color: "#fbbf24", msg: "이 토큰 만료됐는데?",        file: "src/db.ts:88" },
      { actor: "ErrorHandler",   color: "#f87171", msg: "401 Unauthorized 보낼게",   file: "src/error.ts:23" }
    ]
  }
];
```

### 3.4 Fullpage.js 풀스크린 섹션

- 모듈 전환: 위/아래 스크롤 또는 키보드 ↑↓
- 모듈 내부: `fp-auto-height` 클래스로 자유 스크롤 허용
- 사이드 네비게이션 도트 표시
- 모바일: 스와이프 제스처

---

## 4. 테마 자동 선택 로직

코드베이스 분석 단계(1단계)에서 파일 패턴, package.json 의존성, README 키워드로 자동 분류:

| 코드베이스 성격 | 테마 | 근거 |
|---------------|------|------|
| 대시보드/데이터/분석 | `cool-indigo` | 차분한 정보 밀도 |
| API/백엔드/서버 | `deep-navy` | 터미널 친화적 |
| 프론트엔드/UI/디자인 | `vivid-purple` | 크리에이티브 |
| DevOps/인프라/CI | `mono-slate` | 무채색 엔지니어링 |
| 금융/핀테크/결제 | `solid-green` | 신뢰/안정 |
| 교육/문서/콘텐츠 | `warm-sunset` | 따뜻한 접근성 |
| 의료/헬스케어 | `clean-mint` | 청결/안전 |
| AI/ML/데이터사이언스 | `sky-blue` | 미래지향 |
| 게임/엔터테인먼트 | `fresh-green` | 활기/에너지 |

판단 기준:
- `package.json` dependencies 키워드 (react, express, tensorflow 등)
- 파일 패턴 (`.tsx` 위주 → 프론트엔드, `Dockerfile` + `k8s/` → DevOps)
- README.md 키워드
- 애매하면 `cool-indigo` 기본값

---

## 5. 빌드 프로세스 (4단계)

### 1단계: 코드베이스 분석 (기존 유지)

- 핵심 파일 읽기, 데이터 흐름 추적, 액터 파악
- 추가: 테마 자동 선택 판단
- 추가: `APP_DATA` 스키마 설계 (modules, nodes, edges, chats, charts)

### 2단계: 커리큘럼 설계 (확장)

- 10~12개 모듈 구성 (코드베이스에 해당 없으면 스킵, 최소 10개)
- 모듈당 시각화 요소 2개 이상 배치
- Group Chat 시나리오 스크립트 작성
- Vis-network 노드/엣지 설계

### 3단계: 빌드 (변경)

```
3-1. components/ 폴더 복사
     CSS: .gido/prototypes/_vendor/fde/ → courses/<name>/components/css/
          (reset, tokens, typography, components, utilities, animations, vendor-overrides + 테마 1개)
     JS:  .gido/prototypes/_vendor/js/ → courses/<name>/components/js/
          (fullpage, vis-network, apexcharts, tippy-bundle, gsap, gsap-scroll, anime)
     dark-mode.js: .gido/prototypes/_vendor/fde/dark-mode.js → courses/<name>/components/

3-2. 스캐폴딩
     index.html 셸 (Fullpage.js 구조, <section> 12개)
     app.js (Fullpage 초기화 + 다크모드 + 네비게이션)
     data.js (APP_DATA 전체 구조)

3-3. 모듈별 순차 작성
     각 모듈의 HTML 섹션 + components.js 함수 + interactions.js 핸들러
     모듈 완성 후 다음 모듈로 (품질 저하 방지)

3-4. 마감
     Fullpage.js 초기화 검증
     다크모드 토글 동작 확인
     반응형 (모바일 스택 레이아웃) 검증
     FOUC 방지 인라인 스크립트
```

### 4단계: 리뷰 (기존 유지)

- 브라우저에서 열고 피드백 요청

---

## 6. 유지되는 콘텐츠 규칙

### 코드↔한국어 번역 (변경 없음)

- 좌: 실제 코드 (수정 금지, 자연스럽게 짧은 5~10줄 선택)
- 우: 줄별 한국어 설명 ("why" 위주)

### 용어집 Tippy 툴팁 (업그레이드)

- 기존: 자체 CSS 툴팁 → 신규: FDE Tippy.js 사용
- `position: fixed` + `getBoundingClientRect()` (클리핑 방지)
- 1%라도 모를 수 있는 용어면 무조건 추가

### "Show, don't tell" (강화)

- 텍스트 블록 최대 2~3문장, 4번째 문장 → 시각 요소로 전환
- 모듈당 화면의 50% 이상 시각 요소

### 커스텀 은유 (유지)

- 모듈당 1개, 중복 금지
- 은유 → 즉시 코드 연결

---

## 7. 접근성 (a11y)

시각화 중심이지만 최소 접근성을 보장한다:

- **ARIA landmarks**: `<section role="region" aria-label="모듈 1: 이 앱이 뭘 하는가">`
- **키보드 네비게이션**: Fullpage.js ↑↓ + Tab으로 인터랙티브 요소 순회
- **Focus ring**: `2px outline + 2px offset` (FDE components.css 내장)
- **Reduced motion**: `@media (prefers-reduced-motion: reduce)` — 애니메이션 비활성화, Group Chat은 즉시 표시
- **Vis-network 대체 텍스트**: 맵 컨테이너에 `aria-label`로 노드/엣지 요약 텍스트
- **ApexCharts 대체**: `<table>` fallback을 `sr-only` 클래스로 숨김 제공
- **색상 대비**: FDE 테마가 WCAG AA 대비를 보장 (4.5:1 이상)

---

## 8. 실패 방지 체크리스트

| # | 실패 패턴 | 방지책 |
|---|----------|--------|
| 1 | Tippy 툴팁 클리핑 | `position: fixed` + body에 append |
| 2 | 툴팁 부족 | 공격적으로 추가, 의심되면 무조건 |
| 3 | 텍스트 벽 | 2~3문장 + 시각 요소 없으면 실패 |
| 4 | 은유 재사용 | 모듈당 고유 은유 1개 |
| 5 | 코드 수정 | 원본 코드 절대 수정 금지, 짧은 스니펫 선택 |
| 6 | Fullpage.js mandatory 스냅 | `proximity`만 사용, mandatory 금지 |
| 7 | 뒷부분 품질 저하 | 순차 작성 + 모듈별 검증 |
| 8 | 시각화 부족 | 모듈당 최소 2개 시각화 필수 |
| 9 | 가로 스크롤바 | `white-space: pre-wrap`, `overflow-x: hidden` |
| 10 | components/ 복사 누락 | 빌드 3-1단계에서 존재 확인 후 복사 |
| 11 | 액터 색상 불일치 | Vis-network groups.color = Chat actor color |
| 12 | 다크모드 FOUC | `<head>` 인라인 스크립트로 localStorage 체크 |
| 13 | Tippy + Popper v2 크래시 | `tippy-bundle.umd.min.js` (Popper v1 내장)만 사용, Popper v2 별도 로드 금지 |
| 14 | JS 라이브러리 누락 | `_vendor/js/`에서 복사, `_vendor/fde/`에는 CSS만 있음 |
| 15 | v1 CSS 변수 혼용 | FDE 시맨틱 변수만 사용, v1 `--color-bg` 등 사용 금지 |

---

## 9. 구현 시 SKILL.md 업데이트 항목

v2 구현 시 SKILL.md를 전면 재작성해야 한다. 주요 변경점:

| 항목 | v1 → v2 |
|------|---------|
| description | "단일 HTML 파일" → "FDE 기반 폴더형 강좌" |
| 모듈 수 | "5-8개" → "8-12개" |
| 퀴즈 섹션 전체 | 삭제 |
| 외부 의존성 | "Google Fonts CDN만" → "FDE CSS + 7개 JS 라이브러리 (로컬)" |
| 출력 형식 | "단일 .html" → "폴더 (index.html + css/ + js/ + components/)" |
| 시각화 요소 | 자체 CSS 애니메이션 → "ApexCharts, Vis-network, Group Chat, Fullpage.js" |
| references/design-system.md | FDE 테마 시스템으로 대체 |
| references/interactive-elements.md | 퀴즈 패턴 삭제, 비퀴즈 패턴 유지 |
