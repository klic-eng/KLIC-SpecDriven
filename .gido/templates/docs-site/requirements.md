# Docs Site - 문서 사이트

---
spec_id: "docs-site"
version: "1.0.0"
title: "문서 사이트"
title_en: "Documentation Site"
tier: "core"
status: draft
priority: medium
created_at: "2025-12-24"
updated_at: "2026-01-26"

# 자동화용 요구사항 테이블
requirements:
  functional:
    - { id: G-SFR-DOCS-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-DOCS-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-DOCS-003, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-DOCS-004, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-DOCS-005, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-SEARCH-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-SEARCH-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-I18N-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-I18N-002, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-THEME-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-THEME-002, tier: MVP, priority: MUST, status: pending }
  operational:
    - { id: G-OPR-DEPLOY-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-OPR-DEPLOY-002, tier: Product, priority: MAY, status: pending }
  performance:
    - { id: G-PER-LOAD-001, tier: Core, priority: SHOULD, status: pending }
  user_experience:
    - { id: G-USR-BRAND-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-USR-BRAND-002, tier: Core, priority: SHOULD, status: pending }
  constraint:
    - { id: G-COR-CONST-001, tier: MVP, priority: MUST, status: pending }
  data:
    - { id: G-DAR-STRUCT-001, tier: MVP, priority: MUST, status: pending }

# 메타데이터
tags: ["docs", "nextra", "i18n", "search"]
estimation:
  complexity: "medium"
  scope: "large"
quality_gates:
  test_coverage: 70
  lint_pass: true
related_files:
  - "docs/"
dependencies:
  - cicd
---

## 1. 개요

### 1.1 배경

GIDO CLI의 사용법, 가이드, API 레퍼런스를 제공하는 공식 문서 사이트 필요.

### 1.2 목표

- Nextra 기반 정적 사이트
- 한국어 기본, 영어 지원
- 검색 기능

---

## 2. 기능 요구사항 (G-SFR-*)

### 2.1 문서 구조

🟢 **[G-SFR-DOCS-001]** MVP
시스템은 **MUST** 시작하기(Getting Started) 가이드를 제공해야 한다

🟢 **[G-SFR-DOCS-002]** MVP
시스템은 **MUST** CLI 명령어 레퍼런스를 제공해야 한다

🟢 **[G-SFR-DOCS-003]** MVP
시스템은 **MUST** 슬래시 커맨드(/gido:*) 가이드를 제공해야 한다

🟢 **[G-SFR-DOCS-004]** MVP
시스템은 **MUST** 스펙 작성 가이드(EARS + RFC 2119)를 제공해야 한다

🔵 **[G-SFR-DOCS-005]** Core+
시스템은 **SHOULD** API 레퍼런스를 제공해야 한다

### 2.2 검색 기능

🟢 **[G-SFR-SEARCH-001]** MVP
시스템은 **MUST** 전문 검색을 지원해야 한다

🟢 **[G-SFR-SEARCH-002]** MVP
시스템은 **MUST** 한국어 검색을 지원해야 한다

### 2.3 다국어 지원

🟢 **[G-SFR-I18N-001]** MVP
시스템은 **MUST** 한국어를 기본 언어로 지원해야 한다

🔵 **[G-SFR-I18N-002]** Core+
시스템은 **SHOULD** 영어 문서를 제공해야 한다

### 2.4 테마

🟢 **[G-SFR-THEME-001]** MVP
시스템은 **MUST** 다크/라이트 모드를 지원해야 한다

🟢 **[G-SFR-THEME-002]** MVP
시스템은 **MUST** 반응형 디자인을 제공해야 한다

---

## 3. 운영 요구사항 (G-OPR-*)

### 3.1 배포

🟢 **[G-OPR-DEPLOY-001]** MVP
시스템은 **MUST** GitHub Pages에 배포되어야 한다

🟡 **[G-OPR-DEPLOY-002]** Product+
시스템은 **MAY** 커스텀 도메인을 지원할 수 있다

---

## 4. 성능 요구사항 (G-PER-*)

### 4.1 성능

🔵 **[G-PER-LOAD-001]** Core+
시스템은 **SHOULD** 페이지 로드를 3초 이내에 완료해야 한다

---

## 5. 사용자경험 요구사항 (G-USR-*)

### 5.1 브랜딩

🟢 **[G-USR-BRAND-001]** MVP
시스템은 **MUST** GIDO 로고를 표시해야 한다

🔵 **[G-USR-BRAND-002]** Core+
시스템은 **SHOULD** "기도(祈禱)" 컨셉을 반영해야 한다

---

## 6. 제약 요구사항 (G-COR-*)

### 6.1 헌법 준수 (필수)

🟢 **[G-COR-CONST-001]** MVP
시스템은 **MUST** GIDO 헌법 v2.3의 모든 CRITICAL 규칙을 준수해야 한다

---

## 7. 데이터 요구사항 (G-DAR-*)

### 7.1 문서 구조

🟢 **[G-DAR-STRUCT-001]** MVP
시스템은 **MUST** 다음 구조로 문서를 구성해야 한다:
```
docs/
├── index.md             # 홈페이지
├── guide/
│   ├── getting-started.md
│   ├── installation.md
│   └── workflow.md
├── cli/
│   ├── init.md
│   ├── spec.md
│   ├── amen.md
│   └── export.md
├── commands/
│   ├── gido-spec.md
│   ├── gido-amen.md
│   └── gido-verify.md
└── spec-writing/
    ├── ears.md
    └── rfc2119.md
```

---

## 8. 수락 기준

### 🟢 MVP 티어
- [ ] 시작하기 가이드 페이지 존재
- [ ] CLI 명령어 레퍼런스 완성
- [ ] 한국어 검색 동작
- [ ] 다크/라이트 모드 전환
- [ ] GitHub Pages 배포 완료

### 🔵 Core 티어
- [ ] 영어 문서 제공
- [ ] API 레퍼런스 완성
- [ ] 페이지 로드 3초 이내

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2025-12-24 | SDD 형식에서 GIDO G-* 형식으로 변환 | GIDO |
| 1.1.0 | 2026-01-25 | 12-카테고리, 4-티어 형식으로 변환 | GIDO |
| 1.2.0 | 2026-01-25 | 헌법 준수 요구사항 추가 (G-COR-CONST) | GIDO |
