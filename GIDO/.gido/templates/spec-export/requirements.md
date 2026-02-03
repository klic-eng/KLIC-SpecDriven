# Export - 스펙 내보내기

---
spec_id: "spec-export"
version: "1.0.0"
title: "스펙 내보내기"
title_en: "Spec Export"
tier: "core"
status: draft
priority: high
created_at: "2025-12-24"
updated_at: "2026-01-26"

# 자동화용 요구사항 테이블
requirements:
  functional:
    - { id: G-SFR-EXPORT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-EXPORT-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-EXPORT-003, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-EXPORT-004, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-EXPORT-010, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-EXPORT-011, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-EXPORT-020, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-EXPORT-021, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-EXPORT-030, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-EXPORT-031, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-EXPORT-040, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-EXPORT-041, tier: Product, priority: MAY, status: pending }
  performance:
    - { id: G-PER-EXPORT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-PER-EXPORT-002, tier: Core, priority: SHOULD, status: pending }
  constraint:
    - { id: G-COR-CONST-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-COR-COMPAT-001, tier: MVP, priority: MUST, status: pending }
  user_experience:
    - { id: G-USR-BRAND-001, tier: MVP, priority: MUST, status: pending }
  data:
    - { id: G-DAR-HTML-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-DAR-HTML-002, tier: MVP, priority: MUST, status: pending }

# 메타데이터
tags: ["export", "html", "pdf", "json", "template"]
estimation:
  complexity: "medium"
  scope: "medium"
quality_gates:
  test_coverage: 80
  lint_pass: true
related_files:
  - "src/core/export/"
---

## 1. 개요

### 1.1 배경

스펙 문서를 팀원, 이해관계자, 외부 시스템과 공유하기 위해 다양한 형식으로 변환 필요.

### 1.2 목표

- HTML, PDF, JSON 내보내기
- 일괄 내보내기
- 테마 및 템플릿 지원

---

## 2. 기능 요구사항 (G-SFR-*)

### 2.1 HTML 내보내기

🟢 **[G-SFR-EXPORT-001]** MVP
WHEN `--format html` 옵션이 지정되면, 시스템은 **MUST** 스펙을 단일 HTML 파일로 내보내야 한다

🟢 **[G-SFR-EXPORT-002]** MVP
WHEN HTML로 내보내면, 시스템은 **MUST** 목차(TOC)를 자동 생성해야 한다

🔵 **[G-SFR-EXPORT-003]** Core+
WHEN 코드 블록이 있으면, 시스템은 **SHOULD** 구문 강조를 적용해야 한다

🔵 **[G-SFR-EXPORT-004]** Core+
WHEN Mermaid 코드 블록이 있으면, 시스템은 **SHOULD** 다이어그램을 렌더링해야 한다

### 2.2 PDF 내보내기

🔵 **[G-SFR-EXPORT-010]** Core+
WHEN `--format pdf` 옵션이 지정되면, 시스템은 **MUST** 스펙을 PDF 파일로 내보내야 한다

🔵 **[G-SFR-EXPORT-011]** Core+
WHEN PDF로 내보내면, 시스템은 **SHOULD** 페이지 번호와 헤더/푸터를 포함해야 한다

### 2.3 JSON 내보내기

🟢 **[G-SFR-EXPORT-020]** MVP
WHEN `--format json` 옵션이 지정되면, 시스템은 **MUST** 스펙을 구조화된 JSON으로 내보내야 한다

🟢 **[G-SFR-EXPORT-021]** MVP
WHEN JSON으로 내보내면, 시스템은 **MUST** 요구사항, 시나리오를 별도 필드로 파싱해야 한다

### 2.4 일괄 내보내기

🔵 **[G-SFR-EXPORT-030]** Core+
WHEN `--all` 옵션이 지정되면, 시스템은 **MUST** 전체 스펙을 하나의 문서로 병합해야 한다

🔵 **[G-SFR-EXPORT-031]** Core+
WHEN 특정 스펙만 지정되면, 시스템은 **SHOULD** 해당 스펙만 내보내야 한다

### 2.5 테마/템플릿

🔵 **[G-SFR-EXPORT-040]** Core+
WHEN `--theme dark` 옵션이 지정되면, 시스템은 **SHOULD** 다크 테마를 적용해야 한다

🟡 **[G-SFR-EXPORT-041]** Product+
WHEN `--template` 옵션이 지정되면, 시스템은 **MAY** 커스텀 템플릿을 적용할 수 있다

---

## 3. 성능 요구사항 (G-PER-*)

### 3.1 성능

🟢 **[G-PER-EXPORT-001]** MVP
시스템은 **MUST** 단일 스펙 HTML 생성을 500ms 이내에 완료해야 한다

🔵 **[G-PER-EXPORT-002]** Core+
시스템은 **SHOULD** 10개 스펙 배치 생성을 5초 이내에 완료해야 한다

---

## 4. 제약 요구사항 (G-COR-*)

### 4.1 헌법 준수 (필수)

🟢 **[G-COR-CONST-001]** MVP
시스템은 **MUST** GIDO 헌법 v2.3의 모든 CRITICAL 규칙을 준수해야 한다

### 4.2 호환성

🟢 **[G-COR-COMPAT-001]** MVP
시스템은 **MUST** Chrome, Firefox, Safari, Edge에서 정상 렌더링되어야 한다

---

## 5. 사용자경험 요구사항 (G-USR-*)

### 5.1 브랜딩

🟢 **[G-USR-BRAND-001]** MVP
시스템은 **MUST** GIDO 브랜딩을 HTML 푸터에 포함해야 한다

---

## 6. 데이터 요구사항 (G-DAR-*)

### 6.1 출력 구조

🟢 **[G-DAR-HTML-001]** MVP
시스템은 **MUST** HTML5 DOCTYPE으로 출력해야 한다

🟢 **[G-DAR-HTML-002]** MVP
시스템은 **MUST** UTF-8 인코딩을 사용해야 한다

---

## 7. 수락 기준

### 🟢 MVP 티어
- [ ] `gido export feature --format html` 실행 시 HTML 생성
- [ ] `gido export feature --format json` 실행 시 JSON 생성
- [ ] HTML 생성 500ms 이내
- [ ] 주요 브라우저 호환

### 🔵 Core 티어
- [ ] `gido export --all --format pdf` 실행 시 전체 PDF 생성
- [ ] Mermaid 다이어그램 렌더링
- [ ] 다크 테마 지원

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2025-12-24 | SDD 형식에서 GIDO G-* 형식으로 변환 | GIDO |
| 1.1.0 | 2026-01-25 | 12-카테고리, 4-티어 형식으로 변환 | GIDO |
