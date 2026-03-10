# FDE CSS Framework Logic Review - 4차

> Analyst: Ratio (논리)
> Date: 2026-03-06
> Scope: design.md (Rev.3) vs impl.md (Rev.3)

## Review Notes

### 1. @layer 순서
- Design: `reset, tokens, typography, utilities, components, animations, theme, custom` (8개)
- Impl Task 1: `@layer reset, tokens, typography, utilities, components, animations, theme, custom;` → 일치

### 2. vendor-overrides unlayered
- Design §2.1: intentionally unlayered
- Impl Task 8 Step 1: `CRITICAL: NO @layer wrapper` + 검증 스크립트에서 `@layer=0` 기대 → 일치

### 3. Task 5/6 split
- Design D16: "Task 5 leaves @layer open, Task 6 closes it"
- Impl Task 5: `@layer components {` 열되 닫는 `}` 없음
- Impl Task 6: `} /* Close @layer components */` → 일치
- Impl Task 6 Prerequisite: "Verify `@layer components {` is open (no closing `}`)" → 명시적

### 4. Batch 의존성
- Batch 1 → Batch 2,3,4,6 (all depend on reset/@layer declaration)
- Batch 4 → Batch 5 (components pt2 appends to open @layer)
- Batch 2-6 all → Batch 7 (test page needs all CSS)
- Batch 7+8 → Batch 9 (verification last)
- 순환 없음, 선행 Batch 명시적

### 5. REQUIRED_VARS 재정의
- Task 17 Step 6: REQUIRED_VARS 정의 + 35개 변수 검증
- Task 17 Step 7: 별도 블록에서 REQUIRED_VARS 재정의 후 사용
  → 설계 문서에 이 패턴 없음. Impl-only 결정.
  → NOTE 주석: "# NOTE: REQUIRED_VARS must be redefined here (may be a separate shell session from Step 6)"
  → 합리적이고 구현 가능

### 6. Task 12 escape hatch (vendor 스타일 탈출구)
- Design §2.1 탈출구: "layout.css에서 CSS 변수를 재정의" → 1순위
  "정말 불가피한 경우에만 pages.css에서 해당 선택자에 `!important` 사용 허용"
- Impl Task 12 §Vendor 스타일 조정이 필요한 경우:
  "1순위: layout.css에서 CSS 변수를 재정의 (`--tabulator-row-height: 40px;` 등)"
  "정말 불가피한 경우에만 pages.css에서 해당 vendor 선택자에 `!important` 사용 허용"
  → 일치

### 7. 9 palettes × 2 themes, 35 variables
- Design §2.3: 35개 변수 × light/dark
- Impl Task 9: `35 variables` per block, `[data-theme="dark"]` 포함 → 일치
- Task 17 Step 6 REQUIRED_VARS 문자열 수동 카운트:
  primary, primary-hover, primary-light, primary-dark, secondary, accent (6)
  surface, surface-elevated, surface-sunken, background (4)
  text, text-secondary, text-muted, text-inverse (4)
  border, border-strong, divider (3)
  success, warning, error, info, success-bg, warning-bg, error-bg, info-bg (8)
  link, link-hover, focus-ring, placeholder, disabled, disabled-bg (6)
  overlay, skeleton, tooltip-bg, tooltip-text (4)
  합계: 6+4+4+3+8+6+4 = **35개** → 일치

### 8. 파일 경로 일관성
- Design §2.2: `.gido/prototypes/_vendor/fde/`
- Impl Task 1-11: 동일 경로 사용
- Impl Task 12 HTML head block: `../../_vendor/fde/` (프로토타입 기준 상대 경로) → 일치
- test.html (Task 11): `reset.css` (직접 상대 경로, `_vendor/fde/` 내부 위치이므로) → 설계 §10 주석과 일치
  Design §10: `../../_vendor/fde/reset.css` (프로토타입에서의 경로)
  Impl Task 11 NOTE: "test.html is a framework-internal verification tool... paths differ" → 명시적으로 설명됨

### 9. BRIEF 자동감지 로직
- Design §9.2:
  1. BRIEF-A.md 있으면 → Multi-Set
  2. BRIEF.md만 있으면 → 1세트
  3. 둘 다 없으면 → 대화형
- Impl Task 13 Step 2:
  ```
  1. BRIEF-A.md 존재 → Multi-Set
  2. BRIEF.md만 존재 → 1세트
  3. 둘 다 없으면 → 대화형
  ```
  → 일치

