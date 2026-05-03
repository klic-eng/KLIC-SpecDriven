# 커리큘럼 설계 상세

## 모듈 구조 (8~12개)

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

## 스킵 vs 적응 규칙

- M1~M5, M8, M11, M12: 핵심 모듈 — 스킵 불가 (최소 8개 보장)
- M6, M7, M9, M10: 해당 영역이 없으면 **적응** (예: M6 → "이 프로젝트에 인증이 없는 이유 — 언제 추가해야 하는가")
- 적응해도 의미가 없으면 스킵 가능하나, 최소 8개 미만 금지

## 슬라이드 구조 (MANDATORY)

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
```

**핵심 원칙: 슬라이드 1장 = 개념 1개.** 스크롤 없이 한 화면에 보여야 한다.

## 부실 슬라이드 정의 및 방지

슬라이드 하나에 `<h3>` + 시각요소 1개만 있고 설명이 없으면 **부실 슬라이드**다.

| 슬라이드 유형 | 필수 요소 | 최소 분량 | 금지 |
|-------------|----------|----------|------|
| 도입 | 은유 + 설명 + 툴팁 | `<p>` 3개 이상 (각 2~3문장), 툴팁 5개 이상, 콜아웃 1개 | h2 + 한 줄 설명만 |
| 시각화 | Chat / Map / Chart + 설명 | 시각요소 1개 + 전후 설명 `<p>` 2개 이상 | 시각요소만 덩그러니 |
| 코드 번역 | 코드↔한국어 블록 + 콜아웃 | 코드 **8~15줄**, 한국어 해설 **줄마다 설명**, 툴팁 3개 이상, 콜아웃 1개 | 코드 3줄 + 한 줄 설명 |
| 테이블/데이터 | 테이블 + 설명 + 콜아웃 | 행 **5개 이상**, 전후 설명 `<p>` 2개, 콜아웃 1개 | 테이블만 |
| 정리 | 콜아웃 + 핵심 정리 + 다음 예고 | 핵심 인사이트 3~5줄, 다음 모듈 예고 1~2문장 | "다음에서 봅니다" 한 줄 |

## 슬라이드별 최소 HTML 줄 수

- 도입 슬라이드: **30줄 이상**
- 시각화 슬라이드: **20줄 이상** (시각요소 제외한 설명 부분만)
- 코드 번역 슬라이드: **40줄 이상** (코드 + 해설 + 콜아웃)
- 테이블 슬라이드: **25줄 이상**
- 정리 슬라이드: **15줄 이상**

## 모듈별 부실 판정 체크리스트

```
□ 모듈 전체 HTML이 120줄 미만인가? → 부실. 150줄 이상 목표
□ <p> 태그가 8개 미만인가? → 부실. 모듈당 최소 10개
□ data-tippy-content가 5개 미만인가? → 부실. 기술 용어마다 추가
□ 코드 번역 블록의 코드가 5줄 미만인가? → 부실. 8~15줄
□ 콜아웃이 2개 미만인가? → 부실. 도입+정리에 최소 각 1개
□ 시각요소 앞뒤에 설명 <p>가 없는가? → 부실. "이 차트는 X를 보여줍니다" 필수
□ 정리 슬라이드가 콜아웃 1개로만 끝나는가? → 부실. 핵심 정리 + 다음 예고 필요
```

## 콘텐츠 밀도 기준 (전체)

- 모듈당 **최소 5장 슬라이드** — 3장 이하면 부실, 빌드 중단하고 보강
- 모듈당 **최소 150줄 HTML** — 120줄 미만이면 부실
- 모듈당 **최소 10개 `<p>` 태그** — 설명이 충분해야 함
- 코드↔번역 블록은 **모든 모듈에 최소 1장** — 코드 없는 모듈은 실패
- 코드 번역의 코드 부분은 **8~15줄** — 5줄 미만이면 부실
- 테이블(2열 이상)은 **전체에서 최소 8장** — 데이터를 시각적으로 정리
- 용어집 툴팁은 **모듈당 최소 5개** — 기술 용어마다 첫 등장 시 반드시 추가
- 콜아웃 박스는 **모듈당 최소 2개** — 도입 + 정리에 각 1개 이상
- **시각요소 앞뒤 설명 필수** — 차트/맵/채팅 앞에 "이것은 X입니다", 뒤에 "이 결과에서 Y를 알 수 있습니다"

## "시각요소만 덩그러니" 패턴 금지 (CRITICAL)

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
       간격이 클수록 개선이 필요한 영역입니다.</p>
    <div class="callout callout--info">
      <strong>실무 팁:</strong> <code>gido check quality src/</code>를 실행하면
      이 5가지 점수가 자동 계산됩니다.
    </div>
  </div>
</div>
```

## `<head>` CSS 로드 순서 (CRITICAL)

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

## HTML 구조

```html
<!-- 모듈 = div.section (CRITICAL: <section> 태그 아닌 <div> 사용!) -->
<div class="section" data-anchor="m1">
  <!-- 슬라이드 1: 도입 -->
  <div class="slide" data-anchor="intro">
    <div class="slide-content">
      <h2>이 앱이 뭘 하는가</h2>
      <div class="module-metaphor">은유: 국회 법안 심사</div>
      <p>설명 2~3문장... <span data-tippy-content="...">용어</span></p>
    </div>
  </div>
  <!-- 슬라이드 2~5 ... -->
</div><!-- /section -->
```

## Fullpage.js 설정

```javascript
new fullpage('#fullpage', {
  licenseKey: 'gplv3-license',
  autoScrolling: true,
  navigation: true,
  navigationPosition: 'right',
  controlArrows: true,
  slidesNavigation: true,
  slidesNavPosition: 'bottom',
  loopHorizontal: false,
  lockAnchors: true,
  recordHistory: false,
  scrollOverflow: true,
  fitToSection: false,
  css3: true
});
```

## 슬라이드 콘텐츠 CSS

```css
@layer custom {
  .slide-content {
    max-width: 900px;
    margin: 0 auto;
    padding: var(--space-12) var(--space-6);
    display: flex;
    flex-direction: column;
    justify-content: center;
    min-height: 80vh;
  }
}
```

**커리큘럼 승인 요청 금지 — 바로 빌드.**
