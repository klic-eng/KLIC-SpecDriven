# 콘텐츠 철학, 접근성, 색상 규칙, 주의사항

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

## 접근성 (a11y)

- ARIA landmarks: `<section role="region" aria-label="모듈 N: 제목">`
- 키보드: Fullpage.js ↑↓ + Tab 순회
- Focus ring: FDE components.css 내장 (2px outline + 2px offset)
- Reduced motion: `@media (prefers-reduced-motion: reduce)` → 애니메이션 비활성화
- Vis-network: 맵 컨테이너에 `aria-label`로 노드/엣지 요약
- ApexCharts: `<table>` fallback을 `sr-only`로 숨김 제공
- 색상 대비: FDE 테마 WCAG AA 보장 (4.5:1)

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

## 주의사항 — 흔한 실패 지점

| # | 실패 패턴 | 방지책 |
|---|----------|--------|
| 1 | **하드코딩 색상 (CRITICAL)** | **CSS/HTML에 hex/rgb 직접 사용 절대 금지. var() 필수.** |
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
| 17 | **파일 간 인터페이스 불일치 (CRITICAL)** | **integration-contract.md의 정확한 스키마를 따른다.** |
| 18 | **app.js가 없는 필드 접근** | **data.js 스키마를 먼저 확정하고, app.js는 그 스키마만 참조** |
| 19 | **HTML data-* 속성과 data.js id 불일치** | **HTML의 `data-chart-id`는 data.js의 `charts[].id`와 정확히 일치** |
| 20 | **퀴즈 생성 (ABSOLUTE 금지)** | **v2에서 삭제됨. 어떤 형태의 quiz도 절대 생성 금지** |
| 21 | **코드 블록 줄바꿈 깨짐 (CRITICAL)** | **`<pre>` 태그 또는 CSS `white-space: pre` 필수** |
| 22 | **fullpage.min.css 누락 (CRITICAL)** | **`_vendor/css/fullpage.min.css`를 FDE CSS보다 먼저 로드** |
| 23 | **licenseKey 누락 (CRITICAL)** | **`licenseKey: 'gplv3-license'` 필수** |
| 24 | **file:// 프로토콜 앵커 차단** | **`lockAnchors: true, recordHistory: false` 필수** |
| 25 | **부실 슬라이드 (CRITICAL)** | **모든 시각요소 앞뒤 설명 필수. `<p>` 10개+, HTML 150줄+ 미달 시 통과 불가** |
| 26 | **`<section>` 태그 사용 금지** | **`<div class="section">` 사용 필수** |
| 27 | **Tippy.js 테마 CSS 누락** | **커스텀 테마는 별도 CSS 필요. 기본 테마 사용 권장** |
| 28 | **Tippy.js allowHTML 필수** | **HTML 콘텐츠 사용 시 `allowHTML: true` 필수** |
