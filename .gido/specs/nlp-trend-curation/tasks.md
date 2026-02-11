---
template: gido/tasks
version: 1.0.0
format: tiered
description: NLP 기반 트렌드 큐레이션 플랫폼 구현 작업
---

# NLP 기반 실시간 트렌드 큐레이션 & 얼리 시그널 플랫폼 Tasks

> Spec: nlp-trend-curation
> Version: 1.0.0
> Created: 2026-02-10

## Progress Summary

| Tier | Total | Done | Progress |
|------|-------|------|----------|
| MVP | 18 | 0 | 0% |
| Core | 6 | 0 | 0% |
| Product | 2 | 0 | 0% |
| RFP | 0 | 0 | 0% |
| **Total** | **26** | **0** | **0%** |

---

## MVP Tier

> Minimum Viable Product - 해커톤 목표

### 1. Project Setup

- [ ] **1.1** Backend 프로젝트 구성
  - Requirements: G-COR-CONST-001, G-COR-CONST-003
  - Est: 1h
  - Deps: None
  - Tech: Python 3.11, FastAPI, Poetry
  - TDD: tests/test_setup.py 작성

- [ ] **1.2** Frontend 프로젝트 구성
  - Requirements: G-COR-CONST-001
  - Est: 1h
  - Deps: 1.1
  - Tech: React 19, Vite, TypeScript
  - TDD: 기본 렌더링 테스트

- [ ] **1.3** 데이터베이스 스키마 생성
  - Requirements: G-SFR-DATA-002, G-DAR-STOR-001
  - Est: 2h
  - Deps: 1.1
  - Tech: PostgreSQL 16, migrations
  - TDD: schema validation 테스트

### 2. Data Collection

- [ ] **2.1** ToyMaster.kr 크롤러 구현
  - Requirements: G-SFR-DATA-001, G-SFR-DATA-002
  - Est: 4h
  - Deps: 1.3
  - Tech: BeautifulSoup4, aiohttp
  - TDD: 크롤링 결과 검증 테스트

- [ ] **2.2** 중복 리뷰 제거 로직
  - Requirements: G-SFR-DATA-002
  - Est: 1h
  - Deps: 2.1
  - TDD: 중복 탐지 테스트

- [ ] **2.3** 크롤링 스케줄러
  - Requirements: G-SFR-DATA-001, G-SNR-PERF-002
  - Est: 2h
  - Deps: 2.1
  - Tech: APScheduler
  - TDD: 스케줄링 동작 테스트

### 3. Ad Filtering

- [ ] **3.1** 협찬 키워드 탐지
  - Requirements: G-SFR-FILTER-001
  - Est: 2h
  - Deps: 2.1
  - Tech: regex, keyword matching
  - TDD: 키워드 탐지 테스트

- [ ] **3.2** 실구매 키워드 탐지
  - Requirements: G-SFR-FILTER-002
  - Est: 1h
  - Deps: 2.1
  - TDD: 신뢰 태그 부착 테스트

- [ ] **3.3** 신뢰도 점수 계산
  - Requirements: G-SFR-FILTER-003
  - Est: 1h
  - Deps: 3.1, 3.2
  - TDD: 점수 계산 검증 테스트

### 4. Sentiment Analysis

- [ ] **4.1** KoBERT 모델 통합
  - Requirements: G-SFR-NLP-001
  - Est: 4h
  - Deps: 1.1
  - Tech: transformers, torch
  - TDD: 감성 분석 테스트

- [ ] **4.2** 호감도 산출
  - Requirements: G-SFR-NLP-002
  - Est: 1h
  - Deps: 4.1
  - TDD: 점수 변환 테스트

- [ ] **4.3** 텍스트 정규화
  - Requirements: G-SFR-NLP-003
  - Est: 1h
  - Deps: 4.1
  - TDD: 이모지/특수문자 처리 테스트

### 5. Trend Scoring

- [ ] **5.1** 트렌드 스코어 계산
  - Requirements: G-SFR-SCORE-001
  - Est: 2h
  - Deps: 3.3, 4.2
  - Tech: scoring algorithm
  - TDD: 스코어 계산 검증 테스트

- [ ] **5.2** 실시간 랭킹 생성
  - Requirements: G-SFR-SCORE-002
  - Est: 2h
  - Deps: 5.1
  - Tech: sorting, JSON API
  - TDD: 랭킹 순서 테스트

- [ ] **5.3** Redis 캐싱
  - Requirements: G-SNR-PERF-001, G-SNR-PERF-002
  - Est: 1h
  - Deps: 5.2
  - Tech: Redis, TTL
  - TDD: 캐시 hit/miss 테스트

### 6. Frontend UI

- [ ] **6.1** 랭킹 페이지 구현
  - Requirements: G-SFR-UI-001, G-UIR-001
  - Est: 4h
  - Deps: 1.2, 5.3
  - Tech: React, Tailwind
  - TDD: 컴포넌트 렌더링 테스트

- [ ] **6.2** 성별/연령 필터
  - Requirements: G-SFR-UI-002
  - Est: 2h
  - Deps: 6.1
  - TDD: 필터 동작 테스트

