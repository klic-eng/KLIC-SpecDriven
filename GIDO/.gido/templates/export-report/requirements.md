---
spec_id: "export-report"
version: "1.0.0"
title: "문서 보고용 내보내기"
title_en: "Document Report Export"
tier: "core"
status: draft
priority: high
created_at: "2026-01-25"
updated_at: "2026-01-26"
owner: "GIDO"
team: "CLI"

# 자동화용 요구사항 테이블
requirements:
  functional:
    - { id: G-SFR-REPORT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-REPORT-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-REPORT-003, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-REPORT-004, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-REPORT-005, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-REPORT-006, tier: MVP, priority: SHOULD, status: pending }
    - { id: G-SFR-REPORT-007, tier: MVP, priority: SHOULD, status: pending }
    - { id: G-SFR-REPORT-008, tier: MVP, priority: SHOULD, status: pending }
  data:
    - { id: G-DAR-REPORT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-DAR-REPORT-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-DAR-REPORT-003, tier: MVP, priority: SHOULD, status: pending }
    - { id: G-DAR-REPORT-004, tier: MVP, priority: MUST, status: pending }
    - { id: G-DAR-REPORT-005, tier: MVP, priority: MUST, status: pending }
  interface:
    - { id: G-INR-REPORT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-INR-REPORT-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-INR-REPORT-003, tier: MVP, priority: MUST, status: pending }
    - { id: G-INR-REPORT-004, tier: MVP, priority: MUST, status: pending }
    - { id: G-INR-REPORT-005, tier: Core, priority: MAY, status: pending }
    - { id: G-INR-REPORT-006, tier: MVP, priority: MUST, status: pending }
  constraint:
    - { id: G-COR-REPORT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-COR-REPORT-002, tier: MVP, priority: SHOULD, status: pending }
    - { id: G-COR-REPORT-003, tier: MVP, priority: MUST, status: pending }
    - { id: G-COR-CONST-001, tier: MVP, priority: MUST, status: pending }
  performance:
    - { id: G-PER-REPORT-001, tier: Core, priority: MUST, status: pending }
    - { id: G-PER-REPORT-002, tier: Core, priority: SHOULD, status: pending }
  security:
    - { id: G-SER-REPORT-001, tier: Core, priority: SHOULD, status: pending }
  test:
    - { id: G-TER-REPORT-001, tier: Core, priority: MUST, status: pending }
    - { id: G-TER-REPORT-002, tier: Core, priority: MUST, status: pending }
    - { id: G-TER-REPORT-003, tier: Core, priority: SHOULD, status: pending }
  accessibility:
    - { id: G-ACR-REPORT-001, tier: Product, priority: SHOULD, status: pending }
    - { id: G-ACR-REPORT-002, tier: Product, priority: SHOULD, status: pending }
  operational:
    - { id: G-OPR-REPORT-001, tier: Product, priority: SHOULD, status: pending }
  maintenance:
    - { id: G-MNR-REPORT-001, tier: Product, priority: SHOULD, status: pending }
  user_experience:
    - { id: G-USR-REPORT-001, tier: Product, priority: MAY, status: pending }
    - { id: G-USR-REPORT-002, tier: Product, priority: MAY, status: pending }
  sustainability:
    - { id: G-SUR-REPORT-001, tier: RFP, priority: MAY, status: pending }

# 메타데이터
tags:
  - "export"
  - "report"
  - "executive-summary"
  - "progress"
estimation:
  effort_days: 7
  complexity: medium
  risk_level: low
quality_gates:
  test_coverage: 80
  browser_test: required
dependencies:
  - "export-html-ui"
---

# 문서 보고용 내보내기 - 요구사항 명세서

## 1. 개요

### 1.1 배경

GIDO CLI의 기존 export 기능은 스펙 문서를 그대로 HTML/JSON으로 변환하는 데 초점을 맞추고 있음. 그러나 이해관계자(경영진, PM, 클라이언트)에게 보고하기 위한 형식이 필요함:

- **Executive Summary**: 전체 프로젝트 현황을 한 페이지로 요약
- **Progress Report**: 스펙별 진행 상황을 대시보드 형태로 시각화

### 1.2 목표

