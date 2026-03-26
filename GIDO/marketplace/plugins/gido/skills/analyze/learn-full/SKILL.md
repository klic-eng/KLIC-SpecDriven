---
name: analyze:learn-full
description: >
  코드베이스를 인터랙티브 HTML 강좌 폴더로 변환 — FDE 디자인 시스템 기반.
  Fullpage.js 풀스크린 모듈, Vis-network 아키텍처 맵, ApexCharts 차트,
  Group Chat 시뮬레이션, 코드↔한국어 번역, 용어집 툴팁을 포함한다.

  트리거:
  - "강좌 full로 만들어줘", "인터랙티브 강좌"
  - "풀 모드 강좌", "자세하게 강좌 만들어줘"
  - analyze:learn에서 Full 모드 선택 시
context: fork
---

# 코드베이스 → 인터랙티브 강좌 (Full)

코드베이스를 FDE 디자인 시스템 기반의 인터랙티브 강좌 폴더로 변환한다.
Fullpage.js 풀스크린 모듈, Vis-network 아키텍처 맵, ApexCharts 데이터 차트,
Group Chat 컴포넌트 대화 시뮬레이션을 포함한다.

> 원본: [zarazhangrui/codebase-to-course](https://github.com/zarazhangrui/codebase-to-course)
> GIDO Full 모드: FDE 디자인 시스템 기반 폴더형 인터랙티브 강좌

## 첫 실행 안내

스킬이 처음 호출되고 대상 코드베이스가 지정되지 않았으면:

> **아무 코드베이스든 인터랙티브 강좌로 만들어드립니다.**
>
> 대상을 지정해주세요:
> - **로컬 폴더** — "이 프로젝트를 강좌로 만들어줘"
> - **GitHub 링크** — "https://github.com/user/repo 강좌로 만들어줘"
> - **현재 프로젝트** — 이미 코드베이스 안에 있다면 "이 코드 강좌로"
>
> 코드를 분석하고, 모든 게 어떻게 맞물리는지 파악한 뒤, 아키텍처 맵·데이터 차트·컴포넌트 대화 시뮬레이션·코드↔한국어 설명이 포함된 강좌를 생성합니다.

GitHub 링크 제공 시 먼저 클론: `git clone <url> /tmp/<repo-name>`.
"이 코드베이스" 등이면 현재 작업 디렉토리 사용.

## 출력 구조

```
.gido/courses/<project-name>/
├── index.html                  ← Fullpage.js SPA, 모듈별 <section>
├── css/
│   └── course.css              ← @layer custom { } 래퍼, 강좌 전용 스타일
├── js/
│   ├── data.js                 ← APP_DATA: modules, archMap, chats, charts
│   ├── components.js           ← renderArchMap(), renderChat(), renderChart()
│   ├── interactions.js         ← 이벤트 핸들러, Vis-network 클릭, 채팅 재생
│   └── app.js                  ← Fullpage.js 초기화 + 네비게이션
└── components/
    ├── css/                    ← .gido/prototypes/_vendor/fde/에서 복사
    │   ├── fullpage.min.css    ← .gido/prototypes/_vendor/css/에서 복사 (CRITICAL)
    │   ├── reset.css
    │   ├── tokens.css
    │   ├── typography.css
    │   ├── components.css
    │   ├── utilities.css
    │   ├── animations.css
    │   ├── vendor-overrides.css
    │   └── themes/<auto-selected>.css
    ├── js/                     ← .gido/prototypes/_vendor/js/에서 선별 복사
    │   ├── fullpage.min.js
    │   ├── vis-network.min.js
    │   ├── apexcharts.min.js
    │   ├── popper.min.js         ← Tippy 의존성 (반드시 tippy보다 먼저 로드)
    │   ├── tippy.umd.min.js     ← 용어집 툴팁 (UMD, popper 필요)
    │   ├── gsap.min.js
    │   ├── ScrollTrigger.min.js ← GSAP ScrollTrigger 플러그인
    │   └── anime.min.js
    └── dark-mode.js            ← FDE 다크모드 토글
```

**CSS 소스**: `components/css/` → `.gido/prototypes/_vendor/fde/`
**Fullpage CSS**: `components/css/fullpage.min.css` → `.gido/prototypes/_vendor/css/fullpage.min.css` (FDE가 아닌 vendor/css에서 복사!)
**JS 소스**: `components/js/` → `.gido/prototypes/_vendor/js/`
**Tippy.js**: `popper.min.js`를 `tippy.umd.min.js`보다 먼저 로드. 로드 순서: popper → tippy.
**CSS 변수**: FDE 시맨틱 변수만 사용 (`--color-primary`, `--color-background` 등 35개). v1 변수 사용 금지.
**course.css**: `@layer custom { }` 래퍼 필수.

## 대상 학습자

**"바이브 코더"** — AI 코딩 도구로 자연어 지시만으로 소프트웨어를 만드는 사람.
전통적 CS 교육 없이 동작하는 걸 만들었지만, 내부가 어떻게 돌아가는지는 모름.

**기술 배경 제로 가정.** 변수부터 API, 데이터베이스까지 모든 CS 개념을 일상 언어로 설명.

**학습 목표 (실용적):**
- AI 코딩 도구를 더 잘 **조종**하기
- AI가 **틀릴 때 감지**하기
- AI가 **막힐 때 개입**하기
- 엔지니어와 **자신감 있게 대화**하기
- **소프트웨어 어휘** 습득하기

---

## 프로세스 (4단계)

### 1단계: 코드베이스 분석

HTML 작성 전, 코드베이스를 깊이 이해한다.

**추출할 것:**
- 주요 "배우"(컴포넌트, 서비스, 모듈)와 역할
- 핵심 사용자 여정
- 주요 API, 데이터 흐름, 통신 패턴
- 영리한 엔지니어링 패턴 (캐싱, 지연 로딩, 에러 처리)
- 기술 스택과 각 선택의 이유

**추가 분석:**
- **테마 자동 선택** — 코드베이스 성격 판단 (아래 테마 선택 로직 참조)
- **APP_DATA 스키마 설계** — modules, nodes, edges, chats, charts 구조 설계

**앱이 뭘 하는지 직접 파악**한다 — 사용자에게 설명을 요구하지 않는다.

### 2단계: 커리큘럼 설계

8~12개 모듈로 구성. 최소 8개, 최대 12개.

```
M1:  이 앱이 뭘 하는가 (사용자 여정)
     → Group Chat: 사용자 ↔ 시스템 대화 시뮬레이션
     → ApexCharts: 기능별 코드량 비교

M2:  등장인물 소개 (핵심 컴포넌트/액터)
     → Vis-network: 전체 아키텍처 맵 (클릭 탐색)
     → 코드↔한국어 번역 블록

M3:  대화 방법 (데이터 흐름)
     → Group Chat: 컴포넌트 메시지 릴레이
     → ApexCharts: 이벤트 흐름 타임라인

M4:  외부 세계 (API, DB, 서드파티)
     → Vis-network: 내부↔외부 경계 맵
     → 코드↔한국어 번역 블록

M5:  영리한 트릭 (캐싱, 에러 처리, 최적화)
     → ApexCharts: 성능 비교 before/after
     → Group Chat: 에러 시 컴포넌트 반응

M6:  보안과 권한 (인증, 인가, 시크릿 관리)
     → Vis-network: 인증 흐름 맵
     → Group Chat: 권한 없는 요청 거부 시나리오

M7:  테스트 전략 (무엇을 어떻게 검증하는가)
     → ApexCharts: 테스트 커버리지 비교
     → 코드↔한국어: 테스트 코드 읽기

M8:  고장 시나리오 (디버깅 직감)
     → Group Chat: 버그 추적 과정 대화
     → Vis-network: 영향 범위(blast radius)

M9:  설정과 환경 (config, env, 빌드 파이프라인)
     → ApexCharts: 빌드/배포 파이프라인 흐름도
     → 코드↔한국어: 설정 파일 해독

M10: 확장 포인트 (플러그인, 훅, 미들웨어)
     → Vis-network: 확장 지점 맵
     → Group Chat: 플러그인 등록 → 실행 시뮬레이션

M11: 전체 그림 (아키텍처 종합)
     → Vis-network: 풀 아키텍처 맵 (M2 확장판)
     → ApexCharts: 모듈별 복잡도/의존성 요약

M12: 다음 단계 (AI에게 지시하는 법)
     → 프롬프트 템플릿: "이 코드에서 X를 바꾸려면"
     → 코드↔한국어: 변경 시 영향받는 파일 가이드
```

**스킵 vs 적응 규칙:**
- M1~M5, M8, M11, M12: 핵심 모듈 — 스킵 불가 (최소 8개 보장)
- M6, M7, M9, M10: 해당 영역이 없으면 **적응** (예: M6 → "이 프로젝트에 인증이 없는 이유 — 언제 추가해야 하는가")
- 적응해도 의미가 없으면 스킵 가능하나, 최소 8개 미만 금지

**슬라이드 구조 (MANDATORY):**

```
모듈 = Fullpage.js 수직 섹션 (↑↓ 스크롤로 모듈 전환)
슬라이드 = Fullpage.js 수평 슬라이드 (←→ 스와이프로 모듈 내 페이지 전환)

모듈 1개 = 최소 5장 수평 슬라이드

모듈 1 (수직)
├── 슬라이드 1: 도입 (은유 + 2~3문장 + 용어집 툴팁)
├── 슬라이드 2: 시각화 A (Group Chat 또는 Vis-network 맵)
├── 슬라이드 3: 코드↔한국어 번역 블록 + 콜아웃
├── 슬라이드 4: 상세 테이블 또는 시각화 B (차트)
└── 슬라이드 5: 정리 + 콜아웃 ("아하!" 인사이트)

모듈 2 (수직)
├── 슬라이드 1: ...
└── ...
```

**핵심 원칙: 슬라이드 1장 = 개념 1개.** 스크롤 없이 한 화면에 보여야 한다.

**각 슬라이드 최소 구성 — "부실 슬라이드" 정의:**

슬라이드 하나에 `<h3>` + 시각요소 1개만 있고 설명이 없으면 **부실 슬라이드**다.
**부실 슬라이드는 즉시 보강해야 한다.**

| 슬라이드 유형 | 필수 요소 | 최소 분량 | 금지 |
|-------------|----------|----------|------|
| 도입 | 은유 + 설명 + 툴팁 | `<p>` 3개 이상 (각 2~3문장), 툴팁 5개 이상, 콜아웃 1개 | h2 + 한 줄 설명만 |
| 시각화 | Chat / Map / Chart + 설명 | 시각요소 1개 + 전후 설명 `<p>` 2개 이상 | 시각요소만 덩그러니 |
| 코드 번역 | 코드↔한국어 블록 + 콜아웃 | 코드 **8~15줄**, 한국어 해설 **줄마다 설명**, 툴팁 3개 이상, 콜아웃 1개 | 코드 3줄 + 한 줄 설명 |
| 테이블/데이터 | 테이블 + 설명 + 콜아웃 | 행 **5개 이상**, 전후 설명 `<p>` 2개, 콜아웃 1개 | 테이블만 |
| 정리 | 콜아웃 + 핵심 정리 + 다음 예고 | 핵심 인사이트 3~5줄, 다음 모듈 예고 1~2문장 | "다음에서 봅니다" 한 줄 |

**슬라이드별 최소 HTML 줄 수:**
- 도입 슬라이드: **30줄 이상**
- 시각화 슬라이드: **20줄 이상** (시각요소 제외한 설명 부분만)
- 코드 번역 슬라이드: **40줄 이상** (코드 + 해설 + 콜아웃)
- 테이블 슬라이드: **25줄 이상**
- 정리 슬라이드: **15줄 이상**

**모듈별 부실 판정 (하나라도 해당되면 통과 불가):**

```
부실 체크리스트:
□ 모듈 전체 HTML이 120줄 미만인가? → 부실. 150줄 이상 목표
□ <p> 태그가 8개 미만인가? → 부실. 모듈당 최소 10개
□ data-tippy-content가 5개 미만인가? → 부실. 기술 용어마다 추가
□ 코드 번역 블록의 코드가 5줄 미만인가? → 부실. 8~15줄
□ 콜아웃이 2개 미만인가? → 부실. 도입+정리에 최소 각 1개
□ 시각요소 앞뒤에 설명 <p>가 없는가? → 부실. "이 차트는 X를 보여줍니다" 필수
□ 정리 슬라이드가 콜아웃 1개로만 끝나는가? → 부실. 핵심 정리 + 다음 예고 필요
```

**"시각요소만 덩그러니" 패턴 금지 (CRITICAL):**

```html
<!-- WRONG — 시각요소만 있고 설명 없음 -->
<div class="slide">
  <div class="slide-content">
    <h3>TRUST+ 5차원</h3>
    <div class="chart-container" data-chart-id="trust"></div>
  </div>
</div>

<!-- RIGHT — 설명으로 감싸기 -->
<div class="slide">
  <div class="slide-content">
    <h3>TRUST+ 5차원 품질 모델</h3>
    <p>GIDO는 코드 품질을 <span data-tippy-content="...">TRUST+</span> 5가지 차원으로
       측정합니다. 각 차원은 0~100점이며, 종합 점수로 A~F 등급이 결정됩니다.</p>
    <div class="chart-container" data-chart-id="trust"></div>
    <p>위 레이더 차트에서 <strong>목표선(90점)</strong>과 <strong>현재 점수</strong>의
       간격이 클수록 개선이 필요한 영역입니다. Security는 이미 95점으로 우수하지만,
       Understandability가 78점으로 가장 취약합니다.</p>
    <div class="callout callout--info">
      <strong>실무 팁:</strong> <code>gido check quality src/</code>를 실행하면
      이 5가지 점수가 자동 계산되고, 가장 낮은 차원부터 개선 제안을 받을 수 있습니다.
    </div>
  </div>
</div>
```

**콘텐츠 밀도 기준 (전체):**
- 모듈당 **최소 5장 슬라이드** — 3장 이하면 부실, 빌드 중단하고 보강
- 모듈당 **최소 150줄 HTML** — 120줄 미만이면 부실
- 모듈당 **최소 10개 `<p>` 태그** — 설명이 충분해야 함
- 코드↔번역 블록은 **모든 모듈에 최소 1장** — 코드 없는 모듈은 실패
- 코드 번역의 코드 부분은 **8~15줄** — 5줄 미만이면 부실
- 테이블(2열 이상)은 **전체에서 최소 8장** — 데이터를 시각적으로 정리
- 용어집 툴팁은 **모듈당 최소 5개** — 기술 용어마다 첫 등장 시 반드시 추가
- 콜아웃 박스는 **모듈당 최소 2개** — 도입 + 정리에 각 1개 이상
- **시각요소 앞뒤 설명 필수** — 차트/맵/채팅 앞에 "이것은 X입니다", 뒤에 "이 결과에서 Y를 알 수 있습니다"

**`<head>` CSS 로드 순서 (CRITICAL):**

```html
<!-- 1. Fullpage.js CSS — 반드시 FDE CSS보다 먼저! -->
<link rel="stylesheet" href="components/css/fullpage.min.css">
<!-- 2. FDE CSS (reset → tokens → theme → typography → components → utilities → animations → vendor-overrides) -->
<link rel="stylesheet" href="components/css/reset.css">
<link rel="stylesheet" href="components/css/tokens.css">
<link rel="stylesheet" href="components/css/themes/deep-navy.css">
<!-- ... -->
<!-- 3. Course CSS (마지막) -->
<link rel="stylesheet" href="css/course.css">
```

**HTML 구조:**

```html
<!-- 모듈 = div.section (CRITICAL: <section> 태그 아닌 <div> 사용!) -->
<!-- fullpage.js 공식 문서: 모든 예제가 <div class="section"> 사용 -->
<div class="section" data-anchor="m1">
  <!-- 슬라이드 1: 도입 -->
  <div class="slide" data-anchor="intro">
    <div class="slide-content">
      <h2>이 앱이 뭘 하는가</h2>
      <div class="module-metaphor">은유: 국회 법안 심사</div>
      <p>설명 2~3문장... <span data-tippy-content="...">용어</span></p>
    </div>
  </div>

  <!-- 슬라이드 2: Group Chat -->
  <div class="slide" data-anchor="chat">
    <div class="slide-content">
      <h3>핵심 흐름</h3>
      <div class="module-chat" data-chat-id="...">...</div>
    </div>
  </div>

  <!-- 슬라이드 3: 코드 번역 -->
  <div class="slide" data-anchor="code">
    <div class="slide-content">
      <h3>코드로 보기</h3>
      <div class="translation-block">...</div>
      <div class="callout callout--info">...</div>
    </div>
  </div>

  <!-- 슬라이드 4: 테이블/차트 -->
  <div class="slide" data-anchor="data">
    <div class="slide-content">
      <h3>데이터로 보기</h3>
      <table>...</table>
      <!-- 또는 <div class="chart-container">...</div> -->
    </div>
  </div>

  <!-- 슬라이드 5: 정리 -->
  <div class="slide" data-anchor="summary">
    <div class="slide-content">
      <h3>정리</h3>
      <div class="callout callout--success">핵심 인사이트...</div>
      <p>다음 모듈에서는 ...</p>
    </div>
  </div>
</div><!-- /section -->
```

**Fullpage.js 슬라이드 설정:**

```javascript
new fullpage('#fullpage', {
  // 라이센스 (GPLv3 오픈소스 — CRITICAL, 없으면 작동 거부)
  licenseKey: 'gplv3-license',

  // 수직 (모듈 간)
  autoScrolling: true,
  navigation: true,
  navigationPosition: 'right',

  // 수평 (슬라이드 간)
  controlArrows: true,          // ← → 화살표 표시
  slidesNavigation: true,       // 하단 도트 네비게이션
  slidesNavPosition: 'bottom',
  loopHorizontal: false,        // 마지막 슬라이드에서 첫 슬라이드로 안 돌아감

  // file:// 프로토콜 안전 — 앵커/히스토리 비활성화
  // file:// URL은 보안 오리진 제한으로 해시 네비게이션이 차단됨
  lockAnchors: true,
  recordHistory: false,

  // 공통
  scrollOverflow: true,
  fitToSection: false,
  css3: true
});
```

**슬라이드 콘텐츠 CSS:**

```css
@layer custom {
  .slide-content {
    max-width: 900px;
    margin: 0 auto;
    padding: var(--space-12) var(--space-6);
    display: flex;
    flex-direction: column;
    justify-content: center;
    min-height: 80vh;       /* 한 화면에 맞추기 */
  }
}
```

**모듈이 위 기준보다 부실하면 다음 모듈로 넘어가지 않는다.**

**커리큘럼 승인 요청 금지 — 바로 빌드.**

### 3단계: 강좌 빌드

**빌드 순서:**

```
3-1. components/ 폴더 복사
     CSS: .gido/prototypes/_vendor/fde/ → courses/<name>/components/css/
     CSS: .gido/prototypes/_vendor/css/fullpage.min.css → components/css/ (CRITICAL — 없으면 레이아웃 깨짐!)
     JS:  .gido/prototypes/_vendor/js/ → courses/<name>/components/js/ (8개: fullpage, vis-network, apexcharts, popper, tippy, gsap, ScrollTrigger, anime)
     dark-mode.js 복사

3-2. 스캐폴딩
     index.html (Fullpage.js 구조: <div class="section"> = 모듈, <div class="slide"> = 슬라이드)
     app.js (Fullpage 초기화: controlArrows + slidesNavigation)
     data.js (APP_DATA 전체 구조)
     course.css (@layer custom { } 래퍼 + .slide-content 스타일)

3-3. 모듈별 순차 작성 (CRITICAL — 가장 중요한 단계)
     한 모듈씩 작성하고, 아래 체크리스트를 **모두** 충족해야 다음 모듈로 이동.
     하나라도 NO면 보강 후 다음 모듈로 진행.

     구조 체크리스트:
     □ 수평 슬라이드 5장 이상인가?
     □ 슬라이드 1장 = 개념 1개, 스크롤 없이 한 화면인가?
     □ 코드↔한국어 번역 슬라이드 1장 이상인가?
     □ 시각화 슬라이드 (차트/맵/채팅) 2장 이상인가?
     □ 테이블 또는 용어 정리 슬라이드 1장 이상인가?

     밀도 체크리스트 (CRITICAL — 부실 슬라이드 방지):
     □ 모듈 전체 HTML이 150줄 이상인가? (120줄 미만 = 확실히 부실)
     □ <p> 태그가 10개 이상인가? (8개 미만 = 설명 부족)
     □ 용어집 툴팁(data-tippy-content)이 5개 이상인가?
     □ 콜아웃 박스가 2개 이상인가? (도입 + 정리 각 1개)
     □ 코드 번역 블록의 코드가 8줄 이상인가? (5줄 미만 = 부실)
     □ 모든 시각요소(차트/맵/채팅) 앞뒤에 설명 <p>가 있는가?
        (시각요소만 덩그러니 놓으면 = 확실히 부실)
     □ 정리 슬라이드에 핵심 정리(3줄+) + 다음 모듈 예고가 있는가?

     "부실 슬라이드" = <h3> + 시각요소 하나만 있고 설명 없음.
     이런 슬라이드가 1개라도 있으면 모듈 통과 불가.

3-4. 마감
     Fullpage.js 초기화 검증
     다크모드 토글 (components/dark-mode.js 사용)
     반응형 (모바일 스택 레이아웃)
     FOUC 방지 인라인 스크립트
     접근성 (ARIA, 키보드, reduced-motion)
```

### 4단계: 자동 검증 파이프라인 (MANDATORY)

코드 작성 완료 후 **반드시** 아래 3단계 검증을 수행한다. 검증 없이 사용자에게 "완료"라고 말하지 않는다.

#### 4-1. fde:ratio — 논리 정합성 분석

`fde:ratio` 에이전트를 호출하여 다음을 검증한다:

```
검증 항목:
□ data.js의 archMap.edges가 실제 코드베이스의 모듈 의존성과 일치하는가?
□ chats[].messages의 actor 순서가 실제 실행 흐름과 일치하는가?
□ charts[].data의 수치가 코드베이스 실태와 부합하는가? (줄 수, 비율 등)
□ modules[] 순서가 "외부→내부" 줌인 구조를 따르는가?
□ 모듈 간 설명이 상호 모순되지 않는가? (M2에서 "6개 언어"라고 했으면 M4에서도 동일)
□ 코드 번역 블록의 코드가 실제 파일 내용과 일치하는가?
□ flow 다이어그램의 단계가 실제 코드 경로와 일치하는가?
```

Agent 호출 방법:
```
Agent(subagent_type="fde:ratio", prompt="
  다음 강좌 파일들을 읽고 논리 정합성을 검증하라:
  - index.html: 모듈 구조와 콘텐츠
  - js/data.js: APP_DATA 스키마 (archMap, chats, charts)
  - 원본 코드베이스: [프로젝트 경로]

  검증 기준: data.js의 노드/엣지가 실제 코드 의존성과 일치하는지,
  chat 메시지의 실행 흐름이 정확한지, 차트 수치가 현실적인지.
  불일치 항목을 파일:줄 단위로 리포트하라.
")
```

#### 4-2. fde:veritas — 가이드/규칙 위반 검증

`fde:veritas` 에이전트를 호출하여 다음을 검증한다:

```
검증 항목:
□ fullpage.js: <div class="section"> 사용? (not <section>)
□ fullpage.js: licenseKey: 'gplv3-license' 설정?
□ fullpage.js: fullpage.min.css가 FDE CSS보다 먼저 로드?
□ fullpage.js: lockAnchors + recordHistory 설정? (file:// 안전)
□ tippy.js: popper.min.js → tippy.umd.min.js 로드 순서?
□ tippy.js: allowHTML: true 설정? (HTML 콘텐츠 사용 시)
□ tippy.js: 존재하지 않는 테마(light-border 등) 사용 안 함?
□ CSS: course.css가 @layer custom { } 래퍼 사용?
□ CSS: 하드코딩 hex/rgb 색상 없음? (var() 필수)
□ 코드 블록: white-space: pre 또는 <pre> 태그 사용?
□ 콘텐츠 밀도: 모듈당 HTML 150줄+, <p> 10개+, tippy 5개+?
□ 시각요소 앞뒤 설명 존재?
□ K-LAW_004: AI 생성 콘텐츠 표시 포함?
□ 오프라인 동작: Google Fonts 외 외부 CDN 없음?
```

Agent 호출 방법:
```
Agent(subagent_type="fde:veritas", prompt="
  다음 강좌 폴더를 검증하라: .gido/courses/[name]/
  검증 기준: learn-full 스킬의 주의사항 #1~#28 전체.
  위반 항목을 심각도(CRITICAL/HIGH/MEDIUM)로 분류하여 리포트하라.
")
```

#### 4-3. Context7 — 라이브러리 문서 대조 (3회)

Context7 MCP를 사용하여 핵심 라이브러리 3개의 설정을 공식 문서와 대조한다.
**반드시 3회 수행** (라이브러리당 1회):

```
라운드 1: fullpage.js
  resolve-library-id("fullpage.js")
  query-docs(libraryId, "licenseKey, section slide HTML structure,
    scrollOverflow, controlArrows, slidesNavigation, afterLoad callback,
    lockAnchors, recordHistory, CSS file requirement")
  → app.js 설정과 대조

라운드 2: vis-network
  resolve-library-id("vis-network")
  query-docs(libraryId, "Network initialization DataSet,
    node click event, physics barnesHut options, node shapes")
  → components.js의 renderArchMap()과 대조

라운드 3: tippy.js
  resolve-library-id("tippy.js")
  query-docs(libraryId, "data-tippy-content initialization,
    allowHTML option, theme configuration, popper dependency,
    appendTo option, UMD script loading")
  → interactions.js의 initTippy()와 대조
```

각 라운드에서 **불일치가 발견되면 즉시 수정**하고, 수정 내용을 사용자에게 보고한다.

#### 4-4. 검증 결과 종합

3단계 검증 결과를 요약 테이블로 보고한다:

```markdown
| 검증 | 에이전트 | 결과 | 발견 이슈 | 수정 |
|------|---------|------|----------|------|
| 논리 정합성 | fde:ratio | PASS/FAIL | ... | ... |
| 가이드 준수 | fde:veritas | PASS/FAIL | ... | ... |
| fullpage.js | Context7 #1 | PASS/FAIL | ... | ... |
| vis-network | Context7 #2 | PASS/FAIL | ... | ... |
| tippy.js | Context7 #3 | PASS/FAIL | ... | ... |
```

**모든 CRITICAL 이슈가 수정된 후에만 사용자에게 완료 보고.**

### 5단계: 브라우저 리뷰

4단계 검증 통과 후 브라우저에서 열어 리뷰. 내용·디자인·인터랙티브 요소 피드백 요청.

---

## 4대 시각화 요소

### ApexCharts 데이터 차트

| 용도 | 차트 유형 | 모듈 |
|------|----------|------|
| 기능별 코드량 비교 | 수평 바 | M1 |
| 이벤트 흐름 타임라인 | 라인 | M3 |
| 성능 비교 | 그룹 바 | M5 |
| 테스트 커버리지 | 히트맵/도넛 | M7 |
| 빌드 파이프라인 | 타임라인 | M9 |
| 모듈별 복잡도 | 레이더 | M11 |

### Vis-network 인터랙티브 아키텍처 맵

| 모듈 | 맵 유형 | 노드 수 |
|------|---------|---------|
| M2 | 전체 개요 | 5~10 |
| M4 | 경계 맵 (내부↔외부) | 8~15 |
| M6 | 인증 흐름 | 6~12 |
| M8 | 영향 범위 | 전체 |
| M10 | 확장 지점 | 전체 |
| M11 | 풀 맵 (전체 통합) | 전체 |

- 노드 클릭 → Tippy 팝업 (파일명, 줄 수, 역할, 의존성)
- 엣지 두께 = 호출 빈도 (weight)
- 레이어 토글 체크박스 (코어/인프라/외부/테스트)
- 노드 색상 = Group Chat 액터 색상과 통일

### Group Chat 시뮬레이션

컴포넌트가 "사람처럼" 대화하는 형식으로 데이터 흐름을 보여준다.

- 각 컴포넌트 = 고유 색상 + 아이콘 (Vis-network 색상과 동일)
- Anime.js 타이핑 효과 (한 글자씩, 300ms 간격)
- 재생/일시정지/다시재생 컨트롤
- 각 메시지에 Tippy 툴팁: 실제 코드 `파일:라인` 표시
- 한국어 대화, 기술 용어에 용어집 툴팁

### Fullpage.js 수직 + 수평 슬라이드

- **수직** (↑↓): 모듈 간 전환. 우측 도트 네비게이션
- **수평** (←→): 모듈 내 슬라이드 전환. 하단 도트 + 좌우 화살표
- `controlArrows: true` — 좌우 화살표 버튼 표시
- `slidesNavigation: true` — 하단 슬라이드 도트 표시
- `loopHorizontal: false` — 마지막→첫 슬라이드 순환 안 함
- 모바일: 좌우 스와이프 = 슬라이드 전환, 상하 스와이프 = 모듈 전환
- `scrollOverflow: true` — 슬라이드 내용이 화면보다 길면 내부 스크롤

---

## APP_DATA 스키마

```javascript
// data.js
const APP_DATA = {
  meta: {
    project: "project-name",
    theme: "cool-indigo",
    generatedAt: "2026-03-24"
  },

  modules: [
    { id: "m1", title: "이 앱이 뭘 하는가", subtitle: "사용자 여정",
      metaphor: "택배 추적", skip: false, adapted: false }
  ],

  archMap: {
    nodes: [
      { id: "router", label: "Router", group: "core",
        file: "src/router.ts", lines: 85, role: "HTTP 요청 라우팅",
        overview: true,          // M2 개요 맵에 표시 여부
        tags: ["routing"],       // M6 인증 흐름 필터용 (auth, session, middleware 등)
        extensible: false }      // M10 확장 지점 맵에서 별표 표시
    ],
    edges: [
      { from: "router", to: "auth", weight: 3, label: "인증 미들웨어" }
    ],
    groups: {
      core:     { color: "#60a5fa", label: "코어" },
      infra:    { color: "#fbbf24", label: "인프라" },
      external: { color: "#fb923c", label: "외부" },
      test:     { color: "#34d399", label: "테스트" }
    }
  },

  chats: [
    {
      id: "auth-flow", module: "m1",
      title: "로그인 요청이 들어오면",
      messages: [
        { actor: "Router", color: "#60a5fa",
          msg: "사용자가 /login 으로 왔어", file: "src/router.ts:42" }
      ]
    }
  ],

  charts: [
    {
      id: "code-volume", module: "m1", type: "bar",
      title: "기능별 코드량",
      data: {
        categories: ["Router", "Auth", "Database"],
        series: [{ name: "줄 수", data: [85, 142, 210] }]
      }
    }
  ]
};
```

---

## 테마 자동 선택

코드베이스 성격에 따라 FDE 9개 팔레트 중 자동 매칭:

| 코드베이스 성격 | 테마 | 판단 키워드 |
|---------------|------|------------|
| 대시보드/데이터/분석 | `cool-indigo` | analytics, dashboard, chart |
| API/백엔드/서버 | `deep-navy` | express, fastify, nest, django |
| 프론트엔드/UI | `vivid-purple` | react, vue, svelte, .tsx 위주 |
| DevOps/인프라 | `mono-slate` | Dockerfile, k8s, terraform |
| 금융/핀테크 | `solid-green` | payment, stripe, banking |
| 교육/문서 | `warm-sunset` | course, tutorial, docs |
| 의료/헬스케어 | `clean-mint` | health, medical, patient |
| AI/ML | `sky-blue` | tensorflow, pytorch, model |
| 게임/엔터테인먼트 | `fresh-green` | game, canvas, pixi |

판단 기준: package.json dependencies, 파일 패턴, README 키워드.
애매하면 `cool-indigo` 기본값.

---

## 콘텐츠 철학

### 보여주기, 말하지 않기 — 공격적으로 시각적

- 텍스트 블록당 **최대 2~3문장**. 4번째 문장 → 시각 요소로 변환
- 모든 화면 **최소 50% 시각적**
- 3+ 항목 → 아이콘 카드, 단계 → 플로우 다이어그램, "A가 B에게" → Group Chat

### 코드↔한국어 번역

좌우 나란히. 좌: 실제 코드 (수정 금지, 5~10줄 선택). 우: 줄별 한국어 설명 ("why" 위주).
`white-space: pre-wrap`, `overflow-x: hidden` — 가로 스크롤바 절대 금지.

### 코드 블록 렌더링 — CRITICAL

**모든 코드 블록은 반드시 `<pre>` 태그로 감싸거나 `white-space: pre` / `pre-wrap`을 적용한다.**
`<div>` 안에 코드를 넣으면 줄바꿈이 무시되어 한 줄로 이어 출력된다.

```html
<!-- WRONG — 줄바꿈이 무시되어 코드가 이어붙음 -->
<div class="code-body">
<span class="kw">fn</span> main() {
    println!("hello");
}
</div>

<!-- RIGHT — <pre> 태그로 줄바꿈 보존 -->
<pre class="code-body"><code><span class="kw">fn</span> main() {
    println!("hello");
}</code></pre>

<!-- RIGHT (대안) — CSS white-space: pre 적용 -->
<div class="code-body" style="white-space: pre;">
<span class="kw">fn</span> main() {
    println!("hello");
}
</div>
```

**CSS 필수 규칙:**

```css
@layer custom {
  .code-body, .translation-code {
    white-space: pre;           /* 줄바꿈·공백 보존 (MANDATORY) */
    overflow-x: auto;           /* 긴 줄은 가로 스크롤 */
    font-family: var(--font-mono, 'JetBrains Mono', monospace);
    tab-size: 2;
  }
  /* 번역 블록은 pre-wrap (긴 설명 자동 줄바꿈) */
  .translation-ko {
    white-space: pre-wrap;
    overflow-x: hidden;
  }
}
```

**주의사항:**
- `<pre>` 내부의 첫 줄바꿈은 HTML이 자동 제거하지만, `<div>` 내부는 그렇지 않음
- 구문 강조용 `<span>` 태그는 `<pre>` 안에서 정상 동작
- `<pre>` 사용 시 들여쓰기에 주의: 태그 닫기 직전까지 공백이 그대로 렌더링됨

### 용어집 Tippy 툴팁

모든 기술 용어에 `tippy.umd.min.js`로 툴팁. 호버/탭으로 한국어 정의.
**1%라도 모를 가능성 있으면 무조건 추가.**

### 은유 먼저, 현실 다음

모듈마다 고유 은유. 즉시 코드 연결. 동일 은유 재사용 금지.

---

## 접근성 (a11y)

- ARIA landmarks: `<section role="region" aria-label="모듈 N: 제목">`
- 키보드: Fullpage.js ↑↓ + Tab 순회
- Focus ring: FDE components.css 내장 (2px outline + 2px offset)
- Reduced motion: `@media (prefers-reduced-motion: reduce)` → 애니메이션 비활성화
- Vis-network: 맵 컨테이너에 `aria-label`로 노드/엣지 요약
- ApexCharts: `<table>` fallback을 `sr-only`로 숨김 제공
- 색상 대비: FDE 테마 WCAG AA 보장 (4.5:1)

---

## 색상 규칙 — ABSOLUTE (절대 위반 금지)

**CSS, JS, HTML 어디에서든 hex/rgb 색상을 직접 쓰지 않는다.**

### course.css 규칙

```
WRONG:  background: #1e1e2e;
WRONG:  color: #fff;
WRONG:  color: #e6edf3;
WRONG:  border-color: #333;

RIGHT:  background: var(--color-primary-dark);
RIGHT:  color: var(--color-text);
RIGHT:  color: var(--color-surface);
RIGHT:  border-color: var(--color-border);
```

### JS (components.js, interactions.js) 규칙

```javascript
// WRONG — 다크/라이트 전환 시 깨짐
font: { color: '#e2e8f0' }

// RIGHT — 모드 분기 필수
var isDark = getThemeMode() === 'dark';
font: { color: isDark ? '#e2e8f0' : '#1e293b' }
```

### 허용되는 유일한 예외

1. **Vis-network / ApexCharts 내부**: `isDark` 분기로 라이트/다크 색상을 명시적으로 지정
2. **archMap.groups.color**: 데이터 정의용 hex (액터 고유 색상)
3. **chat bubble**: `msg.color + '12'` (투명도 접미사로 양쪽 모드에서 동작)
4. **var() fallback**: `var(--color-primary-dark, #0f172a)` 형태만 허용

### dark-mode.js 필수 요구사항

1. `document.dispatchEvent(new Event('themeChanged'))` — 토글 시 반드시 발행
2. interactions.js의 `themeChanged` 핸들러가 맵 노드 색상 + 차트 테마를 업데이트

### 빌드 3-4 마감 검증 (MANDATORY)

빌드 완료 후 반드시 다음을 확인:
1. `grep -rn '#[0-9a-fA-F]\{3,8\}' css/course.css` → 결과 0건이어야 함
2. `grep -rn "color: '#" js/components.js | grep -v isDark | grep -v getThemeMode` → 결과 0건이어야 함
3. 브라우저에서 다크→라이트→다크 전환 시 **모든 텍스트가 배경과 대비**되는지 육안 확인

---

## 주의사항 — 흔한 실패 지점

| # | 실패 패턴 | 방지책 |
|---|----------|--------|
| 1 | **하드코딩 색상 (CRITICAL)** | **CSS/HTML에 hex/rgb 직접 사용 절대 금지. var() 필수. 위 "색상 규칙" 참조** |
| 2 | **다크↔라이트 깨짐 (CRITICAL)** | **JS에서 색상 설정 시 반드시 isDark 분기. themeChanged 이벤트 필수** |
| 3 | Tippy 툴팁 클리핑 | `position: fixed` + body에 append |
| 4 | 툴팁 부족 | 공격적으로 추가, 의심되면 무조건 |
| 5 | 텍스트 벽 | 2~3문장 + 시각 요소 없으면 실패 |
| 6 | 은유 재사용 | 모듈당 고유 은유 1개 |
| 7 | 코드 수정 | 원본 코드 절대 수정 금지, 짧은 스니펫 선택 |
| 8 | Fullpage mandatory 스냅 | `scrollOverflow: true` + 내부 자유 스크롤 |
| 9 | 뒷부분 품질 저하 | 순차 작성 + 모듈별 검증 |
| 10 | 시각화 부족 | 모듈당 최소 2개 시각화 필수 |
| 11 | 가로 스크롤바 | `white-space: pre-wrap`, `overflow-x: hidden` |
| 12 | components/ 복사 누락 | 빌드 3-1에서 존재 확인 후 복사 |
| 13 | 액터 색상 불일치 | Vis-network groups.color = Chat actor color |
| 14 | 다크모드 FOUC | `<head>` 인라인 스크립트로 localStorage 체크 |
| 15 | Tippy 로드 순서 | `popper.min.js` → `tippy.umd.min.js` 순서 필수 |
| 16 | JS 소스 경로 혼동 | CSS: `_vendor/fde/`, JS: `_vendor/js/` |

| 17 | **파일 간 인터페이스 불일치 (CRITICAL)** | **아래 "통합 계약" 섹션의 정확한 스키마를 따른다. 에이전트 병렬 빌드 시에도 이 계약이 유일한 진실** |
| 18 | **app.js가 없는 필드 접근** | **data.js 스키마를 먼저 확정하고, app.js는 그 스키마만 참조** |
| 19 | **HTML data-* 속성과 data.js id 불일치** | **HTML의 `data-chart-id`는 data.js의 `charts[].id`와 정확히 일치하거나, suffix 매칭 사용** |
| 20 | **퀴즈 생성 (ABSOLUTE 금지)** | **v2에서 삭제됨. 어떤 형태의 quiz, 적용 테스트도 절대 생성 금지** |
| 21 | **코드 블록 줄바꿈 깨짐 (CRITICAL)** | **`<pre>` 태그 사용 또는 CSS `white-space: pre` 필수. `<div>`에 코드를 넣으면 줄바꿈이 무시되어 한 줄로 이어붙음** |
| 22 | **fullpage.min.css 누락 (CRITICAL)** | **fullpage.js는 전용 CSS 없이 레이아웃이 완전히 깨짐. `_vendor/css/fullpage.min.css`를 `components/css/`에 복사하고 `<head>`에서 FDE CSS보다 먼저 로드** |
| 23 | **licenseKey 누락 (CRITICAL)** | **fullpage.js는 `licenseKey` 없이 작동 거부. GPLv3 오픈소스: `licenseKey: 'gplv3-license'`** |
| 24 | **file:// 프로토콜 앵커 차단** | **`file://` URL은 보안 오리진 제한으로 해시 네비게이션 차단됨. `lockAnchors: true, recordHistory: false` 설정 필수** |
| 25 | **부실 슬라이드 (CRITICAL)** | **`<h3>` + 시각요소 하나만 있고 설명 없는 슬라이드. 모든 시각요소 앞에 "이것은 X" 설명, 뒤에 "이 결과에서 Y" 해석 필수. 모듈당 `<p>` 10개+, HTML 150줄+, tippy 5개+ 미달 시 통과 불가** |
| 26 | **`<section>` 태그 사용 금지** | **fullpage.js 공식 문서는 `<div class="section">` 사용. `<section>` 태그가 아닌 `<div>` 사용 필수. 슬라이드도 `<div class="slide">`** |
| 27 | **Tippy.js 테마 CSS 누락** | **`theme: 'light-border'` 등 커스텀 테마는 별도 CSS import 필요. 기본 테마만 `tippy.umd.min.js`에 내장됨. 커스텀 테마 사용 시 해당 CSS 파일도 복사하거나, 테마 옵션 제거하고 기본 테마 사용** |
| 28 | **Tippy.js allowHTML 필수** | **tooltips에 `<strong>`, `<br>` 등 HTML을 쓰면 `allowHTML: true` 필수. 없으면 태그가 텍스트로 출력됨** |

---

## 통합 계약 — 파일 간 인터페이스 (CRITICAL)

**병렬 에이전트로 빌드할 때 이 계약이 유일한 진실이다.**
모든 파일(data.js, index.html, app.js, components.js, interactions.js, course.css)은
이 계약의 스키마와 명명 규칙을 정확히 따라야 한다.

### data.js 스키마 (정확히 이 구조)

```javascript
const APP_DATA = {
  meta: { project: "string", theme: "string", generatedAt: "string" },

  modules: [
    { id: "m1", title: "string", subtitle: "string", metaphor: "string", skip: false }
  ],

  // 단수형 archMap — 하나의 전역 아키텍처 맵
  archMap: {
    nodes: [
      { id: "node_id", label: "표시명", group: "core",
        file: "src/path.rs", lines: 123, role: "한국어 역할 설명",
        overview: "상세 설명", tags: ["tag1"], extensible: false }
    ],
    edges: [
      { from: "node_a", to: "node_b", weight: 3, label: "관계 설명" }
    ],
    groups: {
      core:     { color: "#60a5fa", label: "핵심" },
      analysis: { color: "#34d399", label: "분석" },
      external: { color: "#fb923c", label: "외부" },
      infra:    { color: "#fbbf24", label: "인프라" }
    }
  },

  // chats[].id 는 HTML의 data-chat-id 와 매칭
  chats: [
    {
      id: "chat-m1-user-journey",    // ← HTML: data-chat-id="chat-m1-user-journey"
      module: "m1",
      title: "대화 제목",
      messages: [
        { actor: "컴포넌트명", color: "#hex", msg: "대사", file: "src/path.rs" }
      ]
    }
  ],

  // charts[].id 는 HTML의 data-chart-id 와 매칭
  charts: [
    {
      id: "chart-m1-code-volume",    // ← HTML: data-chart-id="chart-m1-code-volume"
      module: "m1",
      type: "bar",                   // bar | radar | donut | line
      title: "차트 제목",
      data: {
        categories: ["A", "B", "C"],
        series: [
          { name: "시리즈명", values: [10, 20, 30] }
        ]
      }
    }
  ]
};
```

### index.html 컨테이너 규칙

```html
<!-- 차트: data-chart-id = data.js charts[].id (정확히 일치) -->
<div class="chart-container" data-chart-id="chart-m1-code-volume"></div>

<!-- 채팅: data-chat-id = data.js chats[].id (정확히 일치) -->
<div class="module-chat" data-chat-id="chat-m1-user-journey"></div>

<!-- 아키텍처 맵: id 속성 필수, class="arch-map" -->
<div class="arch-map" id="arch-map-overview"></div>

<!-- 정적 채팅 HTML은 넣지 않는다 — JS가 data.js에서 동적 렌더링 -->
```

### app.js 연결 로직 (정확히 이 패턴)

```javascript
// 차트 연결
document.querySelectorAll('[data-chart-id]').forEach(function(el) {
  var chartDef = APP_DATA.charts.find(function(c) { return c.id === el.getAttribute('data-chart-id'); });
  if (chartDef) renderChart(el.id || (el.id = 'c-' + chartDef.id), chartDef);
});

// 채팅 연결
document.querySelectorAll('[data-chat-id]').forEach(function(el) {
  var chatDef = APP_DATA.chats.find(function(c) { return c.id === el.getAttribute('data-chat-id'); });
  if (chatDef) renderChat(el.id || (el.id = 'ch-' + chatDef.id), chatDef);
});

// 아키텍처 맵 연결
document.querySelectorAll('.arch-map[id]').forEach(function(el) {
  renderArchMap(el.id, APP_DATA.archMap.nodes, APP_DATA.archMap.edges, APP_DATA.archMap.groups);
});
```

### components.js 함수 시그니처

```javascript
function getThemeMode()     → 'dark' | 'light'
function renderArchMap(containerId, nodes[], edges[], groups{})  → vis.Network
function renderChat(containerId, chatDef)   → void   // chatDef = { id, title, messages[] }
function renderChart(containerId, chartDef) → ApexCharts  // chartDef = { type, title, data }
function renderTranslation(containerId)     → void
function registerComponent(type, id)        → void   // 테마 전환 시 재렌더링 대상 등록
function rerenderAllComponents()            → void
```

### interactions.js 필수 exports

```javascript
var FULLPAGE_CALLBACKS = {
  onLeave(origin, dest, dir),
  onSlideLeave(section, origin, dest, dir),
  afterSlideLoad(section, origin, dest, dir),
  afterLoad(origin, dest, dir)
};

function initializeTippy()           → void
function renderAllVisibleElements()  → void
function triggerChatAutoplay(slideEl) → void
function pauseChatsInSlide(slideEl)  → void
```

### course.css 필수 클래스

```
.slide-content        — 슬라이드 내 콘텐츠 래퍼 (max-width: 900px, 세로 중앙)
.module-metaphor      — 은유 배지
.module-chat          — 채팅 시뮬레이션 컨테이너
.chat-bubble          — 채팅 메시지 버블
.chat-actor           — 채팅 액터 이름
.chart-container      — ApexCharts 컨테이너 (min-height: 350px)
.arch-map             — Vis-network 컨테이너 (height: 500px)
.translation-block    — 코드↔한국어 그리드 (2열)
.translation-code     — 좌측 코드 패널
.translation-korean   — 우측 한국어 패널
.callout              — 콜아웃 박스 (--info, --success, --warning)
.data-table           — 데이터 테이블
.theme-toggle         — 다크모드 토글 버튼
```

---

## 레퍼런스 파일

`references/` 디렉토리에 상세 구현 스펙:

- **`references/design-system.md`** — FDE 테마 시스템 연동, CSS 레이어 구조, course.css 작성법
- **`references/interactive-elements.md`** — 4대 시각화 (ApexCharts, Vis-network, Group Chat, Fullpage.js) + 코드 번역 + 용어집 툴팁 구현 패턴
