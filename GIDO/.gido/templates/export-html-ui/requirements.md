# HTML Export UI Enhancement - 요구사항 명세서

---
spec_id: "export-html-ui"
version: "1.0.0"
title: "HTML 내보내기 UI 개선"
title_en: "HTML Export UI Enhancement"
tier: "core"
status: draft
priority: high
created_at: "2026-01-25"
updated_at: "2026-01-26"

# 자동화용 요구사항 테이블
requirements:
  functional:
    - { id: G-SFR-HTML-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-HTML-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-HTML-003, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-HTML-004, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-HTML-010, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-HTML-011, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-HTML-012, tier: Product, priority: MAY, status: pending }
    - { id: G-SFR-HTML-013, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-HTML-020, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-HTML-021, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-HTML-022, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-HTML-030, tier: Product, priority: MAY, status: pending }
    - { id: G-SFR-HTML-031, tier: Product, priority: MAY, status: pending }
  performance:
    - { id: G-PER-HTML-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-PER-HTML-002, tier: Core, priority: SHOULD, status: pending }
    - { id: G-PER-HTML-003, tier: Product, priority: MAY, status: pending }
  constraint:
    - { id: G-COR-CONST-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-COR-CONST-002, tier: Core, priority: MUST, status: pending }
    - { id: G-COR-COMPAT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-COR-COMPAT-002, tier: Core, priority: SHOULD, status: pending }
    - { id: G-COR-COMPAT-003, tier: MVP, priority: MUST, status: pending }
    - { id: G-COR-SIZE-001, tier: Core, priority: SHOULD, status: pending }
    - { id: G-COR-LEGACY-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-COR-BIN-001, tier: Core, priority: SHOULD, status: pending }
  security:
    - { id: G-SER-AI-001, tier: Product, priority: MUST, status: pending }
    - { id: G-SER-AI-002, tier: Product, priority: SHOULD, status: pending }
  user_experience:
    - { id: G-USR-BRAND-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-USR-BRAND-002, tier: Core, priority: SHOULD, status: pending }
    - { id: G-USR-EXPORT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-USR-EXPORT-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-USR-EXPORT-003, tier: Product, priority: MAY, status: pending }
  data:
    - { id: G-DAR-INPUT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-DAR-OUTPUT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-DAR-OUTPUT-002, tier: MVP, priority: MUST, status: pending }

# 메타데이터
tags: ["html", "export", "ui", "markdown", "mermaid"]
estimation:
  complexity: "medium"
  scope: "medium"
quality_gates:
  test_coverage: 80
  lint_pass: true
related_files:
  - "GIDO/src/commands/export.rs"
---

## 1. 개요

### 1.1 배경

GIDO CLI의 `gido export html` 명령어가 생성하는 HTML 문서의 UI가 기본적인 수준에 머물러 있음. 현재 생성된 HTML은 다음과 같은 문제점을 가지고 있음:

- **테이블 렌더링 실패**: Markdown 테이블이 `<p>` 태그로 출력되어 가독성 저하
- **Mermaid 다이어그램 미지원**: ````mermaid` 코드 블록이 일반 텍스트로 표시
- **기본적인 스타일링**: 전문적인 문서로 사용하기에 부족한 디자인
- **인터랙티브 요소 부재**: TOC 네비게이션, 접기/펼치기 등 사용성 기능 없음

### 1.2 목표

CLI 템플릿 개선을 통해 전문적인 품질의 HTML 문서를 생성하고, 선택적으로 AI Skill을 통한 고급 HTML 생성을 지원

### 1.3 접근 방식 결정

| 옵션 | 설명 | 선택 |
|------|------|------|
| A. CLI 템플릿 개선 | `export.rs`에 더 나은 HTML 템플릿 내장 | **Primary** |
| B. AI Skill 위임 | CLI는 JSON만, AI가 HTML 생성 | Secondary |
| C. 하이브리드 | CLI 기본 HTML + AI 고급 HTML 둘 다 지원 | **채택** |

---

## 2. 기능 요구사항 (G-SFR-*)

### 2.1 Markdown 렌더링 개선

🟢 **[G-SFR-HTML-001]** MVP
WHEN 스펙 문서에 Markdown 테이블이 포함되면, 시스템은 **MUST** 올바른 `<table>` HTML 태그로 변환해야 한다

🟢 **[G-SFR-HTML-002]** MVP
WHEN 스펙 문서에 ````mermaid` 코드 블록이 포함되면, 시스템은 **MUST** Mermaid.js CDN을 포함하고 다이어그램을 렌더링해야 한다

🟢 **[G-SFR-HTML-003]** MVP
WHEN 스펙 문서에 인라인 코드(`backtick`)가 포함되면, 시스템은 **MUST** 적절한 `<code>` 스타일링을 적용해야 한다

