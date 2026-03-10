# GIDO FDE (Forward Deployed Engineer) - Implementation Plan

> Created: 2026-03-05
> Updated: 2026-03-05
> Status: Complete
> Complexity: MEDIUM
> Target User: Sales / Business Development (비개발자)
> Runtime: LLM Skill only (CLI 없음)

## Overview

**FDE**는 고객사 현장에서 즉시 UI 프로토타입을 생성/시연하는 **LLM 스킬 세트**입니다.
Rust CLI 명령어가 아닌 `/gido:fde:*` 슬래시 커맨드로만 동작합니다.

| 항목 | 내용 |
|------|------|
| 목표 | 자연어 → **프레젠테이션급** 오프라인 HTML 프로토타입 |
| 형식 | 순수 HTML/CSS/JS (프레임워크 불필요) |
| 공유 | ZIP, 화면공유, USB, 로컬 서버 |
| 실행 | LLM 스킬 (`/gido:fde:*`) - Claude Code 환경에서 직접 생성 |
| 사용자 | **영업/세일즈** - 최소 명령, 최대 품질 |

### Design Principles

1. **One Command, Full Result** - 스킬 하나로 완성된 프로토타입
2. **Presentation-Grade UI** - 고객 앞에서 바로 보여줄 수 있는 퀄리티
3. **Zero Config** - 설정 없이 즉시 사용 가능
4. **Offline First** - 인터넷 없이도 결과물 동작 (폰트/아이콘 로컬 번들)

---

## Skill Architecture

```
/gido:fde:brainstorm  ──→  Design Brief (문서)
        │
        ▼
/gido:fde:generate    ──→  HTML/CSS/JS 프로토타입 (.gido/prototypes/)
        │
        ├── /gido:fde:serve   ──→  로컬 프리뷰 (브라우저 자동 오픈)
        └── /gido:fde:export  ──→  ZIP 내보내기
```

### Skill 목록

| Skill | 용도 | 입력 | 출력 |
|-------|------|------|------|
| `/gido:fde:brainstorm` | 프로토타입 설계 | 자연어 컨셉 | Design Brief 문서 |
| `/gido:fde:generate` | HTML 프로토타입 생성 | Design Brief 또는 자연어 | `.gido/prototypes/<name>/` |
| `/gido:fde:serve` | 로컬 프리뷰 서버 | 프로토타입 이름 | localhost:3333 |
| `/gido:fde:export` | ZIP 내보내기 | 프로토타입 이름 | `<name>-<date>.zip` |
| `/gido:fde:list` | 프로토타입 목록 | (없음) | 테이블 출력 |

### CLI 미포함 사유

- 대상이 영업 담당자 → Claude Code 대화로 충분
- HTML/CSS/JS 생성은 LLM이 직접 수행 → Rust 컴파일 불필요
- 템플릿 엔진 없이 LLM이 완성된 HTML을 직접 생성
- 서버/ZIP은 단순 bash 명령으로 대체 가능

---

## /gido:fde:brainstorm (구현 완료)

`.gido/plugins/gido/skills/fde:brainstorm.md` 참조.

6단계 브레인스토밍 프로세스:

1. **컨셉 분석** - 도메인, 엔티티, 액션 추출
2. **플랫폼 환경** - desktop / mobile / both
3. **레이아웃 & 내비게이션** - 화면 구조, 유저 플로우, 시연 순서
4. **디자인 스타일** - 컬러, 타이포, 아이콘, 도메인별 추천
5. **실제 데이터** - 현실적 목업 데이터 (한국어, 마스킹, KPI 수치)
6. **인터랙션 & 상태** - 동적 요소, 상태 뱃지, 트랜지션

출력: **FDE Design Brief** 문서

---

## /gido:fde:generate (구현 예정)

Design Brief 또는 자연어 입력 → 완성된 HTML/CSS/JS 프로토타입 생성.

### 생성 전략

LLM이 직접 HTML/CSS/JS 파일을 Write 도구로 생성합니다.
Tera 등 별도 템플릿 엔진 불필요.

```
입력: Design Brief (brainstorm 결과) 또는 자연어
  │
  ▼
LLM이 참조 자산(.gido/plugins/gido/templates/fde/) 기반으로
  │
  ├── index.html          (대시보드)
  ├── <entity>_list.html  (목록)
  ├── <entity>_form.html  (폼)
  ├── <entity>_view.html  (상세)
  ├── css/basic.css, main.css, sub.css
  ├── js/main.js, components.js
  └── assets/fonts/, images/
  │
  ▼
출력: .gido/prototypes/<name>/
```

### 참조 자산 (Templates)

LLM이 참고할 CSS/JS/폰트 패턴 (직접 복사하여 사용):

