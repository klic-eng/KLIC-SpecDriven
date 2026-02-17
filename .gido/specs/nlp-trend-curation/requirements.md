---
spec_id: "nlp-trend-curation"
version: "1.0.0"
tier: "mvp"
status: "draft"
created: "2026-02-10"
---

# NLP 기반 실시간 트렌드 큐레이션 & 얼리 시그널 플랫폼 요구사항

> Spec: nlp-trend-curation
> Version: 1.0.0
> Created: 2026-02-10
> Status: Draft
> Tagline: "광고성 리뷰는 걷어내고, '진짜 트렌드'만 남깁니다."

## 개요 (Overview)

### 목적 (Purpose)

리뷰 공해(Review Pollution)와 트렌드 시차(Time Lag) 문제를 해결하기 위해, NLP 기반 실시간 트렌드 큐레이션 및 얼리 시그널(Early Signal) 발견 플랫폼을 구축합니다. AI 분석을 통해 신뢰할 수 있는 트렌드 데이터를 제공하고, 수익형 프로덕트로 확장 가능한 B2C/B2B 솔루션을 개발합니다.

### 범위 (Scope)

**포함 (In Scope)**:
- 광고 필터링: 실구매 키워드(#내돈내산)와 협찬 키워드(#제공받아) 대조 분석
- 감성 분석: 리뷰 텍스트의 뉘앙스 분석으로 실제 호감도 측정
- 트렌드 스코어링 & 랭킹: AI 분석 결과를 JSON 형태로 변환하여 실시간 랭킹 산출
- 직관적 프론트엔드: 성별/연령별 버튼 클릭으로 최적 상품 제공 및 구매 링크 연결
- Affiliate Revenue: 쿠팡 파트너스 등 제휴 링크 연결 (3% 수수료 수익)

**제외 (Out of Scope)**:
- B2B Data Solution (Phase 2): 투자 기회 연계, 기업용 데이터 제공
- 멀티 카테고리 확장 (장난감 → 가전, 뷰티, 패션 등)
- SNS 자동화 콘텐츠 생성

### 이해관계자 (Stakeholders)

| 역할 | 이름 | 책임 |
|------|------|----------------|
| Product Owner | | 요구사항 승인, 수익 모델 |
| Tech Lead | | 아키텍처, NLP/ML 설계 |
| Frontend Dev | | UI/UX, 제휴 연동 |
| Backend Dev | | 크롤링, API, 데이터 파이프라인 |
| Data Scientist | | 감성 분석, 스코어링 알고리즘 |

---

## 0. 헌법 준수 (G-COR-CONST)

### 0.1 GIDO 개발 규칙

🟢 **[G-COR-CONST-001]** MVP
WHEN 개발자가 새로운 기능을 구현하면
THE SYSTEM SHALL 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 테스트 파일이 구현 전 생성됨
  - [ ] 테스트가 초기에 실패함 (RED 단계)
  - [ ] K-TDD-001 준수 검증됨

🟢 **[G-COR-CONST-002]** MVP
WHEN 코드가 머지 요청되면
THE SYSTEM SHALL 해당 기능에 대한 테스트 존재 여부를 검증해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 테스트 커버리지 확인됨
  - [ ] K-TDD-002 준수 검증됨
  - [ ] 테스트 없이 머지 차단됨

🟢 **[G-COR-CONST-003]** MVP
WHEN 기능을 구현하면
THE SYSTEM SHALL 이 requirements.md에 명시된 요구사항만 구현해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 각 기능이 요구사항 ID로 추적됨
  - [ ] K-SPEC-001 준수 검증됨
  - [ ] 범위 외 기능 없음

### 0.2 한국 AI 기본법

🟢 **[G-COR-CONST-004]** MVP
WHEN AI가 리뷰 텍스트를 분석하면
THE SYSTEM SHALL 고영향 AI 여부를 평가하고 AI 기반임을 표시해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] AI 영향 평가 수행됨
  - [ ] "AI 생성" 라벨 표시됨
  - [ ] K-LAW_001, K-LAW_004 준수

🟢 **[G-COR-CONST-005]** MVP
WHEN 시스템이 리뷰 데이터를 처리하면
THE SYSTEM SHALL NOT 개인정보(주민등록번호, 카드번호) 또는 기밀정보를 AI에 전달해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] AI 처리 전 PII 필터링됨
  - [ ] K-LAW_024-030 준수
  - [ ] 프롬프트에 시크릿 없음

🟢 **[G-COR-CONST-006]** MVP
WHEN AI가 트렌드 랭킹을 생성하면
THE SYSTEM SHALL 데이터 편향성을 점검하고 필터링해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 편향성 검사 수행됨
  - [ ] K-LAW_008 준수
  - [ ] 필터링 결과 로그됨

