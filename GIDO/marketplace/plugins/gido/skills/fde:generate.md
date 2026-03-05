---
name: gido:fde:generate
description: FDE 프로토타입 생성 - Design Brief를 기반으로 HTML/CSS/JS 목업 UI 생성
arguments:
  - name: brief
    description: Design Brief 내용 또는 "이전 brainstorm 결과 사용"
    required: false
  - name: --name
    description: 프로토타입 이름 (kebab-case, 예: hospital-reservation)
    required: false
  - name: --offline
    description: "폰트를 로컬 번들 (기본: CDN)"
    required: false
---

# /gido:fde:generate - FDE 프로토타입 생성

Design Brief (brainstorm 결과) 또는 자연어 설명을 기반으로
`.gido/prototypes/<name>/`에 프레젠테이션급 HTML/CSS/JS 프로토타입을 생성합니다.

> **실행 주체**: `fde-designer` 에이전트 (Agent 도구로 호출)
> **출력**: 브라우저에서 바로 열 수 있는 완성된 정적 사이트

---

## 실행 흐름

```
사용자: /gido:fde:generate

    ┌──────────────────────────────────────┐
    │ 1. 입력 확인                          │
    │    - 이전 brainstorm Design Brief?    │
    │    - 자연어 설명?                     │
    │    - --name 지정?                     │
    └──────────┬───────────────────────────┘
               ▼
    ┌──────────────────────────────────────┐
    │ 2. fde-designer 에이전트 호출         │
    │    Agent(subagent_type="fde-designer")│
    │    - Design Brief 전달               │
    │    - 출력 경로 지정                   │
    └──────────┬───────────────────────────┘
               ▼
    ┌──────────────────────────────────────┐
    │ 3. 에이전트가 파일 생성               │
    │    css/ → js/ → index.html → pages   │
    └──────────┬───────────────────────────┘
               ▼
    ┌──────────────────────────────────────┐
    │ 4. 완료 보고                          │
    │    - 생성된 파일 목록                 │
    │    - 열기 명령 안내                   │
    └──────────────────────────────────────┘
```

## 사전 조건

- Design Brief가 있으면 최적 (brainstorm 결과)
- 없으면 자연어 설명으로 에이전트가 자체 판단

## 에이전트 호출 방법

이 스킬은 **fde-designer 에이전트**를 Agent 도구로 호출합니다.

```
Agent(
  subagent_type = "fde-designer",
  description = "FDE 프로토타입 HTML/CSS/JS 생성",
  prompt = """
  아래 Design Brief를 기반으로 프로토타입을 생성하세요.

  출력 경로: .gido/prototypes/{{name}}/

  === Design Brief ===
  {{brief 내용}}
  === End ===

  생성 순서:
  1. .gido/prototypes/{{name}}/ 디렉토리 생성 (Bash: mkdir -p)
  2. css/basic.css → css/main.css → css/sub.css
  3. js/main.js → js/components.js
  4. index.html (대시보드)
  5. 각 엔티티별 _list.html, _form.html, _view.html
  6. 모든 페이지 간 사이드바 링크 연결 확인

  품질 기준:
  - 프레젠테이션급: 고객이 실제 시스템으로 착각할 수 있는 수준
  - 한국어 현실적 목업 데이터 (Lorem ipsum 절대 금지)
  - 모든 인터랙션 동작 (사이드바 토글, 모달, 드롭다운, 탭)
  - CSS 변수로 테마 색상 일괄 적용
  """
)
```

## 생성되는 파일 구조

```
.gido/prototypes/<name>/
├── index.html              # 대시보드 (KPI 카드, 차트, 최근 활동)
├── <entity>_list.html      # 목록 (검색, 필터, 테이블 7-12건)
├── <entity>_form.html      # 등록/수정 폼 (유효성 표시)
├── <entity>_view.html      # 상세 (상태 뱃지, 타임라인)
├── css/
│   ├── basic.css           # 리셋 + CSS변수 + 타이포
│   ├── main.css            # 사이드바 + 헤더 레이아웃
│   └── sub.css             # 컴포넌트 (테이블, 폼, 카드, 모달)
└── js/
    ├── main.js             # 사이드바 토글, 네비게이션
    └── components.js       # 모달, 토스트, 드롭다운, 탭
```

## 화면별 생성 규칙

### 공통 구조 (모든 페이지)

```html
<!DOCTYPE html>
<html lang="ko">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{{화면명}} - {{프로젝트명}}</title>
  <link rel="stylesheet" href="https://cdn.jsdelivr.net/gh/orioncactus/pretendard/dist/web/variable/pretendardvariable.css">
  <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/remixicon@4.6.0/fonts/remixicon.min.css">
  <link rel="stylesheet" href="./css/basic.css">
  <link rel="stylesheet" href="./css/main.css">
  <link rel="stylesheet" href="./css/sub.css">
</head>
<body>
  <div class="layout">
    <nav class="sidebar"><!-- 공통 사이드바 --></nav>
    <div class="main-content">
      <header class="topbar"><!-- 공통 헤더 --></header>
      <main class="page-content">
        <!-- 페이지별 콘텐츠 -->
      </main>
    </div>
  </div>
  <script src="./js/jquery.min.js"></script>
  <script src="./js/main.js"></script>
  <script src="./js/components.js"></script>
</body>
</html>
```

### 사이드바 (공통)

```html
<nav class="sidebar">
  <div class="sidebar-header">
    <span class="sidebar-logo">{{브랜드명}}</span>
    <button class="sidebar-toggle"><i class="ri-menu-fold-line"></i></button>
  </div>
  <ul class="sidebar-menu">
    <li class="active"><a href="index.html"><i class="ri-dashboard-line"></i><span>대시보드</span></a></li>
    <li><a href="{{entity}}_list.html"><i class="ri-list-check"></i><span>{{엔티티명}}</span></a></li>
    <!-- ... -->
  </ul>
  <div class="sidebar-footer">
    <div class="dropdown">
      <button class="dropdown-toggle user-profile">
        <div class="avatar">김</div>
        <span>김담당</span>
      </button>
      <div class="dropdown-menu">
        <a href="#">내 정보</a>
        <a href="#">설정</a>
        <a href="#" class="text-danger">로그아웃</a>
      </div>
    </div>
  </div>
</nav>
```

## 사용 예시

### 기본 사용 (brainstorm 후)

```
사용자: /gido:fde:brainstorm "병원 예약관리 시스템" --platform desktop
  → Design Brief 출력

사용자: /gido:fde:generate --name hospital-reservation
  → fde-designer 에이전트가 HTML/CSS/JS 생성
  → .gido/prototypes/hospital-reservation/
```

### 직접 사용 (brainstorm 생략)

```
사용자: /gido:fde:generate "물류센터 WMS - 입고, 출고, 재고, 피킹"
  → 에이전트가 자체 Design Brief 생성 후 바로 프로토타입 생성
```

## 생성 후 안내

```markdown
프로토타입 생성 완료!

📁 경로: .gido/prototypes/{{name}}/
📄 파일: index.html 외 {{n}}개

열기:
  /gido:fde:serve {{name}}          # 로컬 서버 (자동 브라우저)
  open .gido/prototypes/{{name}}/index.html   # 직접 열기

내보내기:
  /gido:fde:export {{name}}         # ZIP 파일 생성
```

## 다음 단계

1. `/gido:fde:serve` - 브라우저에서 프리뷰
2. `/gido:fde:export` - ZIP으로 내보내기
3. 수정이 필요하면 에이전트에게 직접 요청 ("대시보드 KPI 카드를 4개로 늘려줘")
