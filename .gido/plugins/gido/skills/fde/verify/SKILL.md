---
name: gido:fde:verify
description: FDE 프로토타입 BRIEF 준수·가이드 위반 검증
category: fde
arguments:
  - name: target
    description: "프로토타입 이름 또는 variant 경로"
    required: false
    type: string
options:
  - name: --name
    description: "프로토타입 이름 (kebab-case, 예: hospital-reservation)"
    required: false
    type: string
  - name: --variant
    description: "특정 variant만 검증 (A, B, C)"
    required: false
    type: string
  - name: --strict
    description: "경고도 실패로 취급"
    required: false
    type: boolean
examples:
  - command: /gido:fde:verify --name korean-trade-investment-dashboard
    description: 최신 BRIEF와 variant-a 산출물을 기준으로 전체 검증
  - command: /gido:fde:verify --name korean-trade-investment-dashboard --variant A
    description: Variant A만 검증
related:
  - gido:fde:brainstorm
  - gido:fde:generate
  - gido:check:quality
  - gido:check:security
---

# FDE 프로토타입 BRIEF 준수·가이드 위반 검증


## 실행 절차

### Step 1: 대상 결정

1. `--name`이 있으면 `.gido/prototypes/{{name}}/`를 기준으로 최신 BRIEF를 찾는다
2. `--variant A|B|C`가 있으면 해당 variant 디렉토리만 검증한다
3. `target` 인자가 경로이면 그 경로를 직접 검증한다
4. 대상이 없으면 중단하고 사용 예시를 보여준다

### Step 2: 입력 수집

다음을 읽는다:
- 최신 BRIEF 파일 (`YYYY-MM-DD-BRIEF*.md` 우선, 레거시 `BRIEF*.md` 폴백)
- 생성물: `index.html`, `css/layout.css`, `css/pages.css`, `js/*.js`
- 가이드 원본: `.claude/agents/gido/fde-designer.md`

### Step 3: 정적 검증

다음을 우선 정적 체크한다:
- HTML `<head>` 고정 블록 구조
- `../../_vendor/` 상대 경로 준수
- CDN/외부 URL 존재 여부
- BRIEF의 화면명이 실제 section/data-page에 반영되었는지
- BRIEF의 팔레트/폰트 요구가 `<head>` 및 스타일에 반영되었는지
- BRIEF의 `문서화 모드:`와 그에 따른 기준 정보/별도 문서 참조가 일관되는지
- CSS/JS 파일 수와 파일명 규칙 준수 여부
- 금지 패턴 존재 여부:
  - `classList.add('dark')`
  - `classList.contains('dark')`
  - `--color-bg-base`
  - `--color-bg-elevated`
  - `--color-text-primary`
  - `tippy(` 직접 호출
  - `new Notyf(` 직접 호출

문서화 모드별 추가 검증:
- `embedded`: BRIEF 내부에 토큰/컴포넌트/레이아웃 기준이 존재하는지 확인
- `separate`: BRIEF가 참조한 `GIDO-DESIGN.md`, `GIDO-CSS-GUIDE.md`가 실제로 존재하는지 확인
- `separate`: 두 문서가 variant 내부가 아니라 `.gido/prototypes/{{name}}/` 루트 공통 문서로 생성되었는지 확인
- `separate`: `GIDO-DESIGN.md`에 최소 필수 heading(`# GIDO-DESIGN`, `## 1. 서비스 에센스`, `## 2. 화면 구조`, `## 3. 정보 위계 원칙`, `## 4. 핵심 컴포넌트 체계`, `## 5. 인터랙션 / 시연 포인트`, `## 6. 공통 설계 원칙`, `## 7. 공통 금지사항`)이 존재하는지 확인
- `separate`: `GIDO-CSS-GUIDE.md`에 최소 필수 heading(`# GIDO-CSS-GUIDE`, `## 1. 팔레트`, `## 2. 디자인 토큰`, `## 3. 상태 색상 규칙`, `## 4. layout.css 작성 원칙`, `## 5. pages.css 작성 원칙`, `## 6. _vendor/fde 사용 규칙`, `## 7. 커스텀 CSS 금지 / 권장 패턴`)이 존재하는지 확인

### Step 4: Context7 교차 검토

사용 라이브러리가 있으면 Context7으로 공식 문서를 조회해 다음을 교차 검증한다:
- 브라우저 직접 사용 예시
- 전역 객체명
- CSS 동반 로드 필요 여부
- UMD/IIFE 사용 방식
- 대표 초기화 패턴
- 폰트/테마 로딩 요구사항(해당 시)

문서와 어긋나면 다음 형식으로 보고한다:
- 라이브러리명
- 현재 구현
- 문서 기준 권장 방식
- 위험도 (high / medium / low)

### Step 5: 결과 보고

다음 형식으로 출력한다:

## 결과 보고 형식

```
## FDE Verify 결과

| 체크 항목 | 상태 | 이슈 |
|----------|------|------|
| BRIEF 준수 | PASS/FAIL | <내용> |
| Designer 규칙 | PASS/FAIL | <내용> |
| 오프라인 자산 | PASS/FAIL | <내용> |

### 판정
- PASS: 모든 체크 통과 — 배포 가능
- WARNING: SHOULD 이슈만 존재 — 개선 권장 후 배포 가능
- FAIL: MUST 이슈 존재 — 수정 후 재검증 필요

### Must Fix (있을 경우)
- [MUST] <파일> <라인>: <설명>

### Should Fix (있을 경우)
- [SHOULD] <파일> <라인>: <설명>
```

---

생성된 FDE 프로토타입이 **BRIEF 요구사항**, **fde-designer.md 규칙**, **오프라인 벤더 규칙**, **논리 일관성**을 충족하는지 검증합니다.

이 커맨드는 구현 후 빠진 화면/데이터/인터랙션/벤더가 없는지 확인하고,
필요하면 Context7 문서 기준으로 라이브러리 사용 방식까지 교차 점검합니다.

---

> 📎 [Reference](references/fde-verify-reference.md)
