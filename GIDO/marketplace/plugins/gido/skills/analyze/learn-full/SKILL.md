---
name: gido:analyze:learn-full
description: 코드베이스를 인터랙티브 HTML 강좌 폴더로 변환 (Full 모드)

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

## 프로세스 (5단계 요약)

### 1단계: 코드베이스 분석

HTML 작성 전, 코드베이스를 깊이 이해한다.
주요 "배우"(컴포넌트, 서비스, 모듈), 핵심 사용자 여정, API/데이터 흐름, 기술 스택을 추출한다.
**앱이 뭘 하는지 직접 파악**한다 — 사용자에게 설명을 요구하지 않는다.

### 2단계: 커리큘럼 설계 — **Read: `references/curriculum-design.md`**

8~12개 모듈로 구성. M1~M12 표준 구조에서 시작, 스킵/적응 규칙 적용.
**커리큘럼 승인 요청 금지 — 바로 빌드.**

### 3단계: 강좌 빌드 — **Read: `references/build-process.md`, `references/curriculum-design.md`, `references/content-guidelines.md`, `references/integration-contract.md`**

components/ 복사 → 스캐폴딩 → 모듈별 순차 작성 → 마감.
각 모듈은 구조/밀도 체크리스트를 모두 통과해야 다음으로 이동.

### 4단계: 자동 검증 (MANDATORY) — **Read: `references/verification-pipeline.md`**

fde:ratio 논리 정합성 → fde:veritas 가이드 준수 → Context7 라이브러리 대조 (3회) → 결과 종합.
검증 없이 "완료" 금지.

### 5단계: 브라우저 리뷰

4단계 검증 통과 후 브라우저에서 열어 리뷰. 내용·디자인·인터랙티브 요소 피드백 요청.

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

## 하드 제약 (ABSOLUTE/CRITICAL)

- **색상**: CSS/JS/HTML에 hex/rgb 직접 사용 절대 금지. `var()` 필수. JS는 `isDark` 분기 필수
- **코드 블록**: `<pre>` 태그 또는 `white-space: pre` 필수. `<div>`에 코드 넣으면 줄바꿈 깨짐
- **Fullpage.js**: `<div class="section">` 사용 (not `<section>`), `licenseKey: 'gplv3-license'` 필수
- **Fullpage CSS**: `fullpage.min.css`를 FDE CSS보다 먼저 로드
- **퀴즈**: v2에서 삭제됨. 어떤 형태의 quiz도 절대 생성 금지
- **부실 슬라이드**: `<h3>` + 시각요소만 있고 설명 없는 슬라이드는 즉시 보강
- **Tippy**: `popper.min.js` → `tippy.umd.min.js` 로드 순서 필수, HTML 툴팁은 `allowHTML: true`
- **file:// 안전**: `lockAnchors: true, recordHistory: false` 필수
- **원본 코드 수정 금지**: 실제 코드에서 짧은 스니펫만 선택

---

## References

상세 구현 스펙 — 각 단계에서 **반드시** 해당 파일을 읽는다:

- **`references/curriculum-design.md`** — M1~M12 모듈 구조, 스킵/적응 규칙, 슬라이드 구조, 부실 슬라이드 정의, 밀도 기준, HTML 구조 템플릿, CSS 로드 순서, Fullpage.js 설정
- **`references/build-process.md`** — 빌드 순서 (3-1~3-4), components/ 복사, 스캐폴딩, 모듈별 순차 작성 체크리스트, 마감 검증
- **`references/verification-pipeline.md`** — 4단계 검증 (fde:ratio 논리 정합성, fde:veritas 가이드 준수, Context7 라이브러리 대조 3회, 결과 종합 테이블)
- **`references/content-guidelines.md`** — 콘텐츠 철학, 코드 블록 렌더링, 용어집 툴팁, 은유 원칙, 접근성, 색상 규칙 (ABSOLUTE), 주의사항 28개
- **`references/integration-contract.md`** — 4대 시각화 요소 (ApexCharts, Vis-network, Group Chat, Fullpage.js), APP_DATA 스키마, 파일 간 인터페이스 계약, 함수 시그니처, CSS 클래스 목록