| 보고서 유형 | 대상 | 용도 |
|------------|------|------|
| Executive Summary | 경영진, 이해관계자 | 프로젝트 현황 브리핑 |
| Progress Report | PM, 팀 리더 | 진행 상황 추적, 리스크 식별 |

### 1.3 접근 방식

기존 `export.rs` 인프라를 확장하여 `report` 서브커맨드 추가:

```bash
gido export report --type summary    # Executive Summary
gido export report --type progress   # Progress Report
gido export report --all             # 두 보고서 모두 생성
```

---

## 2. 요구사항 상세

### 2.1. 기능 (G-SFR) 🟢 MVP

**[G-SFR-REPORT-001] Executive Summary 생성**
- **WHEN** `--type summary` 옵션이 지정되면,
- 시스템은 **MUST** 전체 프로젝트 현황을 한 페이지 HTML로 생성해야 한다.

**[G-SFR-REPORT-002] Executive Summary 섹션 구성**
- **WHEN** Executive Summary가 생성되면,
- 시스템은 **MUST** 다음 섹션을 포함해야 한다:
  - 프로젝트 개요 (이름, 설명, 시작일)
  - 전체 진행률 (% 기반 프로그레스 바)
  - 스펙 현황 요약 (총 개수, 완료/진행중/대기)
  - 주요 마일스톤 (완료된 것, 예정된 것)
  - 리스크/이슈 하이라이트

**[G-SFR-REPORT-003] Progress Report 생성**
- **WHEN** `--type progress` 옵션이 지정되면,
- 시스템은 **MUST** 스펙별 진행 상황 대시보드 HTML을 생성해야 한다.

**[G-SFR-REPORT-004] Progress Report 스펙 카드**
- **WHEN** Progress Report가 생성되면,
- 시스템은 **MUST** 다음 정보를 스펙별로 표시해야 한다:
  - 스펙 이름 및 상태 (대기/진행중/완료/차단)
  - 요구사항 진행률 (구현된 것 / 전체)
  - 최근 변경 날짜
  - 우선순위 (P0/P1/P2)
  - 티어 (MVP/Core/Product/RFP)

**[G-SFR-REPORT-005] 태스크 기반 진행률 계산**
- **WHEN** 스펙에 tasks.md가 있으면,
- 시스템은 **MUST** 체크리스트 기반 진행률을 계산해야 한다:
  - `- [x]` 완료 항목 카운트
  - `- [ ]` 미완료 항목 카운트
  - 진행률 = 완료 / 전체 × 100

**[G-SFR-REPORT-006] 시각적 차트**
- **WHEN** Executive Summary가 생성되면,
- 시스템은 **SHOULD** 시각적 차트를 포함해야 한다:
  - 도넛 차트: 스펙 상태 분포
  - 게이지 차트: 전체 진행률

**[G-SFR-REPORT-007] 상태별 필터링**
- **WHEN** Progress Report가 생성되면,
- 시스템은 **SHOULD** 상태별 필터링 기능을 제공해야 한다:
  - 전체 보기
  - 진행중만
  - 완료만
  - 차단된 것만

**[G-SFR-REPORT-008] 요구사항 유형별 분포**
- **WHEN** Progress Report가 생성되면,
- 시스템은 **SHOULD** 요구사항 유형별 분포를 시각화해야 한다:
  - G-SFR (기능)
  - G-DAR (데이터)
  - G-INR (인터페이스)
  - G-COR (제약)
  - G-PER (성능)
  - G-SER (보안)
  - G-TER (테스트)
  - 기타 (G-ACR, G-OPR, G-MNR, G-USR, G-SUR)

### 2.2. 데이터 (G-DAR) 🟢 MVP

**[G-DAR-REPORT-001] 자동 데이터 수집**
- **WHEN** 보고서를 생성하면,
- 시스템은 **MUST** `.specs/` 디렉토리에서 자동으로 데이터를 수집해야 한다.

**[G-DAR-REPORT-002] 메타데이터 추출**
- **WHEN** 보고서를 생성하면,
- 시스템은 **MUST** 다음 소스에서 메타데이터를 추출해야 한다:
  - `requirements.md`: YAML 프론트매터 (tier, status, priority 등)
  - `requirements.md`: 요구사항 목록 (G-SFR-*, G-DAR-*, ...)
  - `tasks.md`: 체크리스트 진행률
  - `status.toml`: 추가 상태 정보 (있는 경우)

