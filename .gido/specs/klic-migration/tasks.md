---
template: gido/tasks
version: 1.0.0
format: tiered
---

# KLIC Migration Tasks

> Spec: klic-migration
> Version: 1.0.0
> Created: 2026-04-05

## Progress Summary

| Tier | Total | Done | Progress |
|------|-------|------|----------|
| MVP | 18 | 0 | 0% |
| Core | 17 | 0 | 0% |
| Product | 0 | 0 | 0% |
| RFP | 2 | 0 | 0% |
| **Total** | **37** | **0** | **0%** |

---

## MVP Tier

> Minimum Viable Product - Must ship first

### 1. Project Setup & Infrastructure

- [ ] **1.1** 프로젝트 스캐폴딩 (Rust + clap CLI)
  - Requirement: G-ECR-INFRA-001
  - Est: 4h
  - Deps: None

- [ ] **1.2** 데이터베이스 스키마 생성 (jobs, checkpoints, audit_logs)
  - Requirement: G-DAR-KLICMIG-DATA-001, G-DAR-KLICMIG-DATA-002
  - Est: 2h
  - Deps: 1.1

- [ ] **1.3** Docker 컨테이너 설정
  - Requirement: G-ECR-INFRA-001
  - Est: 1h
  - Deps: 1.1

### 2. 데이터 추출 (Extraction)

- [ ] **2.1** DB Extractor 인터페이스 정의
  - Requirement: G-SFR-EXT-001
  - Est: 2h
  - Deps: 1.2
  - TDD: Write test first

- [ ] **2.2** PostgreSQL/MySQL Extractor 구현
  - Requirement: G-SFR-EXT-001
  - Est: 4h
  - Deps: 2.1
  - TDD: Write test first

- [ ] **2.3** Oracle/MS-SQL Extractor 구현
  - Requirement: G-SFR-EXT-001
  - Est: 6h
  - Deps: 2.1
  - TDD: Write test first

- [ ] **2.4** File Extractor 구현 (CSV, JSON, XML)
  - Requirement: G-SFR-EXT-001
  - Est: 4h
  - Deps: 2.1
  - TDD: Write test first

- [ ] **2.5** 배치 처리 구현 (청크 단위)
  - Requirement: G-SFR-EXT-002
  - Est: 3h
  - Deps: 2.2
  - TDD: Write test first

### 2.5. 파일 마이그레이션 (fpsync + fpart)

- [ ] **2.6** fpsync/fpart 래퍼 구현
  - Requirement: G-SFR-FILE-001
  - Est: 4h
  - Deps: 1.1
  - TDD: Write test first

- [ ] **2.7** 파일 청킹 설정 (fpart)
  - Requirement: G-SFR-FILE-001
  - Est: 2h
  - Deps: 2.6
  - TDD: Write test first

- [ ] **2.8** 병렬 rsync 워커 관리
  - Requirement: G-SFR-FILE-001
  - Est: 3h
  - Deps: 2.7
  - TDD: Write test first

- [ ] **2.9** 파일 정합성 검증 (크기/체크섬)
  - Requirement: G-SFR-FILE-002
  - Est: 3h
  - Deps: 2.8
  - TDD: Write test first

### 3. 데이터 변환 (Transformation)

- [ ] **3.1** Transformer 인터페이스 정의
  - Requirement: G-SFR-TRF-001
  - Est: 2h
  - Deps: 1.2
  - TDD: Write test first

- [ ] **3.2** 타입 변환기 구현 (데이터 타입 매핑)
  - Requirement: G-SFR-TRF-001
  - Est: 4h
  - Deps: 3.1
  - TDD: Write test first

### 4. 데이터 적재 (Loading)

- [ ] **4.1** DB Loader 인터페이스 정의
  - Requirement: G-SFR-LOD-001
  - Est: 2h
  - Deps: 1.2
  - TDD: Write test first

- [ ] **4.2** PostgreSQL/MySQL Loader 구현
  - Requirement: G-SFR-LOD-001
  - Est: 4h
  - Deps: 4.1
  - TDD: Write test first

- [ ] **4.3** Oracle/MS-SQL Loader 구현
  - Requirement: G-SFR-LOD-001
  - Est: 6h
  - Deps: 4.1
  - TDD: Write test first

### 5. CLI & 기본 기능

- [ ] **5.1** CLI 기본 구조 (init, run, status)
  - Requirement: G-SIR-CLI-001
  - Est: 4h
  - Deps: 1.1

- [ ] **5.2** 진행 상황 추적 (progress tracking)
  - Requirement: G-DAR-MIG-001
  - Est: 3h
  - Deps: 5.1
  - TDD: Write test first

---

## Core Tier

> Essential features for production use

### 6. 무중단 마이그레이션 (CDC)

- [ ] **6.1** Debezium Connector 설정
  - Requirement: G-SFR-ZDT-002
  - Est: 4h
  - Deps: MVP complete
  - TDD: Write test first

- [ ] **6.2** Kafka Consumer 구현 (Rust rdkafka)
  - Requirement: G-SFR-ZDT-002
  - Est: 4h
  - Deps: 6.1
  - TDD: Write test first

- [ ] **6.3** 실시간 동기화 워커
  - Requirement: G-SFR-ZDT-002
  - Est: 6h
  - Deps: 6.2
  - TDD: Write test first