```
.gido/plugins/gido/templates/fde/
├── css/
│   ├── basic.css       # 리셋 + 타이포그래피 + 변수
│   ├── main.css        # 사이드바 + 헤더 + 레이아웃
│   └── sub.css         # 테이블 + 폼 + 카드 + 모달
├── js/
│   ├── main.js         # 사이드바 토글 + 네비게이션
│   └── components.js   # 탭, 모달, 드롭다운, 토스트
└── assets/
    └── fonts/
        ├── Pretendard/  # 한국어 본문 (woff2)
        └── RemixIcon/   # 아이콘 (woff2 + css)
```

> 이 자산은 구현 착수 시 `backup/.UI-Prototype/`에서 1회 포팅.
> backup 디렉토리 삭제 후에도 독립 동작.

### UI 품질 기준 (프레젠테이션급)

| 항목 | 기준 |
|------|------|
| 폰트 | Pretendard (본문) + RemixIcon (아이콘) - 로컬 번들 |
| 색상 | Design Brief의 컬러팔레트 적용 |
| 레이아웃 | 사이드바 + 헤더 + 컨텐츠 (반응형) |
| 테이블 | 줄무늬, 호버, 정렬, 페이지네이션 |
| 폼 | 라벨, 플레이스홀더, 유효성, 버튼 그룹 |
| 카드/위젯 | 그림자, 라운드, 아이콘, 숫자 강조 |
| 인터랙션 | 사이드바 접기, 탭, 모달, 드롭다운 (순수 JS) |
| 목업 데이터 | 현실적 한국어 샘플 (7-12건) |

---

## /gido:fde:serve (구현 예정)

bash로 간단히 로컬 서버 실행 + 브라우저 자동 오픈.

```bash
# 스킬이 내부적으로 실행하는 명령:
cd .gido/prototypes/<name> && python3 -m http.server 3333 &
# 또는
npx serve .gido/prototypes/<name> -p 3333
# 브라우저 오픈
open http://localhost:3333  # macOS
xdg-open http://localhost:3333  # Linux
```

---

## /gido:fde:export (구현 예정)

프로토타입 디렉토리를 ZIP으로 압축.

```bash
# 스킬이 내부적으로 실행하는 명령:
cd .gido/prototypes && zip -r <name>-$(date +%Y-%m-%d).zip <name>/
```

---

## Output Structure

```
.gido/prototypes/<name>/
├── index.html              # 대시보드 (첫 화면, KPI 위젯)
├── <entity>_list.html      # 목록 (검색, 필터, 테이블, 페이지네이션)
├── <entity>_form.html      # 등록/수정 폼 (유효성 표시)
├── <entity>_view.html      # 상세 보기 (상태 뱃지, 타임라인)
├── css/
│   ├── basic.css           # 리셋 + CSS변수 + 타이포그래피
│   ├── main.css            # 사이드바 + 헤더 레이아웃
│   └── sub.css             # 테이블 + 폼 + 카드 + 모달
├── js/
│   ├── main.js             # 네비게이션, 사이드바 토글
│   └── components.js       # 탭, 모달, 드롭다운, 토스트 (순수 JS)
└── assets/
    └── fonts/
        ├── Pretendard/     # woff2
        └── RemixIcon/      # woff2 + css
```

---

## Implementation Phases

### Phase 1: fde:brainstorm 스킬 (완료)

- [x] `.gido/plugins/gido/skills/fde:brainstorm.md` 작성
- [x] 6단계 프로세스 정의
- [x] 프롬프트 조합 예시

### Phase 2: 참조 자산 포팅 (완료)

`backup/.UI-Prototype/` → `.gido/plugins/gido/templates/fde/`

- [x] CSS 포팅: basic.css, main.css, sub.css
- [x] 폰트 포팅: Pretendard (woff2), RemixIcon (woff2+css), NotoSansKR
- [x] jQuery 다운로드: jquery.min.js
- [x] 애니메이션/3D: GSAP, ScrollTrigger, Three.js, PixiJS, Anime.js, KUTE.js, Lottie
- [x] 차트: Chart.js, ApexCharts
- [x] UI: Swiper, SortableJS, CountUp, Typed, Tilt, tsParticles, Day.js
- [x] 페이지: FullPage.js, Barba.js, Lenis, AutoAnimate
- [x] B2B 핵심 (P0): Tabulator, SweetAlert2, Tippy.js, Notyf
- [x] B2B 폼/내보내기 (P1): Flatpickr+ko, Tom Select, iMask.js, jsPDF, html2canvas, SheetJS
- [x] CSS 라이브러리: apexcharts, swiper, fullpage, tabulator, tabulator-modern, notyf, flatpickr, tom-select

총 50+ 파일, JS 33개 + CSS 11개 + 폰트 5개

### Phase 3: fde:generate 스킬 (완료)

