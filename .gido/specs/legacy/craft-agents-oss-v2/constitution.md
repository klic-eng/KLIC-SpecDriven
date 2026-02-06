---
id: craft-agents-oss-v2-constitution
title: "Craft Agents OSS 헌법 준수"
version: "2.0.0"
type: constitution
status: draft
created: "2026-02-03"
updated: "2026-02-03"
spec_id: craft-agents-oss-v2
depends: [craft-agents-oss-v2]
---

# Craft Agents OSS 헌법 준수 (Constitution Compliance)

> GIDO 개발 헌법 및 한국 AI 기본법 준수 체크리스트

---

## 1. TDD 준수 (K-TDD)

### K-TDD-001 [CRITICAL] 테스트 우선 작성

| 항목 | 상태 | 비고 |
|------|------|------|
| 세션 CRUD 테스트 | ⬜ 대기 | `packages/shared/src/sessions/__tests__/` |
| CraftAgent 테스트 | ⬜ 대기 | `packages/shared/src/agent/__tests__/` |
| 자격증명 암호화 테스트 | ⬜ 대기 | `packages/shared/src/credentials/__tests__/` |
| MCP 연결 테스트 | ⬜ 대기 | `packages/shared/src/sources/__tests__/` |
| OAuth 토큰 관리 테스트 | ⬜ 대기 | `packages/shared/src/auth/__tests__/` |

### K-TDD-002 [CRITICAL] 테스트 없이 머지 금지

- [ ] PR 생성 시 테스트 커버리지 확인
- [ ] CI/CD 파이프라인에 테스트 단계 포함
- [ ] 최소 80% 코드 커버리지 유지

---

## 2. 스펙 준수 (K-SPEC)

### K-SPEC-001 [CRITICAL] requirements.md 기반 구현

| 요구사항 ID | 설명 | 구현 상태 |
|-------------|------|----------|
| G-SFR-SM-001 | 세션 생성 | ✅ 구현됨 |
| G-SFR-SM-002 | 세션 목록 조회 | ✅ 구현됨 |
| G-SFR-AG-001 | CraftAgent 초기화 | ✅ 구현됨 |
| G-SFR-AG-004 | 권한 모드 시스템 | ✅ 구현됨 |
| G-SFR-SRC-001 | MCP 서버 연결 | ✅ 구현됨 |
| G-SFR-CRED-001 | 자격증명 암호화 | ✅ 구현됨 |
| G-SER-002 | 환경변수 필터링 | ✅ 구현됨 |

### K-SPEC-002 [HIGH] EARS + RFC 2119 표기법

- [x] 모든 요구사항에 EARS 패턴 적용
- [x] RFC 2119 키워드 (MUST/SHALL/SHOULD/MAY) 사용
- [x] 요구사항 ID 체계 적용 (G-SFR-*, G-SER-*, G-PER-*)

### K-SPEC-003 [HIGH] 티어별 구현 범위

| 티어 | 요구사항 수 | 구현 상태 |
|------|-------------|----------|
| MVP | 12 | ✅ 완료 |
| Core | 25 | ✅ 완료 |
| Product | 8 | ✅ 완료 |

---

## 3. 보안 준수 (K-SEC)

### K-SEC-001 [CRITICAL] 시크릿 하드코딩 금지

- [x] API 키는 환경변수 또는 암호화된 저장소 사용
- [x] `.env.example` 제공, `.env`는 `.gitignore`에 포함
- [x] 자격증명은 AES-256-GCM 암호화 저장

### K-SEC-002 [CRITICAL] OWASP Top 10 방지

| 취약점 | 대응 상태 | 구현 내용 |
|--------|----------|----------|
| Injection | ✅ 적용 | 사용자 입력 새니타이징 |
| Broken Auth | ✅ 적용 | OAuth 2.0 + 토큰 자동 갱신 |
| Sensitive Data | ✅ 적용 | AES-256-GCM 암호화 |
| Security Misconfig | ✅ 적용 | Context Bridge 격리 |