- [ ] **6.4** 서비스 영향 최소화 검증
  - Requirement: G-SFR-ZDT-001, G-PER-KLICMIG-RES-001
  - Est: 4h
  - Deps: 6.3
  - TDD: Write test first

### 7. 정합성 검증

- [ ] **7.1** 행 수 검증기
  - Requirement: G-SFR-VAL-001
  - Est: 2h
  - Deps: MVP complete
  - TDD: Write test first

- [ ] **7.2** 체크섬 검증기
  - Requirement: G-SFR-VAL-001
  - Est: 3h
  - Deps: 7.1
  - TDD: Write test first

- [ ] **7.3** 자동 롤백 기능
  - Requirement: G-SFR-VAL-002
  - Est: 4h
  - Deps: 7.1, 7.2
  - TDD: Write test first

### 8. 사용자 정의 변환

- [ ] **8.1** JavaScript 변환 스크립트 실행
  - Requirement: G-SFR-TRF-002
  - Est: 6h
  - Deps: 3.2
  - TDD: Write test first

- [ ] **8.2** 변환 규칙 버전 관리
  - Requirement: G-SFR-TRF-002
  - Est: 3h
  - Deps: 8.1
  - TDD: Write test first

### 9. 장애 복구

- [ ] **9.1** 체크포인트 저장/복원
  - Requirement: G-QUR-KLICMIG-REL-001
  - Est: 4h
  - Deps: 5.2
  - TDD: Write test first

- [ ] **9.2** 실패 레코드 재시도
  - Requirement: G-SFR-LOD-002
  - Est: 3h
  - Deps: 9.1
  - TDD: Write test first

### 10. Dashboard (React + TypeScript) - Core

- [ ] **10.1** React 프로젝트 스캐폴딩 (Vite + Tailwind)
  - Requirement: G-SIR-KLICMIG-UI-001
  - Est: 4h
  - Deps: 5.1

- [ ] **10.2** 대시보드 기본 레이아웃
  - Requirement: G-SIR-KLICMIG-UI-001
  - Est: 4h
  - Deps: 10.1

- [ ] **10.3** 실시간 진행률 표시 (WebSocket)
  - Requirement: G-SIR-KLICMIG-UI-001
  - Est: 6h
  - Deps: 10.2

- [ ] **10.4** 에러 로그 조회 UI
  - Requirement: G-SIR-KLICMIG-UI-001
  - Est: 4h
  - Deps: 10.2

- [ ] **10.5** 성능 메트릭 시각화 (Chart.js/Recharts)
  - Requirement: G-SIR-KLICMIG-UI-001
  - Est: 6h
  - Deps: 10.2

- [ ] **10.6** 마이그레이션 제어 (시작/일시정지/롤백)
  - Requirement: G-SIR-KLICMIG-UI-001
  - Est: 4h
  - Deps: 10.2

---

## Product Tier

> Polish and user experience

(예약됨)

---

## RFP Tier (Future)

> Request for Proposal - Future consideration

### 11. 고급 기능

- [ ] **11.1** 수평 확장 (워커 노드 추가)
  - Requirement: G-ECR-INFRA-002
  - Status: Backlog
  - Priority: Low

- [ ] **11.2** Python 변환 스크립트 지원
  - Requirement: G-SFR-TRF-002
  - Status: Backlog
  - Priority: Low

---

## Task Dependencies

```
1.1 ──▶ 1.2 ──▶ 1.3
   │         │
   │         └──▶ 2.1 ──▶ 2.2 ──▶ 2.5
   │                │
   │                ├──▶ 2.3
   │                │
   │                └──▶ 2.4
   │
   ├──▶ 2.6 ──▶ 2.7 ──▶ 2.8 ──▶ 2.9  (파일 마이그레이션)
   │
   └──▶ 5.1 ──▶ 5.2 ──▶ 9.1 ──▶ 9.2

1.2 ──▶ 3.1 ──▶ 3.2 ──▶ 8.1 ──▶ 8.2
   │
   └──▶ 4.1 ──▶ 4.2
              │
              └──▶ 4.3

MVP Complete ──▶ 6.1 ──▶ 6.2 ──▶ 6.3 ──▶ 6.4
             │
             ├──▶ 7.1 ──▶ 7.2 ──▶ 7.3
             │
             └──▶ 10.1 ──▶ 10.2 ──▶ 10.3, 10.4, 10.5, 10.6 (Dashboard)
```

---

## TDD Checklist

For each implementation task:

1. [ ] Read requirement from requirements.md
2. [ ] Write failing test (RED)
3. [ ] Write minimum code to pass (GREEN)
4. [ ] Refactor if needed (REFACTOR)
5. [ ] Update task status

---

## Blockers & Risks

| Issue | Impact | Mitigation | Status |
|-------|--------|------------|--------|
| Oracle/MS-SQL 드라이버 라이선스 | High | 오픈소스 대안 검토 (oracle, tiberius) | Open |
| 1TB+ 파일 전송 성능 | High | 청크 전송 + 압축 적용 | Open |
| CDC 구현 복잡도 | Medium | Debezium vs Custom 검토 | Open |

---

## Work Log

| Date | Task | Status | Notes |
|------|------|--------|-------|
| 2026-04-05 | Initial planning | 🟢 | 스펙 생성 완료 |

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | 2026-04-05 | | Initial tasks |