**[G-DAR-REPORT-003] 프로젝트 정보 수집**
- **WHEN** 프로젝트 정보가 필요하면,
- 시스템은 **SHOULD** 다음 파일에서 읽어야 한다:
  - `.gido-dev/project.toml` 또는 `PROJECT.md`
  - `package.json` (name, version)
  - `Cargo.toml` (package.name, package.version)

**[G-DAR-REPORT-004] 출력 데이터 구조**
- 시스템은 **MUST** HTML5 DOCTYPE으로 출력해야 한다.
- 시스템은 **MUST** 인라인 CSS/JS로 단일 파일 출력해야 한다.
  - 외부 의존성 없이 오프라인에서도 열람 가능

**[G-DAR-REPORT-005] HTML 메타데이터**
- 시스템은 **MUST** 다음 메타데이터를 HTML `<head>`에 포함해야 한다:
  ```html
  <meta name="generator" content="GIDO CLI">
  <meta name="report-type" content="executive-summary | progress-report">
  <meta name="generated-at" content="{ISO8601 timestamp}">
  ```

### 2.3. 인터페이스 (G-INR) 🟢 MVP

**[G-INR-REPORT-001] CLI 기본 명령어**
- 시스템은 **MUST** 다음 명령어를 지원해야 한다:
  - `gido export report --type summary`
  - `gido export report --type progress`
  - `gido export report --all`

**[G-INR-REPORT-002] 출력 경로 옵션**
- **WHEN** `--output` 옵션이 지정되면,
- 시스템은 **MUST** 지정된 경로에 보고서를 저장해야 한다.

**[G-INR-REPORT-003] 기본 출력 경로**
- **WHEN** 출력 경로가 지정되지 않으면,
- 시스템은 **MUST** 기본 경로에 저장해야 한다:
  - Executive Summary: `.specs/reports/summary-{date}.html`
  - Progress Report: `.specs/reports/progress-{date}.html`

**[G-INR-REPORT-004] 테마 옵션**
- **WHEN** `--theme dark` 옵션이 지정되면,
- 시스템은 **MUST** 다크 모드 테마를 적용해야 한다.

**[G-INR-REPORT-005] JSON 출력 옵션**
- **WHEN** `--json` 옵션이 지정되면,
- 시스템은 **MAY** 보고서 데이터를 JSON 형식으로도 출력할 수 있다.

**[G-INR-REPORT-006] 인쇄 최적화 레이아웃**
- **WHEN** Executive Summary가 생성되면,
- 시스템은 **MUST** 인쇄 최적화된 레이아웃을 제공해야 한다:
  - A4 단일 페이지에 맞춤
  - @media print CSS 적용

### 2.4. 제약 (G-COR) 🟢 MVP

**[G-COR-REPORT-001] 기존 호환성**
- 시스템은 **MUST** 기존 `gido export` 명령어의 동작을 유지해야 한다.
- 기존 옵션: `html`, `json`, `markdown`, `csv`

**[G-COR-REPORT-002] 바이너리 크기 제약**
- 시스템은 **SHOULD** CLI 바이너리 크기 증가를 최소화해야 한다.
- SVG 인라인 생성으로 외부 차트 라이브러리 의존성 제거

**[G-COR-REPORT-003] 단일 파일 출력**
- 시스템은 **MUST** 외부 파일 없이 단일 HTML 파일로 출력해야 한다.
- CSS, JS 모두 인라인으로 포함

### 2.5. 성능 (G-PER) 🔵 Core+

**[G-PER-REPORT-001] 생성 시간 제한**
- 시스템은 **MUST** 보고서 생성을 1초 이내에 완료해야 한다.
- 조건: 스펙 50개 기준

**[G-PER-REPORT-002] CDN 의존성 최소화**
- 시스템은 **SHOULD** 차트 렌더링을 위해 CDN 의존성을 최소화해야 한다.
- Chart.js 대신 SVG 인라인 생성 사용

### 2.6. 보안 (G-SER) 🔵 Core+

**[G-SER-REPORT-001] 민감 정보 필터링**
- **WHEN** 보고서를 생성하면,
- 시스템은 **SHOULD** 민감한 정보(API 키, 비밀번호 등)가 포함되지 않도록 필터링해야 한다.

