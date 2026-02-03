# Sync - 스펙-코드 동기화 검증

---
spec_id: "spec-sync"
version: "1.3.0"
title: "스펙-코드 동기화 검증"
title_en: "Spec-Code Synchronization Verification"
tier: "core"
status: draft
priority: high
created_at: "2025-12-24"
updated_at: "2026-01-26"

# 자동화용 요구사항 테이블
requirements:
  functional:
    - { id: G-SFR-SYNC-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-SYNC-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-SYNC-003, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-SYNC-010, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-SYNC-011, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-SYNC-012, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-SYNC-013, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-SYNC-020, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-SYNC-021, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-SYNC-022, tier: Product, priority: MAY, status: pending }
    - { id: G-SFR-SYNC-030, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-SYNC-031, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-CONST-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-CONST-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-CONST-003, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-CONST-004, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-CONST-005, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-CONST-006, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-STRUCT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-STRUCT-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-STRUCT-003, tier: Core, priority: SHOULD, status: pending }
  constraint:
    - { id: G-COR-CONST-001, tier: MVP, priority: MUST, status: pending }
  operational:
    - { id: G-OPR-CI-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-OPR-CI-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-OPR-INTEGRITY-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-OPR-INTEGRITY-002, tier: MVP, priority: MUST, status: pending }
  performance:
    - { id: G-PER-SYNC-001, tier: Core, priority: SHOULD, status: pending }
  data:
    - { id: G-DAR-SYNC-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-DAR-CONST-001, tier: MVP, priority: MUST, status: pending }

# 메타데이터
tags: ["sync", "verification", "traceability", "ci", "constitution", "compliance"]
estimation:
  complexity: "medium"
  scope: "medium"
quality_gates:
  test_coverage: 80
  lint_pass: true
related_files:
  - "src/core/sync/"
---

## 1. 개요

### 1.1 배경

스펙 문서와 실제 구현 코드 간의 동기화 상태를 검증하는 기능이 필요함.

### 1.2 목표

- 스펙 요구사항과 코드 매핑
- 동기화율 계산 및 보고
- CI 통합 지원
- **헌법-스펙 동기화 검증** (자동 준수 검사)
- 스펙 구조 유효성 검증

---

## 2. 기능 요구사항 (G-SFR-*)

### 2.1 스펙-코드 매핑 분석

🟢 **[G-SFR-SYNC-001]** MVP
WHEN 스펙 파일과 소스 코드가 존재하면, 시스템은 **MUST** 스펙의 요구사항 ID와 코드의 주석/테스트를 매핑해야 한다

🟢 **[G-SFR-SYNC-002]** MVP
WHEN 코드에 `@spec G-*` 주석이 있으면, 시스템은 **MUST** 해당 주석을 인식하고 매핑해야 한다

🔵 **[G-SFR-SYNC-003]** Core+
WHEN 테스트에 `it('G-SFR-*: ...')` 형식이 있으면, 시스템은 **SHOULD** 해당 패턴을 인식해야 한다

### 2.2 동기화 상태 보고

🟢 **[G-SFR-SYNC-010]** MVP
WHEN `gido sync` 명령을 실행하면, 시스템은 **MUST** 구현된 요구사항 목록을 표시해야 한다

🟢 **[G-SFR-SYNC-011]** MVP
WHEN `gido sync` 명령을 실행하면, 시스템은 **MUST** 미구현 요구사항 목록을 표시해야 한다

🔵 **[G-SFR-SYNC-012]** Core+
WHEN 스펙에 없는 코드가 발견되면, 시스템은 **SHOULD** orphan 목록으로 표시해야 한다

🟢 **[G-SFR-SYNC-013]** MVP
WHEN 동기화 검사가 완료되면, 시스템은 **MUST** 동기화율(%)을 계산하여 표시해야 한다

### 2.3 출력 형식

🟢 **[G-SFR-SYNC-020]** MVP
WHEN 터미널에서 실행하면, 시스템은 **MUST** 컬러 출력을 지원해야 한다

🟢 **[G-SFR-SYNC-021]** MVP
WHEN `--json` 옵션이 지정되면, 시스템은 **MUST** JSON 형식으로 출력해야 한다

🟡 **[G-SFR-SYNC-022]** Product+
WHEN `--markdown` 옵션이 지정되면, 시스템은 **MAY** 마크다운 리포트를 생성할 수 있다

### 2.4 필터링

🟢 **[G-SFR-SYNC-030]** MVP
WHEN 특정 스펙 ID가 지정되면, 시스템은 **MUST** 해당 스펙만 검증해야 한다

🔵 **[G-SFR-SYNC-031]** Core+
WHEN `--src` 옵션이 지정되면, 시스템은 **SHOULD** 해당 디렉토리만 스캔해야 한다

### 2.5 헌법-스펙 동기화 (Constitution Compliance)

🟢 **[G-SFR-CONST-001]** MVP
WHEN `gido sync --constitution` 명령을 실행하면, 시스템은 **MUST** 모든 스펙의 헌법 준수 여부를 검증해야 한다

🟢 **[G-SFR-CONST-002]** MVP
WHEN 스펙에 G-COR-CONST 카테고리가 없으면, 시스템은 **MUST** 위반으로 보고해야 한다

🟢 **[G-SFR-CONST-003]** MVP
WHEN 스펙이 AI 기능을 사용하면 (tags에 "ai", "llm", "prompt" 포함), 시스템은 **MUST** G-SER-AI 요구사항 존재 여부를 검증해야 한다

