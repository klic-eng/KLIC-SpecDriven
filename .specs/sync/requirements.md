# Sync - 스펙-코드 동기화 검증

## 메타데이터

| 항목 | 값 |
|------|-----|
| SPEC ID | sync |
| 버전 | 1.0.0 |
| 상태 | Approved |
| 우선순위 | High |
| 생성일 | 2025-12-24 |
| 관련 파일 | `src/core/sync/` |

---

## 1. 개요

### 1.1 배경

스펙 문서와 실제 구현 코드 간의 동기화 상태를 검증하는 기능이 필요함.

### 1.2 목표

- 스펙 요구사항과 코드 매핑
- 동기화율 계산 및 보고
- CI 통합 지원

---

## 2. 기능 요구사항 (G-FUN-*)

### 2.1 스펙-코드 매핑 분석

**G-FUN-SYNC-001**: WHEN 스펙 파일과 소스 코드가 존재하면
THE SYSTEM SHALL 스펙의 요구사항 ID와 코드의 주석/테스트를 매핑해야 한다 (MUST)

**G-FUN-SYNC-002**: WHEN 코드에 `@spec G-*` 주석이 있으면
THE SYSTEM SHALL 해당 주석을 인식하고 매핑해야 한다 (MUST)

**G-FUN-SYNC-003**: WHEN 테스트에 `it('G-FUN-*: ...')` 형식이 있으면
THE SYSTEM SHALL 해당 패턴을 인식해야 한다 (SHOULD)

### 2.2 동기화 상태 보고

**G-FUN-SYNC-010**: WHEN `gido sync` 명령을 실행하면
THE SYSTEM SHALL 구현된 요구사항 목록을 표시해야 한다 (MUST)

**G-FUN-SYNC-011**: WHEN `gido sync` 명령을 실행하면
THE SYSTEM SHALL 미구현 요구사항 목록을 표시해야 한다 (MUST)

**G-FUN-SYNC-012**: WHEN 스펙에 없는 코드가 발견되면
THE SYSTEM SHALL orphan 목록으로 표시해야 한다 (SHOULD)

**G-FUN-SYNC-013**: WHEN 동기화 검사가 완료되면
THE SYSTEM SHALL 동기화율(%)을 계산하여 표시해야 한다 (MUST)

### 2.3 출력 형식

**G-FUN-SYNC-020**: WHEN 터미널에서 실행하면
THE SYSTEM SHALL 컬러 출력을 지원해야 한다 (MUST)

**G-FUN-SYNC-021**: WHEN `--json` 옵션이 지정되면
THE SYSTEM SHALL JSON 형식으로 출력해야 한다 (MUST)

**G-FUN-SYNC-022**: WHEN `--markdown` 옵션이 지정되면
THE SYSTEM SHALL 마크다운 리포트를 생성할 수 있다 (MAY)

### 2.4 필터링

**G-FUN-SYNC-030**: WHEN 특정 스펙 ID가 지정되면
THE SYSTEM SHALL 해당 스펙만 검증해야 한다 (MUST)

**G-FUN-SYNC-031**: WHEN `--src` 옵션이 지정되면
THE SYSTEM SHALL 해당 디렉토리만 스캔해야 한다 (SHOULD)

---

## 3. 운영/품질 요구사항 (G-OPS-*)

### 3.1 CI 통합

**G-OPS-CI-001**: WHEN `--ci` 옵션으로 실행하면
THE SYSTEM SHALL 동기화율이 임계값 미만이면 실패해야 한다 (MUST)

**G-OPS-CI-002**: WHEN `--threshold` 옵션이 지정되면
THE SYSTEM SHALL 해당 값을 임계값으로 사용해야 한다 (MUST)

### 3.2 성능

**G-OPS-PERF-001**: THE SYSTEM SHALL 1000개 요구사항을 10초 이내에 검사해야 한다 (SHOULD)

---

## 4. 데이터 요구사항 (G-DAT-*)

### 4.1 출력 구조

**G-DAT-OUT-001**: THE SYSTEM SHALL 다음 구조로 결과를 저장해야 한다 (MUST):
```json
{
  "specs": [],
  "requirements": [],
  "syncRate": 80,
  "implemented": [],
  "missing": [],
  "orphans": []
}
```

---

## 5. 수락 기준

- [ ] `gido sync` 실행 시 동기화율 표시
- [ ] `gido sync --json` 실행 시 JSON 출력
- [ ] `gido sync --ci --threshold 80` 실행 시 80% 미만이면 실패
- [ ] `@spec G-FUN-*` 주석 인식

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2025-12-24 | SDD 형식에서 GIDO G-* 형식으로 변환 | GIDO |