### 2.7. 테스트 (G-TER) 🔵 Core+

**[G-TER-REPORT-001] 단위 테스트 커버리지**
- 보고서 생성 모듈은 **MUST** 80% 이상의 코드 커버리지를 유지해야 한다.

**[G-TER-REPORT-002] 브라우저 테스트**
- 시스템은 **MUST** 다음 브라우저에서 정상 렌더링을 검증해야 한다:
  - Chrome, Firefox, Safari, Edge

**[G-TER-REPORT-003] 반응형 테스트**
- 시스템은 **SHOULD** 모바일 기기에서도 반응형으로 표시되는지 검증해야 한다.

### 2.8. 접근성 (G-ACR) 🟡 Product+

**[G-ACR-REPORT-001] 스크린 리더 호환성**
- 시스템은 **SHOULD** 적절한 ARIA 레이블을 포함하여 스크린 리더 호환성을 제공해야 한다.

**[G-ACR-REPORT-002] 색상 대비**
- 시스템은 **SHOULD** WCAG AA 수준의 색상 대비를 제공해야 한다.

### 2.9. 운영 (G-OPR) 🟡 Product+

**[G-OPR-REPORT-001] 에러 로깅**
- **WHEN** 보고서 생성 중 오류가 발생하면,
- 시스템은 **SHOULD** 명확한 에러 메시지를 출력해야 한다.

### 2.10. 유지보수 (G-MNR) 🟡 Product+

**[G-MNR-REPORT-001] 템플릿 분리**
- 시스템은 **SHOULD** HTML 템플릿을 별도 파일로 분리하여 유지보수성을 높여야 한다.

### 2.11. 사용자 경험 (G-USR) 🟡 Product+

**[G-USR-REPORT-001] 커스텀 브랜딩**
- **WHEN** `--logo` 또는 `--company` 옵션이 지정되면,
- 시스템은 **MAY** 커스텀 로고/회사명을 보고서에 포함할 수 있다.

**[G-USR-REPORT-002] 보고서 이력 비교**
- 시스템은 **MAY** 이전 보고서와 비교 기능을 제공할 수 있다:
  - 진행률 변화 추이
  - 새로 추가/완료된 스펙

### 2.12. 지속가능성 (G-SUR) 🔴 RFP

**[G-SUR-REPORT-001] 국제화 지원**
- 시스템은 **MAY** 다국어 보고서 출력을 지원할 수 있다.
  - 한국어 (기본)
  - 영어

---

## 3. UI 설계

### 3.1 Executive Summary 레이아웃

```
┌─────────────────────────────────────────────────────────┐
│  [GIDO Logo]  프로젝트명                    생성일시    │
├─────────────────────────────────────────────────────────┤
│  📊 전체 진행률                                         │
│  ████████████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  65%     │
├─────────────────────────────────────────────────────────┤
│  📋 스펙 현황                  │  🎯 요구사항 분포       │
│  ┌──────────────────────────┐ │  ┌────────────────────┐ │
│  │     [도넛 차트]          │ │  │  G-SFR: 45 (60%)   │ │
│  │  완료: 5                 │ │  │  G-DAR: 15 (20%)   │ │
│  │  진행: 3                 │ │  │  G-PER: 10 (13%)   │ │
│  │  대기: 2                 │ │  │  G-SER: 5 (7%)     │ │
│  └──────────────────────────┘ │  └────────────────────┘ │
├─────────────────────────────────────────────────────────┤
│  🚩 주요 마일스톤                                       │
│  🟢 사용자 인증 구현 완료 (2026-01-20)                  │
│  🔄 결제 시스템 연동 진행중 (예상: 2026-02-01)          │
│  ⏳ 관리자 대시보드 (예정: 2026-02-15)                  │
├─────────────────────────────────────────────────────────┤
│  ⚠️ 리스크 / 이슈                                       │
│  • 외부 API 연동 지연 (payment 스펙 차단)               │
│  • 성능 테스트 미완료                                    │
└─────────────────────────────────────────────────────────┘
│  Generated by GIDO CLI • 2026-01-25                     │
└─────────────────────────────────────────────────────────┘
```

### 3.2 Progress Report 레이아웃

