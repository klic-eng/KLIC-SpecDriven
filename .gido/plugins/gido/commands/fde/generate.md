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
examples:
  - command: /gido:fde:generate --name hospital-reservation
    description: 1세트 생성 (BRIEF.md 또는 BRIEF-A.md 자동 감지)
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

### Step 1: 입력 확인 + BRIEF 자동 감지

1. `--name`이 지정되었는지 확인
2. BRIEF 파일 자동 감지 (우선순위 순):

| 존재하는 파일 | 출력 경로 |
|-------------|----------|
| `BRIEF-A.md` (우선) | `.gido/prototypes/{{name}}/variant-a/` |
| `BRIEF.md` (대안) | `.gido/prototypes/{{name}}/variant-a/` |
| `BRIEF-B.md` (추가 감지) | `.gido/prototypes/{{name}}/variant-b/` |
| `BRIEF-C.md` (추가 감지) | `.gido/prototypes/{{name}}/variant-c/` |

**규칙:** 1세트도 항상 `variant-a/` 디렉토리에 생성한다.

3. BRIEF 파일이 없으면:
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

위 에이전트 지시문의 "출력 구조"와 "코드 원칙"에 따라
프로토타입 파일을 생성해주세요.

[FDE 프레임워크 규칙]
- _vendor/fde/ 프레임워크를 반드시 사용한다
- 프로토타입 고유 CSS는 layout.css, pages.css만 작성한다
- BRIEF에 명시된 팔레트를 _vendor/fde/themes/{{palette-id}}.css로 참조한다
- HTML <head>에 "FDE CSS Framework" 섹션의 고정 블록을 그대로 사용한다
- 경로는 항상 ../../_vendor/ (variant 디렉토리 기준)

생성 순서:
1. mkdir -p {{출력 경로}}/css {{출력 경로}}/js {{출력 경로}}/assets
2. css/layout.css (프로토타입 고유 레이아웃, @layer custom)
3. css/pages.css (페이지별 고유 스타일, @layer custom)
4. js/data.js -> js/components.js -> js/interactions.js -> js/app.js
5. index.html (모든 화면을 섹션으로 포함하는 SPA, FDE 고정 head 블록 적용)
6. assets/favicon.svg

모든 파일 생성 후 파일 목록을 보고해주세요.
```

**Multi-Set**: 감지된 BRIEF 파일 수만큼 반복. 각 호출은 독립적이다 (CSS/JS 공유 안 함).

### Step 3: 생성 후 자동 검증 루프 (필수)

생성 직후 `/gido:fde:verify`를 **최대 3회 루프**로 자동 실행한다.
이 3회 루프는 중복이 아니라, **에이전트 기반 검증 → 즉시 수정 → 재검증**을 위한 의도된 절차다.

목적:
- 1차: BRIEF 누락 / 가이드 위반 / 오프라인 자산 문제 발견
- 2차: 수정 후 재검증
- 3차: 남은 논리/UX 불일치 최종 점검

규칙:
1. 생성 완료 후 즉시 `/gido:fde:verify --name {{name}}` 또는 variant 지정 시 `/gido:fde:verify --name {{name}} --variant {{A|B|C}}`를 실행한다
2. FAIL 또는 WARN이 있으면 가능한 작은 수정은 즉시 고친다
3. 수정 후 다시 `/gido:fde:verify`를 실행한다
4. 이 과정을 **최대 3회** 반복한다
5. 3회 후에도 FAIL이 남으면 사용자에게 남은 위반 목록과 수동 판단이 필요한 지점을 명확히 보고하고 종료한다
6. "생성 완료" 선언은 verify 루프가 끝난 뒤에만 가능하다

권장 루프 진행 문구:

```markdown
검증중입니다 반복 1/3
검증중입니다 반복 2/3
검증중입니다 반복 3/3
```

권장 루프 보고 형식:

```markdown
검증중입니다 반복 1/3
- 결과: PASS/WARN/FAIL
- 수정 사항: ...

검증중입니다 반복 2/3
- 결과: PASS/WARN/FAIL
- 수정 사항: ...

검증중입니다 반복 3/3
- 결과: PASS/WARN/FAIL
- 남은 이슈: ...
```

중간 진행 상황을 사용자에게 짧게 보여줄 때는 반드시 `검증중입니다 반복 N/3` 형식을 우선 사용한다.

### Step 4: 완료 보고

**1세트:**
```
프로토타입 생성 및 검증 완료!

경로: .gido/prototypes/{{name}}/variant-a/
파일: {{생성된 파일 목록}}
검증: /gido:fde:verify 최대 3회 자동 루프 완료

열기:
  /gido:fde:serve {{name}}
  open .gido/prototypes/{{name}}/variant-a/index.html
```

**Multi-Set:**
```
프로토타입 생성 및 검증 완료! ({{n}}세트)

Variant A: .gido/prototypes/{{name}}/variant-a/
  트랙: {{트랙}} | 레이아웃: {{요약}}

Variant B: .gido/prototypes/{{name}}/variant-b/
  트랙: {{트랙}} | 레이아웃: {{요약}}

검증: 각 Variant별 /gido:fde:verify 최대 3회 자동 루프 완료

열기:
  open .gido/prototypes/{{name}}/variant-a/index.html
  open .gido/prototypes/{{name}}/variant-b/index.html
```

**중요:** verify 루프를 건너뛰고 완료를 선언하지 않는다.

---

## 수정 요청 처리

생성 후 사용자가 수정을 요청하면:
1. fde-designer 에이전트를 다시 호출하지 않는다
2. 직접 Read -> Edit 도구로 해당 파일을 수정한다
3. 수정 내용이 크면 (화면 추가, 레이아웃 변경 등) fde-designer를 재호출한다
