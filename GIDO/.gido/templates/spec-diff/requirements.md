# Diff - 스펙 변경사항 시각화

---
spec_id: "spec-diff"
version: "1.0.0"
title: "스펙 변경사항 시각화"
title_en: "Spec Diff Visualization"
tier: "core"
status: draft
priority: high
created_at: "2025-12-24"
updated_at: "2026-01-26"

# 자동화용 요구사항 테이블
requirements:
  functional:
    - { id: G-SFR-DIFF-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-DIFF-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-DIFF-003, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-DIFF-010, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-DIFF-011, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-DIFF-012, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-DIFF-020, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-DIFF-021, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-DIFF-022, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-DIFF-030, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-DIFF-031, tier: Core, priority: SHOULD, status: pending }
  performance:
    - { id: G-PER-DIFF-001, tier: Core, priority: SHOULD, status: pending }
  data:
    - { id: G-DAR-DIFF-001, tier: MVP, priority: MUST, status: pending }
  constraint:
    - { id: G-COR-CONST-001, tier: MVP, priority: MUST, status: pending }

# 메타데이터
tags: ["diff", "git", "visualization", "change-tracking"]
estimation:
  complexity: "medium"
  scope: "medium"
quality_gates:
  test_coverage: 80
  lint_pass: true
related_files:
  - "src/core/diff/"
---

## 1. 개요

### 1.1 배경

Git diff와 유사하게 스펙 파일의 변경사항을 시각적으로 표시하되, 스펙 구조를 인식하여 의미 있는 차이를 표시해야 함.

### 1.2 목표

- Git 기반 스펙 변경 비교
- 구조적 diff (요구사항, 시나리오)
- RFC 2119 키워드 변경 강조

---

## 2. 기능 요구사항 (G-SFR-*)

### 2.1 Git 기반 Diff

🟢 **[G-SFR-DIFF-001]** MVP
WHEN Git 커밋이 지정되면, 시스템은 **MUST** 두 커밋 간 스펙 변경을 비교해야 한다

🟢 **[G-SFR-DIFF-002]** MVP
WHEN `--staged` 옵션이 지정되면, 시스템은 **MUST** 스테이징된 변경을 비교해야 한다

🟢 **[G-SFR-DIFF-003]** MVP
WHEN 옵션 없이 실행하면, 시스템은 **MUST** 작업 디렉토리 변경을 비교해야 한다

### 2.2 구조적 Diff

🟢 **[G-SFR-DIFF-010]** MVP
WHEN 스펙 파일이 변경되면, 시스템은 **MUST** 요구사항(G-*) 추가/수정/삭제를 감지해야 한다

🔵 **[G-SFR-DIFF-011]** Core+
WHEN 시나리오가 변경되면, 시스템은 **MUST** GIVEN-WHEN-THEN 변경을 감지해야 한다

🔵 **[G-SFR-DIFF-012]** Core+
WHEN RFC 2119 키워드가 변경되면, 시스템은 **SHOULD** 키워드 변경을 강조해야 한다

### 2.3 출력 형식

🟢 **[G-SFR-DIFF-020]** MVP
WHEN 터미널에서 실행하면, 시스템은 **MUST** 컬러 diff를 출력해야 한다

🟢 **[G-SFR-DIFF-021]** MVP
WHEN 변경사항이 있으면, 시스템은 **MUST** 추가(+), 삭제(-), 수정(~)을 구분해야 한다

🔵 **[G-SFR-DIFF-022]** Core+
WHEN `--stat` 옵션이 지정되면, 시스템은 **MUST** 요약 통계를 출력해야 한다

### 2.4 비교 대상

🔵 **[G-SFR-DIFF-030]** Core+
WHEN 브랜치가 지정되면, 시스템은 **MUST** 브랜치 간 비교를 지원해야 한다

🔵 **[G-SFR-DIFF-031]** Core+
WHEN `--spec` 옵션이 지정되면, 시스템은 **SHOULD** 특정 스펙만 비교해야 한다

---

## 3. 성능 요구사항 (G-PER-*)

### 3.1 성능

🔵 **[G-PER-DIFF-001]** Core+
시스템은 **SHOULD** 100개 스펙 변경을 5초 이내에 분석해야 한다

---

## 4. 데이터 요구사항 (G-DAR-*)

### 4.1 Diff 구조

🟢 **[G-DAR-DIFF-001]** MVP
시스템은 **MUST** 다음 구조로 diff를 표현해야 한다:
```json
{
  "file": "string",
  "requirements": [{"id": "G-SFR-*", "type": "added|modified|removed"}],
  "keywordChanges": [{"reqId": "G-*", "before": "SHOULD", "after": "MUST"}]
}
```

---

## 5. 제약 요구사항 (G-COR-*)

### 5.1 헌법 준수 (필수)

🟢 **[G-COR-CONST-001]** MVP
시스템은 **MUST** GIDO 헌법 v2.3의 모든 CRITICAL 규칙을 준수해야 한다

---

## 6. 수락 기준

### 🟢 MVP 티어
- [ ] `gido diff` 실행 시 작업 디렉토리 변경 표시
- [ ] 요구사항 추가/수정/삭제 감지
- [ ] 컬러 diff 출력

### 🔵 Core 티어
- [ ] `gido diff --stat` 실행 시 통계 요약 표시
- [ ] RFC 2119 키워드 변경 시 강조 표시
- [ ] 브랜치 간 비교 지원

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2025-12-24 | SDD 형식에서 GIDO G-* 형식으로 변환 | GIDO |
| 1.1.0 | 2026-01-25 | 12-카테고리, 4-티어 형식으로 변환 | GIDO |
| 1.2.0 | 2026-01-25 | 헌법 준수 요구사항 추가 (G-COR-CONST) | GIDO |