🔵 **[G-SFR-CONST-004]** Core+
WHEN 스펙이 외부 데이터를 처리하면 (tags에 "external", "api", "user-data" 포함), 시스템은 **SHOULD** G-SER-PII 요구사항 존재 여부를 검증해야 한다

🟢 **[G-SFR-CONST-005]** MVP
WHEN 헌법 검증이 완료되면, 시스템은 **MUST** 헌법 준수율(%)을 별도로 표시해야 한다

🔵 **[G-SFR-CONST-006]** Core+
WHEN `--fix` 옵션이 지정되면, 시스템은 **SHOULD** 누락된 필수 요구사항을 자동 삽입해야 한다

### 2.6 스펙 구조 검증

🟢 **[G-SFR-STRUCT-001]** MVP
WHEN 스펙을 검증하면, 시스템은 **MUST** RFC 2119 키워드(MUST/SHOULD/MAY) 사용 여부를 확인해야 한다

🟢 **[G-SFR-STRUCT-002]** MVP
WHEN 스펙을 검증하면, 시스템은 **MUST** 요구사항 ID 형식(G-XXX-YYY-NNN)을 확인해야 한다

🔵 **[G-SFR-STRUCT-003]** Core+
WHEN 스펙을 검증하면, 시스템은 **SHOULD** 티어 표기(🟢MVP/🔵Core/🟡Product/🔴RFP) 일관성을 확인해야 한다

---

## 3. 제약 요구사항 (G-COR-*)

### 3.1 헌법 준수 (필수)

🟢 **[G-COR-CONST-001]** MVP
시스템은 **MUST** GIDO 헌법 v2.3의 모든 CRITICAL 규칙을 준수해야 한다

---

## 4. 운영 요구사항 (G-OPR-*)

### 4.1 CI 통합

🟢 **[G-OPR-CI-001]** MVP
WHEN `--ci` 옵션으로 실행하면, 시스템은 **MUST** 동기화율이 임계값 미만이면 실패해야 한다

🟢 **[G-OPR-CI-002]** MVP
WHEN `--threshold` 옵션이 지정되면, 시스템은 **MUST** 해당 값을 임계값으로 사용해야 한다

### 4.2 검증 무결성 (헌법 HONEST_006 준수)

🟢 **[G-OPR-INTEGRITY-001]** MVP
시스템은 **MUST** 동기화율을 정확하게 계산하고 허위로 보고하지 않아야 한다

🟢 **[G-OPR-INTEGRITY-002]** MVP
WHEN 요구사항이 누락되면, 시스템은 **MUST** 정확한 누락 목록을 보고해야 한다

---

## 5. 성능 요구사항 (G-PER-*)

### 4.1 성능

🔵 **[G-PER-SYNC-001]** Core+
시스템은 **SHOULD** 1000개 요구사항을 10초 이내에 검사해야 한다

---

## 6. 데이터 요구사항 (G-DAR-*)

### 5.1 출력 구조

🟢 **[G-DAR-SYNC-001]** MVP
시스템은 **MUST** 다음 구조로 결과를 저장해야 한다:
```json
{
  "specs": [],
  "requirements": [],
  "syncRate": 80,
  "implemented": [],
  "missing": [],
  "orphans": [],
  "constitution": {
    "complianceRate": 100,
    "violations": [],
    "warnings": []
  }
}
```

🟢 **[G-DAR-CONST-001]** MVP
시스템은 **MUST** 헌법 위반을 다음 구조로 보고해야 한다:
```json
{
  "specId": "string",
  "violation": "MISSING_G_COR_CONST | MISSING_G_SER_AI | MISSING_G_SER_PII | INVALID_REQ_FORMAT",
  "severity": "critical | high | medium",
  "autoFixable": true
}
```

---

## 7. 수락 기준

### 🟢 MVP 티어
- [ ] `gido sync` 실행 시 동기화율 표시
- [ ] `gido sync --json` 실행 시 JSON 출력
- [ ] `gido sync --ci --threshold 80` 실행 시 80% 미만이면 실패
- [ ] `@spec G-SFR-*` 주석 인식
- [ ] 동기화율 정확성 보장 (G-OPR-INTEGRITY-001)
- [ ] `gido sync --constitution` 실행 시 헌법 준수율 표시
- [ ] G-COR-CONST 누락 스펙 위반 보고
- [ ] AI 사용 스펙의 G-SER-AI 누락 위반 보고

### 🔵 Core 티어
- [ ] orphan 코드 감지
- [ ] 테스트 패턴 인식
- [ ] 특정 디렉토리 스캔
- [ ] `gido sync --fix` 실행 시 누락 요구사항 자동 삽입
- [ ] 티어 표기 일관성 검증

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2025-12-24 | SDD 형식에서 GIDO G-* 형식으로 변환 | GIDO |
| 1.1.0 | 2026-01-25 | 12-카테고리, 4-티어 형식으로 변환 | GIDO |
| 1.2.0 | 2026-01-25 | 헌법 준수 요구사항 추가 (G-COR-CONST, G-OPR-INTEGRITY) | GIDO |
| 1.3.0 | 2026-01-25 | 헌법-스펙 동기화 기능 추가 (G-SFR-CONST-*, G-SFR-STRUCT-*, G-DAR-CONST-*) | GIDO |