```
┌─────────────────────────────────────────────────────────┐
│  [GIDO Logo]  Progress Report              2026-01-25   │
├─────────────────────────────────────────────────────────┤
│  [전체] [진행중] [완료] [차단]        🔍 검색           │
├─────────────────────────────────────────────────────────┤
│  ┌─────────────────────────────────────────────────────┐│
│  │ 📜 test-auth (Core)                    🟢 완료      ││
│  │ ████████████████████████████████████████████ 100%   ││
│  │ 요구사항: 12/12 | 태스크: 8/8 | P0 | 2026-01-20    ││
│  └─────────────────────────────────────────────────────┘│
│  ┌─────────────────────────────────────────────────────┐│
│  │ 📜 payment (MVP)                       🔄 진행중    ││
│  │ ███████████████████░░░░░░░░░░░░░░░░░░░░░░░░░  45%   ││
│  │ 요구사항: 5/11 | 태스크: 3/7 | P0 | 2026-01-24     ││
│  │ ⚠️ 외부 API 연동 대기중                             ││
│  └─────────────────────────────────────────────────────┘│
├─────────────────────────────────────────────────────────┤
│  📊 요구사항 유형 분포                                  │
│  G-SFR ████████████████████████████░░░░░░░  60%        │
│  G-DAR ████████████░░░░░░░░░░░░░░░░░░░░░░░  20%        │
│  G-PER ████████░░░░░░░░░░░░░░░░░░░░░░░░░░░  13%        │
│  G-SER ████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  7%         │
└─────────────────────────────────────────────────────────┘
```

---

## 4. CLI 인터페이스

### 4.1 명령어 구조

```bash
# Executive Summary
gido export report --type summary
gido export report --type summary --output report.html --theme dark

# Progress Report
gido export report --type progress
gido export report --type progress --filter in_progress

# 전체 보고서
gido export report --all

# JSON 출력
gido export report --type summary --json

# 커스텀 브랜딩 (Product 티어)
gido export report --type summary --logo logo.png --company "ACME Corp"
```

### 4.2 옵션

| 옵션 | 설명 | 기본값 | 티어 |
|------|------|--------|------|
| `--type <type>` | 보고서 유형 (summary, progress) | summary | MVP |
| `--output <path>` | 출력 파일 경로 | .specs/reports/ | MVP |
| `--theme <theme>` | 테마 (light, dark) | light | MVP |
| `--filter <status>` | 상태 필터 (progress만) | all | Core |
| `--json` | JSON 형식 출력 | false | Core |
| `--logo <path>` | 커스텀 로고 | - | Product |
| `--company <name>` | 회사명 | "GIDO Project" | Product |
| `--all` | 모든 보고서 유형 생성 | false | MVP |

---

## 5. 수락 기준 (Acceptance Criteria)

### MVP 티어
- [ ] [G-SFR-REPORT-001] `--type summary` 명령어로 Executive Summary HTML 생성
- [ ] [G-SFR-REPORT-003] `--type progress` 명령어로 Progress Report HTML 생성
- [ ] [G-SFR-REPORT-005] tasks.md 체크리스트 기반 진행률 계산
- [ ] [G-DAR-REPORT-001] .specs/ 디렉토리에서 자동 데이터 수집
- [ ] [G-INR-REPORT-006] Executive Summary A4 단일 페이지 인쇄 최적화

### Core 티어
- [ ] [G-SFR-REPORT-006] 도넛 차트/게이지 차트 SVG 렌더링
- [ ] [G-SFR-REPORT-007] Progress Report 상태별 필터링
- [ ] [G-PER-REPORT-001] 50개 스펙 기준 1초 이내 생성
- [ ] [G-TER-REPORT-001] 테스트 커버리지 80% 이상
- [ ] [G-TER-REPORT-002] Chrome/Firefox/Safari/Edge 렌더링 검증

### Product 티어
- [ ] [G-USR-REPORT-001] 커스텀 브랜딩 (로고, 회사명) 지원
- [ ] [G-ACR-REPORT-001] ARIA 레이블 포함

---


## 제약 요구사항 (G-COR-*)

### 헌법 준수 (필수)

🟢 **[G-COR-CONST-001]** MVP
시스템은 **MUST** GIDO 헌법 v2.3의 모든 CRITICAL 규칙을 준수해야 한다

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-01-25 | 초안 작성 (12-카테고리, 4티어 적용) | GIDO |
