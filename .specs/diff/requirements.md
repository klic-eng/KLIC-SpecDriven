# Diff - 스펙 변경사항 시각화

## 메타데이터

| 항목 | 값 |
|------|-----|
| SPEC ID | diff |
| 버전 | 1.0.0 |
| 상태 | Approved |
| 우선순위 | High |
| 생성일 | 2025-12-24 |
| 관련 파일 | `src/core/diff/` |

---

## 1. 개요

### 1.1 배경

Git diff와 유사하게 스펙 파일의 변경사항을 시각적으로 표시하되, 스펙 구조를 인식하여 의미 있는 차이를 표시해야 함.

### 1.2 목표

- Git 기반 스펙 변경 비교
- 구조적 diff (요구사항, 시나리오)
- RFC 2119 키워드 변경 강조

---

## 2. 기능 요구사항 (G-FUN-*)

### 2.1 Git 기반 Diff

**G-FUN-DIFF-001**: WHEN Git 커밋이 지정되면
THE SYSTEM SHALL 두 커밋 간 스펙 변경을 비교해야 한다 (MUST)

**G-FUN-DIFF-002**: WHEN `--staged` 옵션이 지정되면
THE SYSTEM SHALL 스테이징된 변경을 비교해야 한다 (MUST)

**G-FUN-DIFF-003**: WHEN 옵션 없이 실행하면
THE SYSTEM SHALL 작업 디렉토리 변경을 비교해야 한다 (MUST)

### 2.2 구조적 Diff

**G-FUN-DIFF-010**: WHEN 스펙 파일이 변경되면
THE SYSTEM SHALL 요구사항(G-*) 추가/수정/삭제를 감지해야 한다 (MUST)

**G-FUN-DIFF-011**: WHEN 시나리오가 변경되면
THE SYSTEM SHALL GIVEN-WHEN-THEN 변경을 감지해야 한다 (MUST)

**G-FUN-DIFF-012**: WHEN RFC 2119 키워드가 변경되면
THE SYSTEM SHALL 키워드 변경을 강조해야 한다 (SHOULD)

### 2.3 출력 형식

**G-FUN-DIFF-020**: WHEN 터미널에서 실행하면
THE SYSTEM SHALL 컬러 diff를 출력해야 한다 (MUST)

**G-FUN-DIFF-021**: WHEN 변경사항이 있으면
THE SYSTEM SHALL 추가(+), 삭제(-), 수정(~)을 구분해야 한다 (MUST)

**G-FUN-DIFF-022**: WHEN `--stat` 옵션이 지정되면
THE SYSTEM SHALL 요약 통계를 출력해야 한다 (MUST)

### 2.4 비교 대상

**G-FUN-DIFF-030**: WHEN 브랜치가 지정되면
THE SYSTEM SHALL 브랜치 간 비교를 지원해야 한다 (MUST)

**G-FUN-DIFF-031**: WHEN `--spec` 옵션이 지정되면
THE SYSTEM SHALL 특정 스펙만 비교해야 한다 (SHOULD)

---

## 3. 운영/품질 요구사항 (G-OPS-*)

### 3.1 성능

**G-OPS-PERF-001**: THE SYSTEM SHALL 100개 스펙 변경을 5초 이내에 분석해야 한다 (SHOULD)

---

## 4. 데이터 요구사항 (G-DAT-*)

### 4.1 Diff 구조

**G-DAT-DIFF-001**: THE SYSTEM SHALL 다음 구조로 diff를 표현해야 한다 (MUST):
```json
{
  "file": "string",
  "requirements": [{"id": "G-FUN-*", "type": "added|modified|removed"}],
  "keywordChanges": [{"reqId": "G-*", "before": "SHOULD", "after": "MUST"}]
}
```

---

## 5. 수락 기준

- [ ] `gido diff` 실행 시 작업 디렉토리 변경 표시
- [ ] `gido diff --stat` 실행 시 통계 요약 표시
- [ ] RFC 2119 키워드 변경 시 강조 표시

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2025-12-24 | SDD 형식에서 GIDO G-* 형식으로 변환 | GIDO |