- [x] `.gido/plugins/gido/skills/fde:generate.md` 작성
- [x] fde-designer 에이전트 호출 로직
- [x] 화면별 HTML 생성 규칙 (Design Brief → HTML 매핑)
- [x] 목업 데이터 삽입 규칙
- [x] 공통 페이지 구조 (사이드바 + 헤더 + 콘텐츠)

### Phase 4: fde:serve + fde:export 스킬 (완료)

- [x] `.gido/plugins/gido/skills/fde:serve.md` 작성
- [x] `.gido/plugins/gido/skills/fde:export.md` 작성
- [x] python3/npx/php 자동 감지
- [x] WSL/macOS/Linux 브라우저 자동 오픈
- [x] ZIP 압축 + 날짜 파일명

### Phase 5: fde:list + SKILL.md 등록 (완료)

- [x] `.gido/plugins/gido/skills/fde:list.md` 작성
- [x] `SKILL.md`에 FDE 스킬 세트 등록

---

## File Structure

```
.gido/plugins/gido/
├── skills/
│   ├── fde:brainstorm.md   # 프로토타입 설계 브레인스토밍
│   ├── fde:generate.md     # HTML/CSS/JS 프로토타입 생성
│   ├── fde:serve.md        # 로컬 프리뷰 서버
│   ├── fde:export.md       # ZIP 내보내기
│   └── fde:list.md         # 프로토타입 목록
└── templates/fde/
    ├── css/ (11개: basic, main, sub + 라이브러리 CSS 8개)
    ├── js/ (33개: jquery + 애니메이션/차트/B2B UI 라이브러리)
    └── assets/fonts/Pretendard/, RemixIcon/, NotoSansKR/

GIDO/.claude/agents/
└── fde-designer.md         # 프레젠테이션급 UI 퍼블리셔 에이전트

.gido/prototypes/                   # 생성된 프로토타입 (런타임 출력)
└── hospital-reservation/
    ├── index.html
    ├── reservation_list.html
    ├── reservation_form.html
    ├── css/ js/ assets/
```

**Cargo.toml 변경: 없음** (CLI 추가 없이 스킬만 생성)

---

## Risks

| 위험 | 심각도 | 완화 방안 |
|------|--------|-----------|
| LLM 생성 HTML 품질 편차 | HIGH | 참조 CSS/JS 패턴 + 품질 체크리스트 |
| 대용량 HTML 생성 시 컨텍스트 부족 | MEDIUM | 화면별 분할 생성 (한 화면씩) |
| 폰트 파일 크기 | LOW | woff2만 번들 (Pretendard ~300KB, RemixIcon ~200KB) |
| serve 환경 (python/npx 미설치) | LOW | 다중 fallback (python3, npx, php) |

---

## Estimated Complexity: MEDIUM

| Phase | 시간 | 내용 |
|-------|------|------|
| Phase 1 (brainstorm) | 완료 | 스킬 작성 |
| Phase 2 (자산 포팅) | 1-2h | CSS/JS/폰트 → templates/fde/ |
| Phase 3 (generate) | 3-4h | 핵심 생성 스킬 |
| Phase 4 (serve/export) | 1h | bash 래퍼 스킬 |
| Phase 5 (list/등록) | 0.5h | 정리 |
| **Total** | **5.5-7.5h** |

---

## Milestones

```
[M1] Phase 1-2 완료 → brainstorm 동작 + 참조 자산 준비
     /gido:fde:brainstorm "병원 예약시스템" → Design Brief 출력

[M2] Phase 3 완료 → generate 동작
     /gido:fde:generate → 프레젠테이션급 HTML 프로토타입

[M3] Phase 4-5 완료 → 전체 워크플로우
     brainstorm → generate → serve → export 풀 파이프라인
```

---

## 사용 시나리오 (영업 담당자)

```
영업: /gido:fde:brainstorm "물류센터 WMS - 입고/출고/재고/피킹 관리,
      실시간 대시보드, 바코드 스캔" --platform both

  → Design Brief 생성 (검토/수정)

영업: /gido:fde:generate

  → .gido/prototypes/wms-logistics/ 에 HTML 파일 생성

영업: /gido:fde:serve wms-logistics

  → 브라우저 자동 오픈, 고객에게 시연

영업: /gido:fde:export wms-logistics

  → wms-logistics-2026-03-05.zip 전달
```

---

## Next Steps

1. **실전 테스트**: `/gido:fde:brainstorm` → `/gido:fde:generate` → `/gido:fde:serve` 전체 플로우 검증
2. **품질 튜닝**: 실제 생성 결과 기반으로 fde-designer 에이전트 프롬프트 개선
3. **backup 디렉토리 정리**: 포팅 완료 후 `backup/.UI-Prototype/` 삭제 가능