### K-SEC-003 [HIGH] 의존성 취약점 경고

- [ ] `bun audit` 정기 실행
- [ ] Dependabot 또는 Snyk 설정
- [ ] CVE 발견 시 48시간 내 패치

---

## 4. 코드 품질 (K-QUAL)

### K-QUAL-001 [HIGH] 순환 복잡도 ≤ 10

| 파일 | 최대 복잡도 | 상태 |
|------|------------|------|
| sessions.ts | 15 | ⚠️ 리팩토링 필요 |
| ipc.ts | 12 | ⚠️ 리팩토링 필요 |
| 기타 | ≤10 | ✅ 준수 |

### K-QUAL-002 [MEDIUM] DRY 원칙

- [x] 공통 로직은 `packages/shared/`에 추출
- [x] 유틸리티 함수는 `utils/`에 집중
- [ ] 중복 코드 리뷰 필요

### K-QUAL-003 [MEDIUM] 린터/포매터 준수

- [x] ESLint 설정 적용
- [x] TypeScript strict 모드
- [x] Prettier 포맷팅

---

## 5. 한국 AI 기본법 준수 (KLAW)

### KLAW_001 [CRITICAL] 고영향 AI 판단

**평가 결과**: 저영향 AI

| 항목 | 평가 |
|------|------|
| 안전 영향 | 낮음 - 개인 개발 도구 |
| 기본권 영향 | 낮음 - 자발적 사용 |
| 위험도 점수 | 0.2 (임계값 0.8 미만) |

### KLAW_004 [HIGH] AI 생성 콘텐츠 표시

- [x] 에이전트 응답에 "AI Generated" 표시
- [ ] 워터마크 삽입 기능 (선택적)

### KLAW_015 [CRITICAL] 데이터 관리

- [x] 개인정보 로컬 저장 (클라우드 전송 없음)
- [x] AES-256-GCM 암호화
- [x] 사용자 삭제 요청 시 완전 삭제

### KLAW_018 [HIGH] 투명성

- [x] 오픈소스 Apache 2.0 라이선스
- [x] 소스코드 공개 (GitHub)
- [x] 도구 호출 시각화

---

## 6. 협업 규칙 (K-COLLAB)

### K-COLLAB-001 [HIGH] 다른 에이전트 작업 존중

- [ ] 동시 편집 충돌 방지 로직
- [ ] 세션 잠금 메커니즘

### K-COLLAB-002 [HIGH] 버전 관리 규칙

- [x] Conventional Commits 준수
- [x] 기능 브랜치 전략
- [ ] PR 리뷰 필수

---

## 7. 준수 현황 요약

| 카테고리 | 준수율 | 상태 |
|----------|--------|------|
| TDD (K-TDD) | 60% | ⚠️ 테스트 보강 필요 |
| 스펙 (K-SPEC) | 95% | ✅ 양호 |
| 보안 (K-SEC) | 90% | ✅ 양호 |
| 품질 (K-QUAL) | 75% | ⚠️ 복잡도 개선 필요 |
| AI 기본법 (KLAW) | 85% | ✅ 양호 |
| 협업 (K-COLLAB) | 70% | ⚠️ 개선 필요 |

**전체 준수율**: **79%**

---

## 8. 개선 계획

### 우선순위 1 (Critical)

1. **테스트 커버리지 확대**
   - 현재: 추정 40%
   - 목표: 80%
   - 기한: 2주

2. **sessions.ts 복잡도 감소**
   - 현재: 15
   - 목표: ≤10
   - 방법: 함수 분리, 모듈화

### 우선순위 2 (High)

1. **CI/CD 테스트 파이프라인 구축**
2. **의존성 취약점 스캐닝 자동화**
3. **PR 리뷰 프로세스 정립**

### 우선순위 3 (Medium)

1. **중복 코드 제거**
2. **문서화 개선**
3. **성능 프로파일링**
