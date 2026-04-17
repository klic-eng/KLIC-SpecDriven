---
id: "kr-pms-tasks"
title: "KR-PMS 작업 분해"
version: "2.0.0"
spec_id: "kr-pms"
---

# KR-PMS 작업 분해

## Phase 1: MVP — 기반 구축 + 공정 관리 [상태: 진행중]

### 1.1 MSA 기반 인프라

- [x] Rust 프로젝트 초기화 (kr-pms/) [상태: 완료] (G-ECR-ARCH-001)
- [x] API Gateway (Axum 기반 라우팅) [상태: 완료] (G-ECR-ARCH-001)
- [x] Docker Compose: PostgreSQL × N + Redis + Nginx(내부/외부 분리) [상태: 완료] (G-ECR-ARCH-002)
- [x] 서비스 스켈레톤: auth, schedule, doc, payment, pfi, code, integration, dashboard [상태: 완료] (G-ECR-ARCH-001)
- [x] 공통 에러 타입 (RFC 7807 Problem Details) [상태: 완료] (G-STR-WEB-001)
- [x] 서비스 간 통신: gRPC 또는 HTTP/TCP (내부망) [상태: 완료] (G-ECR-ARCH-001)

### 1.2 권한 관리 (G-SFR-AUT-001, G-SFR-AUT-002)

- [x] auth-service: 4역할 RBAC (공단/감리단/SPC/시공사) [상태: 완료]
- [x] auth-service: 메뉴 단위 접근 제어 [상태: 완료]
- [ ] auth-service: MSA 독립 서비스로 구축 [상태: 진행중]
- [ ] 테스트: 역할별 접근 권한 시나리오 (G-TER-UNIT-001)

### 1.3 코드 체계 (G-SFR-COD-001)

- [ ] code-service: PIN 코드 이원화 (자체/공단) [상태: 대기]
- [ ] code-service: PIN 매핑 테이블 + 통합 검색 API [상태: 대기]
- [ ] code-service: 공단 코드 체계 (Level 1: 3자리, Level 2-3: 2자리) [상태: 대기]
- [ ] 테스트: PIN 매핑 검색 시나리오 (G-TER-UNIT-001)

### 1.4 공정 관리 — 파일 연계 (G-SFR-SCH-001, G-SFR-SCH-002)

- [ ] schedule-service: P6 .xer/.xml 파일 파서 [상태: 진행중]
- [ ] schedule-service: WBS 자동 매핑 (최대 5단계) [상태: 대기]
- [ ] schedule-service: 공정 지연률 계산 → 신호등(R/G/Y) 자동 분류 [상태: 대기]
- [ ] schedule-service: CC 파일 생성 (CPMS 양식) [상태: 대기]
- [ ] schedule-service: 부진 공정 현황 집계 API [상태: 대기]
- [ ] 대시보드: 신호등 현황 위젯 (G-SIR-UI-001) [상태: 대기]
- [ ] 테스트: P6 파일 업로드 → 신호등 표시 시나리오 (G-TER-INT-001)

### 1.5 통합 대시보드 (G-DAR-DATA-002, G-PER-RES-001)

- [ ] dashboard-service: EPMS/CPMS/민자 3시스템 통합 모니터링 [상태: 대기]
- [ ] dashboard-service: Redis 캐싱 (3초 이내 로딩) [상태: 대기]
- [ ] 프론트엔드: 대시보드 페이지 (React + Tailwind) [상태: 대기] (G-SIR-UI-001)

### 1.6 시스템 분리 (G-ECR-ARCH-002, G-SER-NET-001)

- [ ] 내부망/외부망 분리 구성 (Nginx/Docker 네트워크) [상태: 대기]
- [ ] DMZ: integration-service 게이트웨이 [상태: 대기]

---

## Phase 2: Core — 문서/기성/연계 [상태: 대기]

### 2.1 공정 API 연계 (G-SFR-SCH-003)

- [ ] schedule-service: P6 REST API 어댑터
- [ ] 가상 웹 서버: P6 데이터 송수신 테스트 환경
- [ ] 테스트: P6 API 송수신 시나리오

### 2.2 문서 관리 (G-SFR-DOC-001 ~ G-SFR-DOC-003)

- [ ] doc-service: 카테고리 분류, 등록, 통합 검색, 현황 정보
- [ ] doc-service: X-Soft 솔루션 연동 어댑터
- [ ] doc-service: 문서 결제/접수/발송 워크플로우 (임시저장 + 결재)
- [ ] doc-service: 준공도서 분류 체계 + 60일 제출 관리
- [ ] doc-service: 기록물(법적 보존) vs 일반 데이터 분류
- [ ] doc-service: 문서별 권한 (등록/조회/수정/승인) (G-SFR-AUT-003)
- [ ] 테스트: 문서 등록→결재→기록물 분류 시나리오

