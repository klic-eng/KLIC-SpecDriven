---
name: analyze:learn-lite
description: >
  코드베이스를 단일 HTML 인터랙티브 강좌 파일로 변환.
  외부 의존성 없이 자체 CSS/JS 인라인. 스크롤 기반 5-8개 모듈,
  코드↔한국어 번역, 애니메이션 데이터 흐름, 용어집 툴팁.

  트리거:
  - "강좌 lite로 만들어줘", "단일 파일 강좌"
  - "가볍게 강좌 만들어줘", "빠르게 강좌"
  - analyze:learn에서 Lite 모드 선택 시
context: fork
---

# 코드베이스 → 단일 HTML 강좌 (Lite)

코드베이스를 분석하여 **단일 HTML 파일** 인터랙티브 강좌를 생성한다.
외부 의존성 없이 (Google Fonts 제외) 자체 CSS + JS가 인라인된 완전한 파일.

> 원본: [zarazhangrui/codebase-to-course](https://github.com/zarazhangrui/codebase-to-course)
> GIDO Lite 모드: 빠르고 가벼운 단일 파일 출력

## 첫 실행 안내

대상 코드베이스가 지정되지 않았으면:

> **코드베이스를 단일 HTML 강좌로 만들어드립니다.**
>
> 대상을 지정해주세요:
> - **로컬 폴더** — "이 프로젝트를 강좌로 만들어줘"
> - **GitHub 링크** — "https://github.com/user/repo 강좌로 만들어줘"
> - **현재 프로젝트** — 이미 코드베이스 안에 있다면 "이 코드 강좌로"

GitHub 링크 제공 시 먼저 클론: `git clone <url> /tmp/<repo-name>`.
"이 코드베이스" 등이면 현재 작업 디렉토리 사용.

## 출력

```
.gido/courses/<project-name>-course.html    ← 단일 파일 (완전 자립)
```

## 대상 학습자

**"바이브 코더"** — AI 코딩 도구로 소프트웨어를 만드는 사람.
전통적 CS 교육 없이 동작하는 걸 만들었지만, 내부가 어떻게 돌아가는지는 모름.

**기술 배경 제로 가정.** 모든 CS 개념을 일상 언어로 설명.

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

**앱이 뭘 하는지 직접 파악**한다 — 사용자에게 설명을 요구하지 않는다.

### 2단계: 커리큘럼 설계

5~8개 모듈로 구성. 사용자 경험 → 코드 내부로 줌인하는 구조.

```
M1: 이 앱이 뭘 하는가 (사용자 여정, 외부 시점)
M2: 등장인물 소개 (핵심 컴포넌트, 디렉토리 구조)
M3: 대화 방법 (데이터 흐름, API, 이벤트)
M4: 외부 세계 (DB, 서드파티, 인프라)
M5: 영리한 트릭 (캐싱, 에러 처리, 최적화)
M6: 보안과 권한 (인증, 인가)
M7: 전체 그림 (아키텍처 종합)
M8: 다음 단계 (AI에게 지시하는 법)
```

**스킵 규칙:** M1~M5, M7, M8은 핵심 — 스킵 불가. M6은 해당 없으면 적응.

**커리큘럼 승인 요청 금지 — 바로 빌드.**

### 3단계: 강좌 빌드

단일 HTML 파일로 빌드. 모든 CSS와 JS는 인라인.

**빌드 순서:**

```
3-1. HTML 골격 작성
     <head>: meta, Google Fonts, <style> 인라인
     <nav>: 모듈 네비게이션 링크
     프로그레스 바
     <main>: hero + 모듈 섹션들

3-2. CSS 작성 (CRITICAL)
     다크 테마 기본
     반응형 (모바일 스택)
     코드 블록: white-space: pre 필수
     카드, 테이블, 플로우, 에이전트 그리드 등

3-3. 모듈별 순차 작성 (가장 중요한 단계)
     한 모듈씩 작성하고, 아래 체크리스트를 모두 충족해야 다음으로.
     하나라도 NO면 보강 후 다음 모듈로 진행.

     구조 체크리스트:
     □ 코드↔한국어 번역 블록 1개 이상? (코드 8~15줄, 줄마다 해설)
     □ 데이터 흐름 시각화 1개 이상?
     □ 테이블 또는 카드 1개 이상? (행 5개 이상)
     □ 콜아웃 박스 2개 이상? (도입 + 정리 각 1개)

     밀도 체크리스트 (CRITICAL — 부실 카드 방지):
     □ 모듈 전체 HTML이 120줄 이상? (100줄 미만 = 부실)
     □ <p> 태그가 8개 이상? (설명이 충분해야 함)
     □ 용어집 툴팁 5개 이상? (기술 용어마다 추가)
     □ 모든 시각요소(플로우/테이블) 앞뒤에 설명 <p>가 있는가?
        ("이 다이어그램은 X", "결과에서 Y를 알 수 있습니다")
     □ 코드 번역 블록의 코드가 8줄 이상? (3줄짜리 = 부실)
     □ 정리 부분에 핵심 인사이트 3줄 이상 + 다음 모듈 예고?

     "부실 카드" = <h3> + 시각요소만 있고 설명 텍스트 없음.
     부실 카드가 1개라도 있으면 모듈 통과 불가.

3-4. JS 작성 (인라인 <script>)
     프로그레스 바 스크롤 추적
     네비게이션 활성 링크
     Fade-in 스크롤 애니메이션
     데이터 흐름 스태거 애니메이션

3-5. 마감
     파일 크기 확인 (200KB 이하 목표)
     브라우저 열기 안내
```

### 4단계: 자동 검증 파이프라인 (MANDATORY)

코드 작성 완료 후 **반드시** 아래 2단계 검증을 수행한다. 검증 없이 "완료"라고 말하지 않는다.

#### 4-1. fde:ratio — 논리 정합성 분석

`fde:ratio` 에이전트를 호출하여 검증:

```
검증 항목:
□ 코드 번역 블록의 코드가 실제 파일 내용과 일치하는가?
□ 데이터 흐름 다이어그램의 단계가 실제 코드 경로와 일치하는가?
□ 모듈 간 설명이 상호 모순되지 않는가?
□ 테이블의 수치/정보가 코드베이스 실태와 부합하는가?
□ 모듈 순서가 "외부→내부" 줌인 구조를 따르는가?
```

Agent 호출:
```
Agent(subagent_type="fde:ratio", prompt="
  강좌 HTML 파일을 읽고 논리 정합성을 검증하라:
  - .gido/courses/[name]-course.html
  - 원본 코드베이스: [프로젝트 경로]
  코드 번역 블록이 실제 코드와 일치하는지, 흐름 다이어그램이 정확한지,
  모듈 간 모순이 없는지 파일:줄 단위로 리포트.
")
```

#### 4-2. fde:veritas — 규칙 위반 검증

`fde:veritas` 에이전트를 호출하여 검증:

```
검증 항목:
□ 코드 블록: white-space: pre 또는 <pre> 태그 사용?
□ 콘텐츠 밀도: 모듈당 HTML 120줄+, <p> 8개+, tippy 5개+?
□ 시각요소 앞뒤 설명 존재? (덩그러니 놓지 않았는가?)
□ 코드 번역 블록 코드 8줄 이상?
□ 콜아웃 모듈당 2개 이상?
□ K-LAW_004: AI 생성 콘텐츠 표시 포함?
□ 외부 의존성: Google Fonts 외 CDN 없음?
```

Agent 호출:
```
Agent(subagent_type="fde:veritas", prompt="
  강좌 HTML 파일을 검증하라: .gido/courses/[name]-course.html
  learn-lite 스킬의 밀도 체크리스트·주의사항 #1~#9 전체 기준.
  위반 항목을 CRITICAL/HIGH/MEDIUM으로 분류하여 리포트.
")
```

#### 4-3. 검증 결과 종합

```markdown
| 검증 | 에이전트 | 결과 | 발견 이슈 | 수정 |
|------|---------|------|----------|------|
| 논리 정합성 | fde:ratio | PASS/FAIL | ... | ... |
| 가이드 준수 | fde:veritas | PASS/FAIL | ... | ... |
```

**모든 CRITICAL 이슈가 수정된 후에만 사용자에게 완료 보고.**

### 5단계: 브라우저 리뷰

4단계 검증 통과 후 브라우저에서 열어 리뷰. 피드백 요청.

---

## 시각 요소 도구함

Lite 모드는 외부 라이브러리 없이 순수 HTML/CSS로 시각화한다:

### 1. 코드↔한국어 번역 블록

좌우 나란히 그리드. 좌: 실제 코드 (5~10줄). 우: 줄별 한국어 설명.

```html
<div class="side-by-side">
  <div class="side side-code">
    <div class="side-label">Code</div>
    <pre class="code-body"><code>실제 코드</code></pre>
  </div>
  <div class="side side-ko">
    <div class="side-label">해설</div>
    <div>한국어 설명</div>
  </div>
</div>
```

### 2. 데이터 흐름 다이어그램

CSS flexbox 기반 화살표 연결 노드.

```html
<div class="flow-container">
  <div class="flow">
    <div class="flow-node primary">시작점</div>
    <div class="flow-arrow">&rarr;</div>
    <div class="flow-node info">중간 단계</div>
    <div class="flow-arrow">&rarr;</div>
    <div class="flow-node success">결과</div>
  </div>
</div>
```

색상 클래스: `primary`(파란), `success`(초록), `warn`(노랑), `danger`(빨강), `info`(시안)

### 3. ASCII 아키텍처 다이어그램

```html
<div class="arch-diagram">
<span class="hl">모듈명</span>
 ├── <span class="g">하위1</span>    설명
 ├── <span class="c">하위2</span>    설명
 └── <span class="y">하위3</span>    설명
</div>
```

색상 클래스: `hl`(강조), `g`(초록), `c`(시안), `y`(노랑), `r`(빨강), `p`(보라)

### 4. 에이전트/액터 카드 그리드

```html
<div class="agent-grid">
  <div class="agent-card">
    <div class="agent-emoji">🛡️</div>
    <div class="agent-name">이름</div>
    <div class="agent-role">역할 설명</div>
  </div>
</div>
```

### 5. 용어집 툴팁

```html
<span class="term">기술 용어<span class="tip"><strong>영문명</strong><br>한국어 정의</span></span>
```

호버/탭으로 표시. **1%라도 모를 가능성 있으면 무조건 추가.**

### 6. 콜아웃 박스

```html
<div class="callout">기본 (파란)</div>
<div class="callout warn">주의 (노랑)</div>
<div class="callout success">성공 (초록)</div>
<div class="callout danger">위험 (빨강)</div>
```

### 7. 접기/펼치기 (선택적 상세)

```html
<details>
  <summary>제목</summary>
  <div class="content">상세 내용</div>
</details>
```

---

## 코드 블록 렌더링 — CRITICAL

**모든 코드 블록은 반드시 `<pre>` 태그로 감싸거나 `white-space: pre`를 적용한다.**
`<div>` 안에 코드를 넣으면 줄바꿈이 무시되어 한 줄로 이어 출력된다.

```html
<!-- WRONG — 줄바꿈 무시, 코드가 이어붙음 -->
<div class="code-body">
<span class="kw">fn</span> main() {
    println!("hello");
}
</div>

<!-- RIGHT — <pre> 태그로 줄바꿈 보존 -->
<pre class="code-body"><code><span class="kw">fn</span> main() {
    println!("hello");
}</code></pre>

<!-- RIGHT (대안) — CSS white-space: pre -->
<div class="code-body" style="white-space: pre;">...</div>
```

**CSS 필수 규칙:**

```css
.code-body {
  white-space: pre;           /* 줄바꿈·공백 보존 (MANDATORY) */
  overflow-x: auto;
  font-family: 'JetBrains Mono', monospace;
  tab-size: 2;
}
```

**주의:** `<pre>` 내부의 들여쓰기가 그대로 렌더링되므로, 태그 닫기 직전 공백에 주의.

---

## 구문 강조 클래스

코드 블록 내 `<span>` 클래스로 수동 구문 강조:

| 클래스 | 용도 | 색상 |
|--------|------|------|
| `.kw` | 키워드 (fn, let, if, pub, const) | 보라 |
| `.fn` | 함수/메서드 이름 | 파랑 |
| `.ty` | 타입 이름 (String, Vec, Self) | 시안 |
| `.str` | 문자열 리터럴 | 초록 |
| `.cm` | 주석 | 회색 이탤릭 |
| `.num` | 숫자 리터럴 | 주황 |
| `.mac` | 매크로 | 노랑 |

---

## 콘텐츠 철학

### 보여주기, 말하지 않기

- 텍스트 블록당 **최대 2~3문장**. 4번째 문장 → 시각 요소로 변환
- 모든 카드 **최소 50% 시각적**
- 3+ 항목 → 테이블 또는 카드 그리드
- "A가 B에게" → 데이터 흐름 다이어그램

### 코드↔한국어 번역

좌우 나란히. 좌: 실제 코드 (수정 금지, 5~10줄). 우: 줄별 한국어 설명 ("why" 위주).

### 용어집 공격적 추가

모든 기술 용어에 툴팁. 호버/탭으로 한국어 정의.
**1%라도 모를 가능성 있으면 무조건 추가.**

### 은유 먼저, 현실 다음

모듈마다 고유 은유. 동일 은유 재사용 금지.

---

## 디자인 기준

### 색상 팔레트 (다크 테마 기본)

```css
:root {
  --bg: #0f1117;
  --bg-card: #1a1d27;
  --bg-code: #141620;
  --text: #e2e8f0;
  --text-dim: #8892a8;
  --accent: #6c8cff;
  --green: #4ade80;
  --blue: #60a5fa;
  --yellow: #fbbf24;
  --red: #f87171;
  --cyan: #22d3ee;
  --purple: #a78bfa;
  --orange: #fb923c;
  --border: #2a2e3e;
}
```

### 타이포그래피

- 본문: `Noto Sans KR` (300/400/500/700/900)
- 코드: `JetBrains Mono` (400/500/700)
- Google Fonts만 외부 의존성으로 허용

### 반응형

- 데스크톱: `max-width: 960px` 중앙 정렬
- 모바일 (< 700px): side-by-side → 1열 스택, 에이전트 그리드 2열

### 접근성

- `prefers-reduced-motion: reduce` → 애니메이션 비활성화
- 키보드 네비게이션: nav 링크 + details + 스크롤
- 색상 대비 4.5:1 이상

---

## 주의사항 — 흔한 실패 지점

| # | 실패 패턴 | 방지책 |
|---|----------|--------|
| 1 | **코드 블록 줄바꿈 깨짐** | **`<pre>` 또는 `white-space: pre` 필수** |
| 2 | 텍스트 벽 | 2~3문장 + 시각 요소 없으면 실패 |
| 3 | 툴팁 부족 | 공격적으로 추가, 의심되면 무조건 |
| 4 | 은유 재사용 | 모듈당 고유 은유 1개 |
| 5 | 코드 수정 | 원본 코드 절대 수정 금지, 짧은 스니펫 선택 |
| 6 | 뒷부분 품질 저하 | 순차 작성 + 모듈별 체크리스트 |
| 7 | 파일 크기 폭발 | 200KB 이하 목표, 불필요한 반복 제거 |
| 8 | 가로 스크롤바 | `overflow-x: auto` (코드), `hidden` (번역) |
| 9 | **퀴즈 생성 (ABSOLUTE 금지)** | **어떤 형태의 quiz, 적용 테스트도 절대 생성 금지** |

---

## K-LAW 준수

생성된 강좌 푸터에 AI 기반 생성 표시 포함 (K-LAW_004):

```html
<footer>
  <p style="font-size:0.75rem;">이 강좌는 AI 기반으로 생성되었습니다 (K-LAW_004 준수)</p>
</footer>
```
