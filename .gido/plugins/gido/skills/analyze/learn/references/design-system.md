# Design System Reference — FDE 연동

v2는 FDE 디자인 시스템을 사용한다. 자체 CSS 변수를 정의하지 않고,
`components/css/` 에 복사된 FDE 코어 CSS를 그대로 사용한다.

## ABSOLUTE 규칙: 하드코딩 색상 금지

**course.css, index.html, JS 파일 어디에서든 `#hex` 또는 `rgb()` 색상을 직접 쓰지 않는다.**
반드시 `var(--color-*)` FDE 시맨틱 변수를 사용한다.

유일한 예외:
- JS에서 `isDark ? '#밝은색' : '#어두운색'` 분기로 양쪽 모드를 명시적으로 처리하는 경우
- `var(--color-xxx, #fallback)` 형태의 CSS 폴백값
- APP_DATA의 액터 색상 정의 (데이터, UI 아님)

**위반 시 다크↔라이트 전환에서 흰 배경에 흰 글씨, 검은 배경에 검은 글씨 등 치명적 가독성 문제 발생.**

## CSS 레이어 구조

FDE는 `@layer`로 캐스케이드를 제어한다. 강좌 전용 스타일은 `custom` 레이어에 위치:

```
@layer reset       ← reset.css
@layer tokens      ← tokens.css (spacing, shadows, z-index)
@layer typography  ← typography.css (h1-h6, body, code)
@layer utilities   ← utilities.css (flex, gap, padding, display)
@layer components  ← components.css (btn, card, badge, nav, modal 등 120+)
@layer animations  ← animations.css (18 @keyframes + stagger)
@layer theme       ← themes/<selected>.css (35 시맨틱 컬러 변수)
@layer custom      ← course.css (강좌 전용 오버라이드)
```

## course.css 작성법

```css
@layer custom {
  /* 강좌 전용 스타일만 여기에 */
  .module-chat { /* Group Chat 레이아웃 */ }
  .arch-map-container { /* Vis-network 컨테이너 */ }
  .chart-container { /* ApexCharts 래퍼 */ }
  .translation-block { /* 코드↔한국어 그리드 */ }
}
```

**규칙:**
- `@layer custom { }` 래퍼 필수
- FDE 컴포넌트 클래스 (`.btn`, `.card`, `.badge` 등)를 그대로 활용
- 새 클래스는 강좌 전용 요소에만 추가
- v1 CSS 변수 (`--color-bg`, `--color-accent` 등) 사용 금지

## FDE 시맨틱 변수 (35개)

테마 파일에 정의된 주요 변수:

```css
/* 배경 */
--color-background       /* 메인 배경 */
--color-surface          /* 카드/패널 배경 */
--color-surface-hover    /* 호버 시 배경 */

/* 텍스트 */
--color-text             /* 기본 텍스트 */
--color-text-secondary   /* 보조 텍스트 */
--color-text-muted       /* 비활성 텍스트 */

/* 액센트 */
--color-primary          /* 주 액센트 */
--color-primary-hover    /* 호버 */
--color-primary-light    /* 연한 배경 */

/* 시맨틱 */
--color-success, --color-success-light
--color-warning, --color-warning-light
--color-error, --color-error-light
--color-info, --color-info-light

/* 보더 */
--color-border           /* 기본 보더 */
--color-border-light     /* 연한 보더 */
```

다크 모드: `[data-theme="dark"]` 셀렉터로 35개 변수 일괄 오버라이드.

## 액터 색상

코드베이스의 주요 컴포넌트(액터)에 고유 색상을 배정한다.
이 색상은 Vis-network 노드 + Group Chat 버블에 공유된다.

```javascript
// data.js의 archMap.groups에서 정의
groups: {
  core:     { color: "#60a5fa", label: "코어" },
  infra:    { color: "#fbbf24", label: "인프라" },
  external: { color: "#fb923c", label: "외부" },
  test:     { color: "#34d399", label: "테스트" }
}
```

그룹 색상 규칙:
- FDE 테마의 `--color-primary`와 시각적으로 구별
- 서로 간 명도/색상 차이가 뚜렷해야 함
- 다크 모드에서도 가독성 유지 (밝은 계열 선택)

## 다크 모드

`components/dark-mode.js`를 사용한다. `app.js`에서 별도 구현하지 않는다.

FOUC 방지를 위해 `<head>`에 인라인 스크립트:

```html
<script>
  (function(){
    var t = localStorage.getItem('theme');
    if (t === 'dark') document.documentElement.setAttribute('data-theme', 'dark');
  })();
</script>
```

## 코드 블록

FDE의 코드 블록 스타일을 따르되, 추가 규칙:

```css
@layer custom {
  pre, code {
    white-space: pre-wrap;
    word-break: break-word;
    overflow-x: hidden;
  }
}
```

가로 스크롤바 절대 금지. 코드 스니펫은 5~10줄로 자연스럽게 짧은 것을 선택.

## 반응형

FDE `tokens.css`의 브레이크포인트를 따른다:
- `768px` 이하: 코드↔한국어 번역 블록 세로 스택, Vis-network 축소
- `480px` 이하: 여백 축소, 차트 단순화

## Fullpage.js와의 통합

```css
@layer custom {
  .fp-section {
    /* FDE module padding과 조화 */
    padding: var(--space-16) var(--space-6);
  }
  .fp-auto-height {
    /* 긴 모듈은 내부 스크롤 허용 */
    min-height: auto;
  }
}
```

Fullpage.js 설정:
```javascript
new fullpage('#fullpage', {
  autoScrolling: true,
  scrollOverflow: true,      // 긴 모듈 내부 스크롤
  navigation: true,           // 사이드 도트
  navigationPosition: 'right',
  scrollingSpeed: 700,
  fitToSection: false,        // mandatory 스냅 금지
  css3: true                  // GPU 가속
});
```
