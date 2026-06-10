---
id: 시니어-일자리-플랫폼-tasks
title: "시니어 일자리 플랫폼 작업 목록"
version: "1.0.0"
type: tasks
status: draft
created: "2026-04-24"
updated: "2026-04-24"
spec_id: "시니어-일자리-플랫폼"
depends: ["시니어-일자리-플랫폼"]
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  tdd: true

context_files:
  required:
    - path: "./CLAUDE.md"
      when: "always"
      purpose: "프로젝트 구조, 빌드 명령어, 코딩 규칙"
    - path: "./.gido/specs/시니어-일자리-플랫폼/requirements.md"
      when: "before_implementation"
      purpose: "요구사항 확인"
  recommended:
    - path: "./.gido/specs/시니어-일자리-플랫폼/design.md"
      when: "before_implementation"
      purpose: "설계 확인"

ai_instructions: |
  1. 요구사항 매핑: 각 작업을 G-SFR-XXX 요구사항 ID에 연결
  2. TDD 순서: 테스트 작성 → 구현 → 리팩터링 순으로 진행
  3. 티어 준수: MVP → Core → Product → RFP 순서로 구현
  4. 체크리스트: 완료 시 체크박스 업데이트

tags: [tasks, implementation, "시니어-일자리-플랫폼"]
---

# 시니어 일자리 플랫폼 작업 목록

> 스펙: 시니어-일자리-플랫폼
> 버전: 1.0.0
> 생성일: 2026-04-24

## 진행 현황 요약

| 티어 | 전체 | 완료 | 진행률 |
|------|-------|------|----------|
| MVP | 16 | 0 | 0% |
| Core | 10 | 0 | 0% |
| Product | 1 | 0 | 0% |
| RFP | 0 | 0 | — |
| **합계** | **27** | **0** | **0%** |

---

## MVP 티어 (필수 구현)

> 최소 기능 제품 - 2026년_Q2_출시 목표

### 1. 프로젝트 Setup

- [ ] **1.1** Rust/Axum 프로젝트 스캐폴딩
  - 요구사항: G-ECR-SENIOR-INFRA-001, G-ECR-SENIOR-INFRA-002
  - 선행작업: 없음
  - 예상시간: 2시간

- [ ] **1.2** PostgreSQL/Redis 연동
  - 요구사항: G-DAR-SENIOR-DATA-001, G-DAR-SENIOR-DATA-002
  - 선행작업: 1.1
  - 예상시간: 2시간

### 2. 시니어 인증 (G-SFR-AUTH)

- [ ] **2.1** 시니어 simplified 회원가입
  - 요구사항: G-SFR-AUTH-001
  - 선행작업: 1.2
  - 예상시간: 3시간
  - TDD: acceptance.md AC-001 검증

- [ ] **2.2** 시니어 로그인 (큰 글씨/버튼)
  - 요구사항: G-SFR-AUTH-002, G-SIR-SENIOR-UI-001, G-SIR-SENIOR-UI-002
  - 선행작업: 2.1
  - 예상시간: 2시간

- [ ] **2.3** SMS OTP 인증
  - 요구사항: G-SFR-AUTH-003, G-SER-SENIOR-AUTH-002
  - 선행작업: 2.1
  - 예상시간: 3시간

### 3. 일자리 기능 (G-SFR-JOB)

- [ ] **3.1** 오늘의새로운일자리 3건 표시
  - 요구사항: G-SFR-JOB-001
  - 선행작업: 2.2
  - 예상시간: 4시간
  - TDD: acceptance.md AC-002 검증

- [ ] **3.2** 일자리 목록/상세 보기
  - 요구사항: G-SFR-JOB-002, G-SFR-JOB-003
  - 선행작업: 3.1
  - 예상시간: 3시간

- [ ] **3.3** 일자리 신청 + 가족 알림
  - 요구사항: G-SFR-JOB-004, G-SFR-FAMILY-002
  - 선행작업: 3.2
  - 예상시간: 4시간
  - TDD: acceptance.md AC-003 검증

### 4. AI 도우미 (G-SFR-AI)

- [ ] **4.1** 음성 STT 입력
  - 요구사항: G-SFR-SENIOR-AI-001
  - 선행작업: 3.1
  - 예상시간: 4시간

- [ ] **4.2** 정부지원금 음성 안내
  - 요구사항: G-SFR-SENIOR-AI-002, G-SFR-WELFARE-002
  - 선행작업: 4.1
  - 예상시간: 3시간
  - TDD: acceptance.md AC-004 검증

### 5. 가족 연결 (G-SFR-FAMILY)

- [ ] **5.1** 연결 코드 생성/입력
  - 요구사항: G-SFR-FAMILY-001
  - 선행작업: 2.2
  - 예상시간: 3시간
  - TDD: acceptance.md AC-011 검증

- [ ] **5.2** 가족 대시보드
  - 요구사항: G-SFR-FAMILY-003
  - 선행작업: 5.1
  - 예상시간: 4시간
  - TDD: acceptance.md AC-005 검증

- [ ] **5.3** 가족 일정 등록
  - 요구사항: G-SFR-FAMILY-006
  - 선행작업: 5.2
  - 예상시간: 3시간
  - TDD: acceptance.md AC-006 검증

### 6. 접근성 (G-SIR-UI, G-ACC)

- [ ] **6.1** 18px 이상 폰트 + 3단계 크기
  - 요구사항: G-SIR-SENIOR-UI-002, G-ACC-VIS-002
  - 선행작업: 3.1
  - 예상시간: 2시간
  - TDD: acceptance.md AC-007 검증