### 2.3 기성 관리 (G-SFR-PAY-001, G-SFR-PAY-002)

- [ ] payment-service: 기성 프로세스 (청구→검사→통보→신청→승인→지급)
- [ ] payment-service: 퇴직자 고용 현황 표 자동 생성
- [ ] payment-service: CPMS 계약사 정보 자동 동기화 (KR전자조달 연계)
- [ ] payment-service: 감독관 승인 워크플로우
- [ ] 테스트: 기성금 청구 + 퇴직자 현황 시나리오

### 2.4 EPMS/CPMS 논리 통합 (G-SFR-INT-002)

- [ ] integration-service: EPMS/CPMS 코드 체계 공유 레이어
- [ ] integration-service: 데이터 별도 저장 + 통합 조회 API
- [ ] 테스트: EPMS/CPMS 통합 모니터링 시나리오

### 2.5 MSP 지원 (G-SFR-SCH-005)

- [ ] schedule-service: MS Project .mpp 파일 파서
- [ ] schedule-service: P6와 동등한 기능 제공

### 2.6 감사 로그 (G-SER-AUD-001)

- [ ] audit-service: 승인 이력, 문서 접근 기록 보존

---

## Phase 3: Core — 민자 사업 + 고급 연계 [상태: 대기]

### 3.1 민자 사업 관리 (G-SFR-PFI-001, G-SFR-PFI-002)

- [ ] pfi-service: 5단계 상태머신 (계획→계약→시공→준공→운영)
- [ ] pfi-service: 단계별 산출물 관리
- [ ] pfi-service: 현황 정보 (사업 기본/자금/진행)
- [ ] pfi-service: 과거 데이터(초기 사업) 마이그레이션 지원
- [ ] 테스트: 민자 5단계 산출물 관리 시나리오

### 3.2 업무 코드 체계 (G-SFR-COD-002, G-SFR-COD-003)

- [ ] code-service: 그룹 코드 + 하위 코드 계층 구조
- [ ] code-service: 감리 영역 레벨별 코드 부여
- [ ] 테스트: 코드 계층 추적 시나리오

### 3.3 외부 연계 (G-SFR-INT-003, G-SFR-INT-004)

- [ ] integration-service: LAPIS 데이터 매핑 어댑터
- [ ] integration-service: CPMS 계정 유지 (공사 종료 후 1-2개월 연장)
- [ ] 테스트: LAPIS 연계 시나리오

### 3.4 OCR (G-SFR-DOC-004)

- [ ] ocr-service: Tesseract 기반 문서 데이터화
- [ ] ocr-service: 메타데이터 자동 추출
- [ ] 테스트: 준공도서 OCR → 메타데이터 추출 시나리오

---

## Phase 4: Product — 확장 기능 [상태: 대기]

### Risk Management

| Risk | Impact | Probability | Mitigation | Owner | Status |
|------|--------|-------------|------------|-------|--------|
| P6 API 연계 불가 | High | Medium | 파일 업로드 fallback 유지 | 공정팀 | Open |
| 국토부 API 미제공 | Medium | High | 오프라인 문서 교환, Product 후순위 | 연계팀 | Open |
| 라피스 코드 매핑 복잡도 | High | Medium | 사전 예시 확보, 중간 공유 | 코드팀 | Open |
| 민자사업 범위 과확장 | High | Medium | 감리 영역 최소 범위 명확화 | PFI팀 | Open |
| 공사 종료 계정 소멸 | Medium | High | 계정 1-2개월 자동 연장 | 인프라팀 | Open |
| X-Soft 연동 호환성 | Medium | Medium | 사전 연동 테스트, API 스펙 확보 | 문서팀 | Open |

### 4.1 고급 기능

- [ ] 국토부 연계 API (G-SFR-INT-005)
- [ ] 설계 변경 디지털 프로세스 (G-SFR-PFI-005)
- [ ] 지원금 산정 검토 체계 온라인화 (G-SFR-PFI-004)
- [ ] 하도급 관리 통합 (G-SFR-PAY-003)
- [ ] 바이패스 데이터 분석 리포트 (G-SFR-PAY-004)
- [ ] 공정 시뮬레이션 (G-SFR-SCH-006)
- [ ] 도면 관리 + 버전 이력 (G-SFR-DOC-005)
- [ ] 장기(30년) 데이터 보존 정책

### 4.2 프레젠테이션 지원

- [ ] 실제 테스트 결과 발표 자료 자동 생성
- [ ] 기존 vs 개선 비교 하이라이트 기능
- [ ] 심사위원용 용어 주석 자동 생성

---

## 수정 이력

| 버전 | 날짜 | 작성자 | 변경사항 |
|---------|------|--------|---------|
| 1.0.0 | 2026-04-16 | | IT/Software PM 작업 분해 |
| 2.0.0 | 2026-04-16 | | 건설/인프라 PM 전면 재구성 |