### 10. File count (Task 17 Step 1)
- Expected: 18 files (7 CSS + 1 JS + 9 themes + 1 test.html)
  실제 분석:
  - 7 CSS: reset, tokens, typography, utilities, components, animations, vendor-overrides = 7
  - 1 JS: dark-mode.js = 1
  - 9 themes: *.css in themes/ = 9
  - 1 HTML: test.html = 1
  총합 = 18 → 정확

### 11. animations.css @keyframes 위치
- Impl Task 7: "@keyframes declarations go OUTSIDE @layer (keyframes are global)"
- Design §6: keyframes 목록만 있고, layer 배치에 대한 명시 없음
  → Impl이 CSS 사양상 올바른 결정을 독자적으로 명시
  → CSS 사양: @keyframes는 @layer 안에 넣어도 해당 layer scope를 갖게 됨
  → 그러나 keyframes를 @layer 밖에 두면 어느 layer에서도 참조 가능 → Impl 선택이 더 안전
  → MEDIUM 수준의 설계-구현 불일치 (설계 문서에 명시 없음)

### 12. animations.css @layer 레이어명
- Design layer 선언: `animations` (8번째)
- Impl Task 7: `.animate-* classes go inside @layer animations` → 일치

### 13. dark-mode.js STORAGE_KEY
- Design §8: `localStorage에 'fde-theme' 키로 사용자 선택 저장`
- Impl Task 10: `var STORAGE_KEY = 'fde-theme';` → 일치

### 14. FOUC 인라인 스크립트 위치
- Design §10 (HTML Template): `<script>` 가 CSS link들 이후, `</head>` 바로 전
- Impl Task 10: "이 스크립트는 dark-mode.js와 별도로, 각 프로토타입의 index.html <head> 끝에 삽입"
- Impl Task 11 test.html head: FOUC script 포함, 순서 correct
  → 일치

### 15. Tom Select 충돌 방지
- Design §11: `.ts-wrapper .dropdown`으로 구체적 선택자 사용
- Impl Task 8: `/* 4. Tom Select - use .ts-wrapper prefix to avoid .dropdown conflict with FDE */`
  → 일치

### 16. ApexCharts !important
- Design §7 Vendor Overrides:
  ```css
  .apexcharts-tooltip { background: var(...) !important; color: var(...) !important; }
  ```
  (design doc에 !important가 있음)
- Impl Task 8:
  ```css
  .apexcharts-tooltip { background: var(--color-surface-elevated) !important; color: var(--color-text) !important; }
  ```
  → 일치

### 17. Batch 3에서 Task 7과 Task 8의 선행 조건
- Batch 3: `선행 Batch 1`, Tasks: 4, 7, 8
- Task 7 (animations): @keyframes는 @layer 독립이므로 reset.css @layer 선언 불필요?
  → 실제로 `.animate-*` 클래스가 `@layer animations`에 들어가므로, @layer 이름이 reset.css의 순서 선언에 등록되어야 함
  → Batch 1 의존성이 맞음
- Task 8 (vendor-overrides): unlayered이므로 @layer 선언과 무관
  → Batch 1 의존성이 실제로는 불필요하지만, 오류는 아님 (conservative하게 의존성 설정)

### 잠재적 이슈 추가 검토

#### I1. Task 17 Step 2 파일 수 계산 범위
```bash
cat .gido/prototypes/_vendor/fde/*.css .gido/prototypes/_vendor/fde/themes/*.css | wc -l
```
test.html은 제외됨. 예상값 ~3200이 CSS만의 줄 수. 일관성 있음.

#### I2. Step 1 find 명령어와 test.html
```bash
find .gido/prototypes/_vendor/fde/ -type f | wc -l
```
Expected: 18. test.html 포함 계산 확인: 7+1+9+1=18. 정확.

#### I3. Task 6 Batch 5의 선행이 Batch 4만
- Batch 5: 선행 Batch 4
- Batch 4: 선행 Batch 1
- Task 6이 Task 5에 append하므로 Batch 4 완료 후에만 시작 → 맞음

#### I4. Task 17 Step 5 grep regex
```bash
grep -oP '@layer [\w-]+' "$f" | head -1
```
- `vendor-overrides` 같은 하이픈 포함 이름은 이 grep 대상이 아님 (vendor-overrides는 별도 분기)
- reset.css: `@layer reset, tokens, ...` 선언이 있으므로 head -1이 `@layer reset`을 잡음
  → 실제로는 `@layer reset, tokens, typography...` 전체 선언 줄에서 첫 번째 `@layer [\w-]+`를 잡으면 `@layer reset`만 출력
  → 검증 목적상 "어떤 @layer가 있는가" 확인이므로 충분