---

## 1. 기능 요구사항 (Functional Requirements)

### 1.1 데이터 수집 (G-SFR-DATA)

🟢 **[G-SFR-DATA-001]** MVP
WHEN 시스템이 초기화되면
THE SYSTEM SHALL ToyMaster.kr 및 대상 SNS 플랫폼에서 리뷰 데이터를 크롤링해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] ToyMaster.kr 상품 페이지 크롤링 가능
  - [ ] Instagram, YouTube, TikTok 포스트 수집
  - [ ] 크롤링 주기 설정 가능 (기본: 1시간)

🟢 **[G-SFR-DATA-002]** MVP
WHEN 리뷰 데이터가 수집되면
THE SYSTEM SHALL 리뷰 ID, 작성자, 내용, 작성일, 태그를 저장해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 리뷰 텍스트 원본 보존
  - [ ] 해시태그 추출 및 저장
  - [ ] 중복 리뷰 제거

🔵 **[G-SFR-DATA-003]** Core
WHEN 크롤링이 실패하면
THE SYSTEM SHALL 재시도 정책을 수행하고 실패 로그를 기록해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 최대 3회 재시도
  - [ ] 지수 백오프 적용
  - [ ] 실패 로그 기록

### 1.2 광고 필터링 (G-SFR-FILTER)

🟢 **[G-SFR-FILTER-001]** MVP
WHEN 리뷰가 수집되면
THE SYSTEM SHALL 협찬 키워드(#제공받아, #체험단, #협찬, #광고, @유료)를 탐지해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 협찬 키워드 목록 설정 가능
  - [ ] 대소문자 구분 없이 탐지
  - [ ] "광고성" 태그 부착

🟢 **[G-SFR-FILTER-002]** MVP
WHEN 리뷰가 수집되면
THE SYSTEM SHALL 실구매 키워드(#내돈내산, #직구, #실구매)를 탐지해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 실구매 키워드 목록 설정 가능
  - [ ] "신뢰" 태그 부착

🟢 **[G-SFR-FILTER-003]** MVP
WHEN 리뷰의 광고성/신뢰 태그가 분석되면
THE SYSTEM SHALL 신뢰도 점수(0~100)를 계산해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 신뢰 태그: +50점
  - [ ] 광고 태그: -100점
  - [ ] 태그 없음: 0점 (기본)

### 1.3 감성 분석 (G-SFR-NLP)

🟢 **[G-SFR-NLP-001]** MVP
WHEN 리뷰 텍스트가 분석되면
THE SYSTEM SHALL 감성 점수(긍정/부정/중립)를 계산해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] KoBERT 또는 한국어 NLP 모델 사용
  - [ ] 감성 점수: -1.0 ~ +1.0
  - [ ] 키워드 추출 (상품명, 특징)

🟢 **[G-SFR-NLP-002]** MVP
WHEN 감성 분석이 완료되면
THE SYSTEM SHALL 리뷰의 호감도(0~100)를 산출해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] (감성 점수 + 1) × 50 = 호감도
  - [ ] 예: +0.8 → 90, -0.3 → 35

🔵 **[G-SFR-NLP-003]** Core
WHEN 리뷰 텍스트에 이모지, 특수문자가 포함되면
THE SYSTEM SHALL 정규화 후 분석해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 이모지를 텍스트로 변환
  - [ ] 특수 문자 처리
  - [ ] 정규화된 텍스트 로그

### 1.4 트렌드 스코어링 & 랭킹 (G-SFR-SCORE)

🟢 **[G-SFR-SCORE-001]** MVP
WHEN 상품별 리뷰가 집계되면
THE SYSTEM SHALL 트렌드 스코어를 계산해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 트렌드 스코어 = (신뢰도 × 0.4) + (평균 호감도 × 0.4) + (언급량 × 0.2)
  - [ ] 최종 스코어: 0 ~ 100

🟢 **[G-SFR-SCORE-002]** MVP
WHEN 트렌드 스코어가 계산되면
THE SYSTEM SHALL 실시간 랭킹(Top 100)을 생성해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 스코어 기준 내림차순 정렬
  - [ ] JSON 형식 제공
  - [ ] 랭킹 갱신 주기: 10분

🔵 **[G-SFR-SCORE-003]** Core
WHEN 상품의 스코어가 급상승하면(1시간 내 +20점 이상)
THE SYSTEM SHALL "얼리 시그널"로 표시해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 🔥 Early Signal 배지 표시
  - [ ] 급상승 알림 발송 (선택)

### 1.5 프론트엔드 UI (G-SFR-UI)