- [ ] **6.3** 제휴 링크 연결
  - Requirements: G-SFR-UI-003, G-SFR-REV-001
  - Est: 1h
  - Deps: 6.1
  - Tech: Coupang Partners API
  - TDD: 링크 생성 테스트

### 7. API & Security

- [ ] **7.1** REST API 엔드포인트
  - Requirements: G-BIR-API-001, G-BIR-API-002, G-BIR-API-003
  - Est: 3h
  - Deps: 1.1, 5.3
  - Tech: FastAPI, Pydantic
  - TDD: API 통합 테스트

- [ ] **7.2** Rate Limiting
  - Requirements: G-SNR-SEC-001
  - Est: 1h
  - Deps: 7.1
  - Tech: slowapi
  - TDD: rate limit 테스트

- [ ] **7.3** HTTPS 보안
  - Requirements: G-SNR-SEC-002, G-SNR-SEC-003
  - Est: 1h
  - Deps: 7.1
  - Tech: TLS 1.3

---

## Core Tier

> 1차 릴리스 - 안정화

### 8. Reliability

- [ ] **8.1** 크롤링 재시도 정책
  - Requirements: G-SFR-DATA-003
  - Est: 2h
  - Deps: MVP complete
  - Tech: tenacity, exponential backoff
  - TDD: 재시도 동작 테스트

- [ ] **8.2** 얼리 시그널 탐지
  - Requirements: G-SFR-SCORE-003
  - Est: 3h
  - Deps: MVP complete
  - Tech: 시계열 분석
  - TDD: 급상승 탐지 테스트

- [ ] **8.3** DB 장애 복구
  - Requirements: G-SNR-REL-002
  - Est: 2h
  - Deps: MVP complete
  - Tech: connection pooling, health check

### 9. Performance

- [ ] **9.1** 감성 분석 최적화
  - Requirements: G-SNR-PERF-003
  - Est: 3h
  - Deps: MVP complete
  - Tech: batching, GPU acceleration
  - TDD: 100ms 목표 달성 테스트

### 10. UI Enhancement

- [ ] **10.1** 얼리 시그널 표시
  - Requirements: G-UIR-002
  - Est: 2h
  - Deps: 8.2
  - Tech: 🔥 아이콘, 애니메이션

- [ ] **10.2** 반응형 디자인
  - Requirements: G-UIR-001
  - Est: 2h
  - Deps: MVP complete
  - Tech: Tailwind responsive classes

### 11. Affiliate

- [ ] **11.1** 수수료 수익 기록
  - Requirements: G-SFR-REV-002
  - Est: 3h
  - Deps: MVP complete
  - Tech: webhook, revenue tracking

---

## Product Tier

> 확장 기능

### 12. Scalability

- [ ] **12.1** 수평 확장 지원
  - Requirements: G-SNR-SCL-001
  - Est: 4h
  - Deps: Core complete
  - Tech: Docker, Kubernetes

- [ ] **12.2** 멀티 카테고리 확장
  - Requirements: G-SNR-SCL-002
  - Est: 3h
  - Deps: Core complete
  - Tech: category abstraction

---

## Task Dependencies

```
1.1 ──▶ 1.2 ──┐
             │
1.3 ────────┘
  │
  ▼
2.1 ──▶ 2.2 ──▶ 2.3 ──┐
  │                   │
  ▼                   ▼
3.1 ──▶ 3.2 ──▶ 3.3   │
  │                   │
4.1 ──▶ 4.2 ──▶ 4.3   │
  │                   │
  └─────────▶ 5.1 ──▶ 5.2 ──▶ 5.3 ──┐
                              │
                              ▼
                         6.1 ◀─┐
                         │     │
                         ▼     │
                       6.2     │
                       6.3 ────┘
                         │
                         ▼
                       7.1 ──▶ 7.2 ──▶ 7.3
```

---

## TDD Checklist

For each implementation task:

1. [ ] Read requirement from `requirements.md`
2. [ ] Write failing test (RED)
3. [ ] Write minimum code to pass (GREEN)
4. [ ] Refactor if needed (REFACTOR)
5. [ ] Verify 80%+ coverage
6. [ ] Update task status

---

## Blockers & Risks

| Issue | Impact | Mitigation | Status |
|-------|--------|------------|--------|
| ToyMaster.kr 크롤링 차단 | HIGH | robots.txt 확인, user-agent 설정 | TODO |
| KoBERT 모델 로딩 시간 | MEDIUM | 모델 워밍업, lazy loading | TODO |
| 쿠팡 파트너스 승인 | CRITICAL | 사전 승인 완료 필요 | TODO |
| 해커톤 시간 부족 | HIGH | MVP 범위 엄격 준수 | TODO |

---

## Work Log

| Date | Task | Status | Notes |
|------|------|--------|-------|
| 2026-02-10 | Initial planning | ✅ | Spec 및 Design 완료 |

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | 2026-02-10 | | Initial tasks - 26 tasks (18 MVP) |
