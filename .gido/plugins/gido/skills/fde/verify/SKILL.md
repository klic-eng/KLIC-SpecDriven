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

# /gido:fde:verify - FDE 프로토타입 검증

생성된 FDE 프로토타입이 **BRIEF 요구사항**, **fde-designer.md 규칙**, **오프라인 벤더 규칙**, **논리 일관성**을 충족하는지 검증합니다.

이 커맨드는 구현 후 빠진 화면/데이터/인터랙션/벤더가 없는지 확인하고,
필요하면 Context7 문서 기준으로 라이브러리 사용 방식까지 교차 점검합니다.

---

## 검증 범위

1. **BRIEF 준수 검증**
   - 화면 수, 화면 이름, 핵심 데이터/필터, 팔레트, 레이아웃 구조 누락 여부
   - BRIEF의 테마/폰트 지정 반영 여부
   - BRIEF의 금기사항 위반 여부

   **테마/폰트 세부 검증:**
   - `팔레트: {{한글명}} ({{palette-id}})`가 있으면 해당 theme CSS가 실제 `<head>`에 연결되었는지
   - BRIEF 또는 작업 요청에 폰트 요구가 있으면 Pretendard / Noto Sans KR / 혼합 구성이 실제 `<head>`와 스타일에 반영되었는지
   - 결과 보고 또는 산출물 메타에서 테마/폰트 선택이 추적 가능한지

2. **fde-designer 가이드 준수 검증**
   - FDE fixed head block 구조
   - `_vendor/fde/` 프레임워크 사용 여부
   - custom CSS 파일 수 제한 (`layout.css`, `pages.css`)
   - `variant-*` 구조, 오프라인 로컬 자원 참조 여부
   - Driver.js 가이드 투어 포함 여부
   - 다크모드 기준 `data-theme="dark"` 준수 여부
   - 존재하지 않는 FDE 토큰 사용 여부
   - UMD 전역 객체 안전 사용 여부 (`window.tippy`, `window.Notyf` 등)
   - 테마/폰트 반영 규칙 준수 여부
   - **디자인 철학 준수 여부** (영감 브랜드가 지정된 경우):
     - 아키텍트 설계 문서의 "영감 브랜드"가 실제 코드에 반영되었는지
     - 브랜드 철학의 핵심 시그니처(단일 액센트, 타이포그래피 위계, 레이아웃 패턴)가 구현에 반영되었는지
     - 영감 브랜드의 "Do's"가 반영되고 "Don'ts"가 위반되지 않았는지
     - FDE 프레임워크 내에서 해석되었는지 (외부 폰트/CDN 미사용)

3. **오프라인 자산 검증**
   - CDN 링크 존재 여부
   - 참조된 `_vendor/js`, `_vendor/css`, `_vendor/fonts`, `_vendor/fde` 파일 실제 존재 여부
   - favicon, js/css 엔트리 파일 누락 여부

4. **논리/UX 일관성 검증**
   - 내비게이션과 실제 섹션의 매핑 일치 여부
   - BRIEF 상 화면 순서와 index.html 섹션 구조의 정합성
   - 필터/차트/테이블/드로어/투어가 BRIEF 흐름과 맞는지
   - 다크모드/툴팁/토스트/차트 초기화가 충돌 없이 동작 가능한지
   - 테마/폰트 변경이 전체 화면 일관성을 깨지 않는지

5. **Anti-Slop 검증 (AI 특유 패턴 탐지)**
   - 보라색-파란색 그라디언트 존재 여부
   - Inter / system-ui 폰트 사용 여부 (Pretendard/NotoSansKR만 허용)
   - 동일 크기 3컬럼 카드 그리드 과용 여부
   - 제네릭 AI 카피 ("Welcome to", "Discover", "Explore") 존재 여부
   - 모든 카드에 동일 border-radius + shadow 패턴 여부
   - 보라색/파란색 CTA 버튼 (팔레트 accent와 무관한 경우)
   - 정사각형 아이콘 + 제목 + 설명 "피처 그리드" 패턴
   - 제목 크기 계층 위반 (같은 크기 제목 2개 이상)