- [ ] **6.2** 48px x 48px 터치 영역
  - 요구사항: G-SIR-SENIOR-UI-003, G-ACC-MOT-001
  - 선행작업: 6.1
  - 예상시간: 2시간
  - TDD: acceptance.md AC-008 검증

- [ ] **6.3** 하단 Tab Navigation (4탭)
  - 요구사항: G-SIR-SENIOR-UI-004
  - 선행작업: 6.1
  - 예상시간: 2시간
  - TDD: acceptance.md AC-009 검증

- [ ] **6.4** Floating Voice Button (64px)
  - 요구사항: G-SIR-UI-005
  - 선행작업: 6.1
  - 예상시간: 2시간
  - TDD: acceptance.md AC-010 검증

### 7. 커뮤니티/복지 (G-SFR-COMM, G-SFR-WELFARE)

- [ ] **7.1** 커뮤니티 모임 목록/참가
  - 요구사항: G-SFR-COMM-001, G-SFR-COMM-002
  - 선행작업: 3.1
  - 예상시간: 3시간
  - TDD: acceptance.md AC-012 검증

- [ ] **7.2** 복지 알림/신청
  - 요구사항: G-SFR-WELFARE-001, G-SFR-WELFARE-002
  - 선행작업: 7.1
  - 예상시간: 3시간
  - TDD: acceptance.md AC-013 검증

### 8. 보안/프라이버시 (G-SER)

- [ ] **8.1** JWT 인증
  - 요구사항: G-SER-SENIOR-AUTH-001
  - 선행작업: 2.1
  - 예상시간: 2시간

- [ ] **8.2** 위치 추적 불가 정책
  - 요구사항: G-SER-PRIV-001, G-SER-PRIV-002
  - 선행작업: 5.2
  - 예상시간: 1시간
  - TDD: acceptance.md AC-014 검증

### 9. 테스트

- [ ] **9.1** 단위 테스트 (80%+ 커버리지)
  - 선행작업: 2.1 ~ 8.1
  - 예상시간: 8시간

- [ ] **9.2** 통합 테스트
  - 선행작업: 9.1
  - 예상시간: 4시간

---

## Core 티어 (프로덕션 필수)

> MVP 이후 첫 릴리스에 포함

- [ ] **10.1** 음성 인증 옵션
  - 요구사항: G-SFR-AUTH-004
  - 선행작업: MVP 완료

- [ ] **10.2** 일자리 신청 SMS 전송
  - 요구사항: G-SFR-JOB-005

- [ ] **10.3** 가족 건강 상태 등록
  - 요구사항: G-SFR-FAMILY-004

- [ ] **10.4** AI 복약 알림
  - 요구사항: G-SFR-SENIOR-AI-004

- [ ] **10.5** 정부API 연동
  - 요구사항: G-ECR-COMP-001

- [ ] **10.6** KWCAG 2.1 준수
  - 요구사항: G-ECR-COMP-003

- [ ] **10.7** TLS 1.2+ 암호화
  - 요구사항: G-SER-SENIOR-ENC-001

- [ ] **10.8** AES-256 민감정보 암호화
  - 요구사항: G-SER-SENIOR-ENC-002

- [ ] **10.9** 99.9% 가용성
  - 요구사항: G-QUR-SENIOR-REL-001

- [ ] **10.10** 100명 동시 사용자
  - 요구사항: G-PER-SENIOR-RES-003

---

## Product 티어 (UX 개선)

- [ ] **11.1** 테스트 커버리지 80% 유지
  - 요구사항: G-QUR-SENIOR-MAINT-001

---

## 작업 의존성

```
1.1 ──▶ 1.2 ──▶ 2.1 ──▶ 2.2 ──▶ 2.3
                 │
                 ├──▶ 3.1 ──▶ 3.2 ──▶ 3.3
                 │            │
                 │            └──▶ 5.1 ──▶ 5.2 ──▶ 5.3
                 │                          │
                 │                          └──▶ 8.2
                 │
                 ├──▶ 4.1 ──▶ 4.2
                 │
                 ├──▶ 6.1 ──▶ 6.2 ──▶ 6.3 ──▶ 6.4
                 │
                 └──▶ 7.1 ──▶ 7.2

MVP 완료 ──▶ Core (10.1 ~ 10.10)
Core 완료 ──▶ Product (11.1)
```

---

## 차단 요소 및 위험

| 이슈 | 영향 | 완화 대책 | 상태 |
|-------|--------|------------|--------|
| AI/LLM API 비용 최적화 | 높음 | Claude API 비용 추정 후 확정 | 진행중 |
| 정부 지원금 API 연동 가능 여부 | 중 | 예비예비조사 실시 | 대기 |
| 시니어 대상 접근성 테스트 | 높음 | UAT 세션 기획 | 대기 |

---

## 작업 로그

| 날짜 | 작업 | 상태 | 비고 |
|------|------|--------|------|
| 2026-04-24 | 초기 계획 | 🟡 | 요구사항 66개 식별됨 |
| 2026-04-24 | tasks.md 품질 개선 | 🟡 | 실제 요구사항 ID 매핑 완료 |

---

## 수정 이력

| 버전 | 날짜 | 작성자 | 변경사항 |
|---------|------|--------|---------|
| 1.0.0 | 2026-04-24 | FDE Agent | 초기 작업 목록 |
| 1.0.1 | 2026-04-24 | Claude | 요구사항 66개 ID 매핑, 티어별 분류 |
