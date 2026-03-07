---
name: gido:fde:generate
description: FDE 프로토타입 생성 - Design Brief를 기반으로 HTML/CSS/JS 목업 UI 생성
category: fde
arguments:
  - name: brief
    description: "Design Brief 내용 또는 '이전 brainstorm 결과 사용'"
    required: false
    type: string
options:
  - name: --name
    description: "프로토타입 이름 (kebab-case, 예: hospital-reservation)"
    required: false
    type: string
  - name: --variant
    description: "특정 Variant만 생성 (A, B, C). Multi-Set brainstorm 후 사용"
    required: false
    type: string
  - name: --all
    description: "모든 Variant를 순차 생성 (Multi-Set brainstorm 후 사용)"
    required: false
    type: boolean
  - name: --offline
    description: "폰트를 로컬 번들 (기본: CDN)"
    required: false
    type: boolean
examples:
  - command: /gido:fde:generate --name hospital-reservation
    description: 1세트 생성 (BRIEF.md 사용)
  - command: /gido:fde:generate --name hospital-reservation --variant A
    description: Variant A만 생성 (BRIEF-A.md 사용)
  - command: /gido:fde:generate --name hospital-reservation --all
    description: 모든 Variant 순차 생성
related:
  - gido:fde:brainstorm
  - gido:fde:serve
  - gido:fde:export
workflows:
  - name: "FDE Creation Workflow"
    steps:
      - gido:fde:brainstorm
      - gido:fde:generate
      - gido:fde:serve
      - gido:fde:export
---

# /gido:fde:generate - FDE 프로토타입 생성

Design Brief를 기반으로 `.gido/prototypes/<name>/`에 HTML/CSS/JS 프로토타입을 생성합니다.

---

## 실행 절차 (반드시 이 순서를 따른다)

### Step 1: 입력 확인 + 생성 대상 결정

1. `--name`이 지정되었는지 확인
2. 생성 대상 결정:

| 옵션 | BRIEF 파일 | 출력 경로 |
|------|-----------|----------|
| (없음) | `BRIEF.md` | `.gido/prototypes/{{name}}/` |
| `--variant A` | `BRIEF-A.md` | `.gido/prototypes/{{name}}/variant-a/` |
| `--variant B` | `BRIEF-B.md` | `.gido/prototypes/{{name}}/variant-b/` |
| `--variant C` | `BRIEF-C.md` | `.gido/prototypes/{{name}}/variant-c/` |
| `--all` | `BRIEF-A.md`, `BRIEF-B.md`, (`BRIEF-C.md`) | 각 variant 디렉토리 |

3. 해당 BRIEF 파일이 없으면:
   - brief 인자가 있으면 인라인 설명 사용
   - 없으면 `/gido:fde:brainstorm`을 먼저 실행하라고 안내하고 중단

### Step 2: fde-designer 에이전트 호출

1. Read 도구로 `.claude/agents/gido/fde-designer.md` 파일을 읽는다
2. Read 도구로 해당 BRIEF 파일을 읽는다
3. Agent 도구를 호출한다. **variant당 1회 호출**한다:

```
[에이전트 지시문]
{fde-designer.md 파일 전체 내용}

[Design Brief]
{BRIEF 파일 내용}

[작업 요청]
출력 경로: {{위 표의 출력 경로}}
오프라인 모드: {{--offline | false}}

위 에이전트 지시문의 "출력 구조"와 "코드 원칙"에 따라
프로토타입 파일을 생성해주세요.

BRIEF에 명시된 레이아웃 구조, 컬러 팔레트, 내비게이션 패턴을
tokens.css와 layout.css에 정확히 반영해야 합니다.

생성 순서:
1. mkdir -p {{출력 경로}}/css {{출력 경로}}/js {{출력 경로}}/assets
2. css/reset.css -> css/tokens.css -> css/layout.css -> css/components.css -> css/pages.css -> css/responsive.css
3. js/data.js -> js/components.js -> js/interactions.js -> js/app.js
4. index.html (모든 화면을 섹션으로 포함하는 SPA)
5. assets/favicon.svg

모든 파일 생성 후 파일 목록을 보고해주세요.
```

**--all 모드**: 위 호출을 variant 수만큼 반복. 각 호출은 독립적이다 (CSS/JS 공유 안 함).

### Step 3: 완료 보고

**1세트:**
```
프로토타입 생성 완료!

경로: .gido/prototypes/{{name}}/
파일: {{생성된 파일 목록}}

열기:
  /gido:fde:serve {{name}}
  open .gido/prototypes/{{name}}/index.html
```

**Multi-Set (--variant 또는 --all):**
```
프로토타입 생성 완료! (Variant {{A|B|C|전체}})

Variant A: .gido/prototypes/{{name}}/variant-a/
  트랙: {{트랙}} | 레이아웃: {{요약}}

Variant B: .gido/prototypes/{{name}}/variant-b/
  트랙: {{트랙}} | 레이아웃: {{요약}}

열기:
  /gido:fde:serve {{name}} --variant A
  open .gido/prototypes/{{name}}/variant-a/index.html
```

---

## 수정 요청 처리

생성 후 사용자가 수정을 요청하면:
1. fde-designer 에이전트를 다시 호출하지 않는다
2. 직접 Read -> Edit 도구로 해당 파일을 수정한다
3. 수정 내용이 크면 (화면 추가, 레이아웃 변경 등) fde-designer를 재호출한다