🔵 **[G-SFR-HTML-004]** Core+
WHEN 스펙 문서에 코드 블록이 포함되면, 시스템은 **SHOULD** 언어별 구문 강조(syntax highlighting)를 적용해야 한다

### 2.2 UI/UX 개선

🟢 **[G-SFR-HTML-010]** MVP
WHEN HTML이 생성되면, 시스템은 **MUST** 자동 생성되는 목차(TOC)를 포함해야 한다

🔵 **[G-SFR-HTML-011]** Core+
WHEN 사용자가 TOC 항목을 클릭하면, 시스템은 **SHOULD** 해당 섹션으로 부드럽게 스크롤해야 한다

🟡 **[G-SFR-HTML-012]** Product+
WHEN 문서에 긴 섹션이 있으면, 시스템은 **MAY** 접기/펼치기(collapsible) 기능을 제공할 수 있다

🟢 **[G-SFR-HTML-013]** MVP
WHEN 사용자가 다크 모드를 선택하면 (`--theme dark`), 시스템은 **MUST** 일관된 다크 테마 색상을 적용해야 한다

### 2.3 요구사항 카드 개선

🟢 **[G-SFR-HTML-020]** MVP
WHEN 요구사항이 표시되면, 시스템은 **MUST** 카테고리별 색상 코드를 명확히 구분해야 한다:
- G-SFR-*: 녹색 (#4CAF50)
- G-OPR-*: 주황색 (#FF9800)
- G-PER-*: 파랑색 (#2196F3)
- G-DAR-*: 보라색 (#9C27B0)
- G-SER-*: 빨강색 (#F44336)
- G-TER-*: 청록색 (#00BCD4)

🔵 **[G-SFR-HTML-021]** Core+
WHEN 요구사항에 RFC 2119 키워드가 포함되면, 시스템은 **SHOULD** 해당 키워드를 강조 표시해야 한다:
- MUST/SHALL: 빨간색 강조
- SHOULD: 주황색 강조
- MAY: 녹색 강조

🟢 **[G-SFR-HTML-022]** MVP
WHEN 요구사항 카드가 표시되면, 시스템은 **MUST** 전체 요구사항 설명(WHEN-THEN 전체)을 표시해야 한다

### 2.4 하이브리드 지원 (AI Skill 연동)

🟡 **[G-SFR-HTML-030]** Product+
WHEN `--ai` 플래그와 함께 실행되면, 시스템은 **MAY** JSON 데이터를 출력하고 AI Skill에 위임할 수 있다

🟡 **[G-SFR-HTML-031]** Product+
WHEN AI Skill이 활성화되면, 시스템은 **MAY** 추가적인 스타일링, 인터랙티브 요소를 AI가 생성할 수 있다

---

## 3. 성능 요구사항 (G-PER-*)

### 3.1 성능

🟢 **[G-PER-HTML-001]** MVP
시스템은 **MUST** 단일 스펙 HTML 생성을 500ms 이내에 완료해야 한다

🔵 **[G-PER-HTML-002]** Core+
시스템은 **SHOULD** 10개 스펙 배치 생성을 5초 이내에 완료해야 한다

🟡 **[G-PER-HTML-003]** Product+
시스템은 **MAY** CDN 리소스를 로컬 캐시할 수 있다

---

## 4. 제약 요구사항 (G-COR-*)

### 4.1 헌법 준수 (필수)

🟢 **[G-COR-CONST-001]** MVP
시스템은 **MUST** GIDO 헌법 v2.3의 모든 CRITICAL 규칙을 준수해야 한다

🔵 **[G-COR-CONST-002]** Core+
WHEN AI 기능(`--ai` 플래그)을 사용하면, 시스템은 **MUST** 한국 AI 기본법 제10장을 준수해야 한다

### 4.2 호환성

🟢 **[G-COR-COMPAT-001]** MVP
시스템은 **MUST** Chrome, Firefox, Safari, Edge 최신 버전에서 정상 렌더링되어야 한다

🔵 **[G-COR-COMPAT-002]** Core+
시스템은 **SHOULD** 오프라인 환경에서도 기본 기능이 동작해야 한다:
- Mermaid.js: CDN 실패 시 플레이스홀더 표시
- 구문 강조: 인라인 스타일로 폴백

🟢 **[G-COR-COMPAT-003]** MVP
시스템은 **MUST** 반응형 레이아웃을 지원해야 한다:
- 모바일: 320px ~ 768px
- 태블릿: 768px ~ 1024px
- 데스크톱: 1024px+

### 4.3 파일 크기

🔵 **[G-COR-SIZE-001]** Core+
시스템은 **SHOULD** 단일 스펙 HTML 파일을 200KB 이하로 유지해야 한다:
- 스타일: 인라인 CSS (~10KB)
- 스크립트: 최소화된 JS (~5KB)
- CDN 참조: 외부 라이브러리

### 4.4 기존 호환성

🟢 **[G-COR-LEGACY-001]** MVP
시스템은 **MUST NOT** 기존 `gido export html` 명령어의 기본 동작을 변경하지 않아야 한다:
- 기존 CLI 옵션 유지: `--theme`, `--output`
- 기존 출력 경로 유지: `.specs/{name}/{name}.html`

### 4.5 바이너리 크기

🔵 **[G-COR-BIN-001]** Core+
시스템은 **SHOULD** CLI 바이너리 크기 증가를 최소화해야 한다:
- `pulldown-cmark` 추가 시 ~500KB 예상
- `syntect` 추가 시 ~2MB 예상 (선택적 feature로 분리 권장)

---

## 5. 보안 요구사항 (G-SER-*)

### 5.1 AI 투명성 (AI Skill 사용 시)

🟡 **[G-SER-AI-001]** Product+
WHEN `--ai` 플래그로 AI가 HTML을 생성하면, 시스템은 **MUST** AI 생성 표시를 HTML에 포함해야 한다:
```html
<meta name="generator" content="GIDO CLI (AI-assisted)">
<!-- Generated with AI assistance -->
```

🟡 **[G-SER-AI-002]** Product+
WHEN AI가 HTML을 생성하면, 시스템은 **SHOULD** HTML 코멘트로 AI 메타데이터를 포함해야 한다:
```html
<!-- AI Metadata: model={model_name}, timestamp={ISO8601} -->
```

---

## 6. 사용자경험 요구사항 (G-USR-*)

### 5.1 브랜딩

🟢 **[G-USR-BRAND-001]** MVP
시스템은 **MUST** GIDO 브랜딩을 HTML 푸터에 포함해야 한다:
- "Generated by GIDO CLI - Spec-Driven Development"
- 선택적 GIDO 로고

🔵 **[G-USR-BRAND-002]** Core+
시스템은 **SHOULD** 커스터마이징 가능한 헤더/푸터를 지원해야 한다:
- `--header "Company Logo"` 옵션
- `--footer "Confidential"` 옵션

### 5.2 내보내기 옵션

🟢 **[G-USR-EXPORT-001]** MVP
시스템은 **MUST** 단일 스펙 HTML 내보내기를 지원해야 한다

🟢 **[G-USR-EXPORT-002]** MVP
시스템은 **MUST** 전체 스펙 일괄 HTML 내보내기를 지원해야 한다

🟡 **[G-USR-EXPORT-003]** Product+
시스템은 **MAY** PDF 변환을 위한 인쇄 최적화 CSS를 포함할 수 있다

---

## 7. 데이터 요구사항 (G-DAR-*)

### 6.1 입력 데이터

🟢 **[G-DAR-INPUT-001]** MVP
시스템은 **MUST** 다음 스펙 파일을 입력으로 처리해야 한다:
- `requirements.md`: EARS 형식 요구사항
- `design.md`: 설계 문서 (선택)
- `tasks.md`: 작업 목록 (선택)
- `status.toml`: 상태 정보 (선택)

### 6.2 출력 데이터

🟢 **[G-DAR-OUTPUT-001]** MVP
시스템은 **MUST** 다음 구조의 HTML을 생성해야 한다:
- DOCTYPE: HTML5
- 인코딩: UTF-8
- 뷰포트: 반응형 메타 태그
- 스타일: 인라인 CSS
- 스크립트: 인라인 또는 CDN

🟢 **[G-DAR-OUTPUT-002]** MVP
시스템은 **MUST** 메타데이터를 HTML `<head>`에 포함해야 한다:
- `<title>`: 스펙 이름
- `<meta name="description">`: 스펙 설명
- `<meta name="generator">`: "GIDO CLI"

---

## 8. 수락 기준

### 🟢 MVP 티어
- [ ] Markdown 테이블이 `<table>` 태그로 정확히 렌더링됨
- [ ] Mermaid 다이어그램이 시각적으로 렌더링됨
- [ ] TOC가 자동 생성됨
- [ ] 카테고리별 색상이 명확히 구분됨
- [ ] 다크 모드가 일관되게 적용됨
- [ ] 단일 스펙 HTML 생성 시간 < 500ms

### 🔵 Core 티어
- [ ] 클릭 시 해당 섹션으로 스크롤
- [ ] RFC 2119 키워드 강조 표시
- [ ] W3C 검증 통과
- [ ] 오프라인 폴백 동작

### 🔴 회귀 방지
- [ ] 기존 테스트 케이스 모두 통과
- [ ] `gido export html --theme light` 기존 동작 유지
- [ ] `gido export html --theme dark` 기존 동작 유지

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-01-25 | 초안 작성 | GIDO SPEC Builder |
| 1.1.0 | 2026-01-25 | 12-카테고리, 4-티어 형식으로 변환 | GIDO |
| 1.2.0 | 2026-01-25 | 헌법 준수 요구사항 추가 (G-COR-CONST, G-SER-AI) | GIDO |