🟢 **[G-SFR-UI-001]** MVP
WHEN 사용자가 페이지에 접근하면
THE SYSTEM SHALL 실시간 트렌드 랭킹을 표시해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 상품명, 트렌드 스코어, 순위 표시
  - [ ] 이미지, 가격, 구매 링크 제공
  - [ ] 반응형 디자인 (모바일/태블릿/데스크톱)

🟢 **[G-SFR-UI-002]** MVP
WHEN 사용자가 성별/연령별 필터를 선택하면
THE SYSTEM SHALL 해당 그룹의 맞춤 랭킹을 제공해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 성별: 남성/여성/전체
  - [ ] 연령: 10대/2030/3040/4050/전체
  - [ ] 필터별 별도 랭킹 계산

🟢 **[G-SFR-UI-003]** MVP
WHEN 사용자가 상품을 클릭하면
THE SYSTEM SHALL 쿠팡 파트너스 제휴 링크로 연결해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 새 탭에서 열기
  - [ ] Affiliate ID 파라미터 포함
  - [ ] 클릭 로그 기록 (수익 추적)

### 1.6 제휴 수익 (G-SFR-REV)

🟢 **[G-SFR-REV-001]** MVP
WHEN 사용자가 제휴 링크를 클릭하면
THE SYSTEM SHALL 클릭 이벤트를 기록해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] product_id, user_id(선택), timestamp 저장
  - [ ] 클릭당 수익 추적 가능

🔵 **[G-SFR-REV-002]** Core
WHEN 제휴사로부터 구매 확정 알림이 오면
THE SYSTEM SHOULD 수수료 수익을 기록해야 한다 (SHOULD)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] 수수료율: 3% (기본)
  - [ ] 일별/월별 수익 리포트

---

## 2. 비기능 요구사항 (Non-Functional Requirements)

### 2.1 성능 (G-SNR-PERF)

🟢 **[G-SNR-PERF-001]** MVP
WHEN 사용자가 랭킹 페이지를 요청하면
THE SYSTEM SHALL 2초 이내에 응답해야 한다 (MUST)

🟢 **[G-SNR-PERF-002]** MVP
WHEN 크롤러가 데이터를 수집하면
THE SYSTEM SHALL 10분 내에 전체 데이터를 갱신해야 한다 (MUST)

🔵 **[G-SNR-PERF-003]** Core
WHEN 감성 분석을 수행하면
THE SYSTEM SHALL 리뷰당 100ms 이내에 처리해야 한다 (MUST)

### 2.2 보안 (G-SNR-SEC)

🟢 **[G-SNR-SEC-001]** MVP
WHEN API가 호출되면
THE SYSTEM SHALL Rate Limiting (100 req/min)을 적용해야 한다 (MUST)

🟢 **[G-SNR-SEC-002]** MVP
WHEN 제휴 링크가 생성되면
THE SYSTEM SHALL 무결성을 위해 서명(Signature)을 검증해야 한다 (MUST)

🟢 **[G-SNR-SEC-003]** MVP
WHEN 사용자 데이터가 전송되면
THE SYSTEM SHALL HTTPS(TLS 1.3)로 암호화해야 한다 (MUST)

### 2.3 신뢰성 (G-SNR-REL)

🟢 **[G-SNR-REL-001]** MVP
WHILE 시스템이 운영 중일 때
THE SYSTEM SHALL 99% 가용성을 유지해야 한다 (MUST)

🔵 **[G-SNR-REL-002]** Core
WHEN 데이터베이스 장애가 발생하면
THE SYSTEM SHALL 5분 내에 복구되어야 한다 (MUST)

### 2.4 확장성 (G-SNR-SCL)

🔵 **[G-SNR-SCL-001]** Core
WHEN 트래픽이 2배 증가하면
THE SYSTEM SHALL 수평 확장이 가능해야 한다 (MUST)

🟡 **[G-SNR-SCL-002]** Product
WHEN 새로운 카테고리(가전, 뷰티 등)가 추가되면
THE SYSTEM SHOULD 동일한 알고리즘을 적용할 수 있어야 한다 (SHOULD)

---

## 3. 인터페이스 요구사항 (Interface Requirements)

### 3.1 UI 요구사항 (G-UIR)

🟢 **[G-UIR-001]** MVP
WHEN UI가 렌더링되면
THE SYSTEM SHALL 375px ~ 1920px 화면 너비를 지원해야 한다 (MUST)

🟢 **[G-UIR-002]** MVP
WHEN 얼리 시그널 상품이 표시되면
THE SYSTEM SHALL 🔥 아이콘으로 시각적으로 강조해야 한다 (MUST)