6. **퍼포먼스 가드레일 검증**
   - `will-change: transform, opacity` 없이 transform/opacity 애니메이션 사용 여부
   - `top`/`left`/`width`/`height` 직접 애니메이션 여부 (리플로우 유발)
   - `box-shadow` 애니메이션 여부 (대안: filter: drop-shadow)
   - 스크롤 컨테이너 내 `filter: blur()` 과용 여부
   - 이미지 `loading="lazy"` 누락 여부 (히어로 첫 이미지 제외)
   - GSAP + Lenis 충돌 가능성 (scrollerProxy 연결 여부)
   - 모바일에서 MOTION_INTENSITY 7+ 강등 로직 누락 여부
   - tsParticles 수 100개 초과 여부

7. **Context7 검증 (선택적이지만 권장)**
   - 사용된 외부 라이브러리(Tom Select, Tabulator, ECharts, Chart.js, Driver.js 등)의 최신 문서 기준으로
     브라우저 직접 사용법, 전역 객체명, CSS/JS 로딩 요구사항이 맞는지 확인
   - theme/font 관련 라이브러리 또는 로딩 규칙이 있으면 문서 기준과 비교
   - 문서와 불일치 시 "문서 기준 위반"으로 보고

---

## 추가 테마/폰트 판정 규칙

### PASS
- BRIEF의 palette-id가 정확한 theme CSS로 연결됨
- 요구된 폰트 링크와 실제 적용 방식이 일치함
- 다크모드 전환 시 배경/표면/텍스트가 함께 반응함

### WARN
- 기본값으로 동작하지만 BRIEF의 폰트/테마 의도가 약하게 반영됨
- 링크는 있으나 실제 적용 범위가 불명확함

### FAIL
- BRIEF의 팔레트와 다른 theme CSS를 사용함
- 폰트 요구가 있는데 `<head>`/스타일에 반영되지 않음
- 다크모드에서 테마 토큰과 화면 실제 배경/텍스트가 분리됨

---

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
- CSS/JS 파일 수와 파일명 규칙 준수 여부
- 금지 패턴 존재 여부:
  - `classList.add('dark')`
  - `classList.contains('dark')`
  - `--color-bg-base`
  - `--color-bg-elevated`
  - `--color-text-primary`
  - `tippy(` 직접 호출
  - `new Notyf(` 직접 호출
  - `font-family:.*Inter` 또는 `font-family:.*system-ui`
  - `linear-gradient.*purple.*blue` 또는 `linear-gradient.*blue.*purple`
  - `"Welcome to"`, `"Discover"`, `"Explore"` 제네릭 카피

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

```markdown
## FDE Verify Report

| 항목 | 결과 | 메모 |
|------|------|------|
| BRIEF 준수 | PASS/WARN/FAIL | ... |
| Designer 가이드 준수 | PASS/WARN/FAIL | ... |
| 오프라인 자산 | PASS/WARN/FAIL | ... |
| 논리/UX 정합성 | PASS/WARN/FAIL | ... |
| Anti-Slop 검증 | PASS/WARN/FAIL | ... |
| 퍼포먼스 가드레일 | PASS/WARN/FAIL | ... |
| Context7 문서 검증 | PASS/WARN/FAIL | ... |

### 누락/위반 목록
1. ...
2. ...

### 권장 수정 순서
1. 치명적 위반
2. BRIEF 누락
3. 라이브러리/UX 보정
```

`--strict`가 켜져 있으면 WARN도 실패로 간주한다.

---

## 판정 기준

### PASS
- BRIEF 핵심 요구사항이 모두 반영됨
- fde-designer 규칙 위반 없음
- 외부 CDN 없음
- 참조 자산 모두 로컬에 존재
- 주요 라이브러리 사용법이 문서와 충돌하지 않음

### WARN
- 동작은 가능하지만 BRIEF 일부 축약/약화
- 발표 품질 저하 가능성 있음
- 문서 권장 방식과는 다르지만 치명적 오류는 아님

### FAIL
- 화면/데이터/필터/투어/자산의 핵심 누락
- CDN 참조
- 없는 토큰 사용
- 다크모드 기준 위반
- index/section/nav 구조 불일치
- 라이브러리 사용이 문서와 명백히 충돌
- 보라색-파란색 그라디언트 AI 미학
- Inter/system-ui 폰트 사용
- 리플로우 유발 애니메이션 (top/left/width/height)

---

## 수정 요청 처리

검증 후 수정이 필요하면:
1. 작은 수정은 직접 Read -> Edit로 고친다
2. 구조적 누락(화면 추가, 전체 레이아웃 수정, 테마/폰트 전면 재적용 등)이면 `gido:fde:generate` 또는 `fde-designer` 재호출 여부를 판단한다
3. 수정 후 반드시 `/gido:fde:verify`를 다시 실행한다
