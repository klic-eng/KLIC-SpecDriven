# 강좌 빌드 프로세스

## 빌드 순서

### 3-1. components/ 폴더 복사

```
CSS: .gido/prototypes/_vendor/fde/ → courses/<name>/components/css/
CSS: .gido/prototypes/_vendor/css/fullpage.min.css → components/css/ (CRITICAL — 없으면 레이아웃 깨짐!)
JS:  .gido/prototypes/_vendor/js/ → courses/<name>/components/js/ (8개: fullpage, vis-network, apexcharts, popper, tippy, gsap, ScrollTrigger, anime)
dark-mode.js 복사
```

### 3-2. 스캐폴딩

```
index.html (Fullpage.js 구조: <div class="section"> = 모듈, <div class="slide"> = 슬라이드)
app.js (Fullpage 초기화: controlArrows + slidesNavigation)
data.js (APP_DATA 전체 구조)
course.css (@layer custom { } 래퍼 + .slide-content 스타일)
```

### 3-3. 모듈별 순차 작성 (CRITICAL — 가장 중요한 단계)

한 모듈씩 작성하고, 아래 체크리스트를 **모두** 충족해야 다음 모듈로 이동.
하나라도 NO면 보강 후 다음 모듈로 진행.

**구조 체크리스트:**
- [ ] 수평 슬라이드 5장 이상인가?
- [ ] 슬라이드 1장 = 개념 1개, 스크롤 없이 한 화면인가?
- [ ] 코드↔한국어 번역 슬라이드 1장 이상인가?
- [ ] 시각화 슬라이드 (차트/맵/채팅) 2장 이상인가?
- [ ] 테이블 또는 용어 정리 슬라이드 1장 이상인가?

**밀도 체크리스트 (CRITICAL — 부실 슬라이드 방지):**
> 부실 슬라이드의 상세 정의와 슬라이드 유형별 최소 기준은 `curriculum-design.md`를 참조.
- [ ] 모듈 전체 HTML이 150줄 이상인가? (120줄 미만 = 확실히 부실)
- [ ] `<p>` 태그가 10개 이상인가? (8개 미만 = 설명 부족)
- [ ] 용어집 툴팁(data-tippy-content)이 5개 이상인가?
- [ ] 콜아웃 박스가 2개 이상인가? (도입 + 정리 각 1개)
- [ ] 코드 번역 블록의 코드가 8줄 이상인가? (5줄 미만 = 부실)
- [ ] 모든 시각요소(차트/맵/채팅) 앞뒤에 설명 `<p>`가 있는가?
- [ ] 정리 슬라이드에 핵심 정리(3줄+) + 다음 모듈 예고가 있는가?

"부실 슬라이드" = `<h3>` + 시각요소 하나만 있고 설명 없음. 1개라도 있으면 모듈 통과 불가.

### 3-4. 마감

- Fullpage.js 초기화 검증
- 다크모드 토글 (components/dark-mode.js 사용)
- 반응형 (모바일 스택 레이아웃)
- FOUC 방지 인라인 스크립트
- 접근성 — `content-guidelines.md` 접근성 섹션 참조 (ARIA, 키보드, reduced-motion)