### 3.2 API 요구사항 (G-BIR-API)

🟢 **[G-BIR-API-001]** MVP
WHEN 클라이언트가 랭킹을 요청하면
THE SYSTEM SHALL `GET /api/ranking` 엔드포인트를 제공해야 한다 (MUST)
- Query: `?gender=all&age=all&limit=100`

🟢 **[G-BIR-API-002]** MVP
WHEN API가 응답하면
THE SYSTEM SHALL 다음 JSON 형식을 반환해야 한다 (MUST)
```json
{
  "timestamp": "2026-02-10T10:00:00Z",
  "ranking": [
    {
      "rank": 1,
      "product_id": "toy-001",
      "name": "티니핑 시리즈",
      "score": 95.3,
      "sentiment": 0.87,
      "trust_score": 92,
      "early_signal": true,
      "image_url": "...",
      "purchase_url": "..."
    }
  ]
}
```

🟢 **[G-BIR-API-003]** MVP
WHEN 클라이언트가 필터를 요청하면
THE SYSTEM SHALL `GET /api/filters` 엔드포인트를 제공해야 한다 (MUST)
- Response: `{ "genders": ["male", "female", "all"], "ages": ["10s", "20s", "30s", "40s", "all"] }`

---

## 4. 데이터 요구사항 (Data Requirements)

### 4.1 저장소 (G-DAR-STOR)

🟢 **[G-DAR-STOR-001]** MVP
WHEN 리뷰 데이터가 저장되면
THE SYSTEM SHALL 최소 30일간 보관해야 한다 (MUST)

🟢 **[G-DAR-STOR-002]** MVP
WHEN 랭킹 데이터가 저장되면
THE SYSTEM SHALL 시계열 분석을 위해 과거 데이터를 유지해야 한다 (MUST)
- 최소 6개월 데이터 보관

### 4.2 프라이버시 (G-DAR-PRIV)

🟢 **[G-DAR-PRIV-001]** MVP
WHEN 리뷰 작성자 정보가 저장되면
THE SYSTEM SHALL NOT 개인 식별 정보(실명, 전화번호, 이메일)를 저장해야 한다 (MUST)
- 닉네임만 저장

---

## 5. 제약조건 (Constraints)

### 기술적 제약조건

- NLP 모델: KoBERT 또는 한국어 감성 분석에 특화된 오픈소스 모델
- 크롤링 대상: ToyMaster.kr + Instagram/YouTube/TikTok (해당 시)
- 데이터베이스: PostgreSQL (기본) 또는 MongoDB (유연성 필요 시)
- 호스팅: AWS 또는 클라우드 환경

### 비즈니스 제약조건

- 해커톤 기간 내 MVP 완성
- 초기 타겟: 장난감 카테고리 (ToyMaster.kr)
- 수익 모델: Affiliate Revenue (3% 수수료)
- B2B 확장은 Phase 2로 계획

---

## 6. 가정사항 (Assumptions)

- ToyMaster.kr은 크롤링에 대한 명시적인 금지 정책이 없음
- 쿠팡 파트너스 승인은 프로젝트 시작 전 완료
- 감성 분석 모델은 사전 학습된 한국어 모델을 Fine-tuning
- 초당 트래픽은 100 req 미만으로 예상

---

## 티어 분류 (Tier Classification)

| 아이콘 | 티어 | RFC 2119 | 설명 |
|--------|------|----------|------|
| 🟢 | MVP | SHALL | 필수 구현 (해커톤 목표) |
| 🔵 | Core | SHALL | 핵심 기능 (1차 릴리스) |
| 🟡 | Product | SHOULD | 권장 기능 (확장 시) |
| 🔴 | RFP | MAY | 선택 기능 (미정) |

---

## 요구사항 요약

| 카테고리 | MVP | Core | Product | 합계 |
|----------|-----|------|---------|-------|
| 기능 (G-SFR) | 12 | 4 | 1 | 17 |
| 비기능 (G-SNR) | 7 | 2 | 1 | 10 |
| 인터페이스 (G-UIR/G-BIR) | 5 | 0 | 0 | 5 |
| 데이터 (G-DAR) | 3 | 0 | 0 | 3 |
| 헌법 (G-COR) | 6 | 0 | 0 | 6 |
| **합계** | **33** | **6** | **2** | **41** |

---

## 변경 이력 (Revision History)

| 버전 | 날짜 | 작성자 | 변경내용 |
|---------|------|--------|---------|
| 1.0.0 | 2026-02-10 | | 초기 초안 - NLP 트렌드 큐레이션 플랫폼 |
| 1.0.1 | 2026-02-10 | | EARS + RFC 2119 형식 준수 수정 |
