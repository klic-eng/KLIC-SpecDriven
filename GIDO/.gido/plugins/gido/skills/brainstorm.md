# GIDO Brainstorming Guide

EARS + RFC 2119 기반 스펙 브레인스토밍 가이드입니다. 아이디어를 명확한 요구사항으로 정제합니다.

## 브레인스토밍 프로세스

### 1. 컨텍스트 파악

```bash
# 현재 프로젝트 상태 확인
gido spec list                    # 기존 스펙 확인
gido constitution status          # 헌법 준수 현황
cat .gido/config/constitution.toml  # 프로젝트 규칙
```

### 2. 문제 정의

한 번에 하나씩 질문하여 아이디어를 정제합니다:

```markdown
### 해결할 문제
- **목표 (Purpose)**: 왜 이 기능이 필요한가?
- **범위 (Scope)**: 포함/제외 할 내용
- **제약 (Constraints)**: 기술/시간/리소스 제약
- **성공 기준 (Success Criteria)**: 완료 기준
```

### 3. 대안 탐색 (2-3개 방안)

```markdown
### 방안 비교

**방안 A: [이름]**
- **장점**: 확장성, 구현 용이성
- **단점**: 복잡도, 리소스
- **적합한 티어**: MVP/Core/Product/RFP

**방안 B: [이름]**
- **장점**: ...
- **단점**: ...
- **적합한 티어**: ...

**추천**: 방안 A
- **근거**: MVP 범위에서 가장 적합, 후속 확장 가능
```

### 4. 요구사항 정제 (EARS + RFC 2119)

EARS 패턴으로 변환:

```markdown
### 기능 요구사항 (G-SFR)

**[G-SFR-001] MVP**
WHEN 사용자가 유효한 자격증명을 제출하면
THE SYSTEM SHALL JWT 토큰을 발급하고 사용자 프로필을 반환한다 (MUST)
- **Acceptance**: 토큰은 24시간 후 만료

**[G-SFR-002] MVP**
THE SYSTEM SHALL 모든 사용자 입력을 처리 전에 검증한다 (MUST)
- **Acceptance**: 무효 입력은 400과 상세 에러 반환

### 비기능 요구사항 (G-NFR)

**[G-NFR-001] Performance**
THE SYSTEM SHALL 95th percentile 응답시간이 200ms 미만이다 (MUST)

**[G-NFR-002] Availability**
THE SYSTEM SHOULD 99.9% 가용성을 유지한다 (SHOULD)
```

## 출력 형식

```markdown
## 브레인스토밍 결과: {주제}

### 1. 문제 정의
- **목표**: ...
- **범위**: 포함/제외
- **제약**: ...
- **성공 기준**: ...

### 2. 선정된 방안
**방안 A** (✅ 선택)
- 근거: MVP 범위 적합, 확장성 확보

### 3. 요구사항 개요 (EARS)

#### MVP (MUST)
- **[G-SFR-001]** WHEN ... SHALL ... (MUST)
- **[G-SFR-002]** THE SYSTEM SHALL ... (MUST)

#### Core (SHOULD)
- **[G-SFR-003]** WHEN ... SHOULD ... (SHOULD)

#### Product (MAY)
- **[G-SFR-004]** THE SYSTEM MAY ... (MAY)

### 4. 다음 단계
1. `/gido:spec` - 상세 스펙 작성
2. `/gido:plan` - 구현 계획 수립
```

## 다음 단계

브레인스토밍 완료 후:

1. **스펙 생성**: `/gido:spec {name}` 로 상세 스펙 작성
2. **구현 계획**: `/gido:plan` 으로 단계별 계획 수립
3. **TDD 시작**: `/gido:tdd` 로 테스트 우선 구현

## 원칙

- **한 번에 하나 질문** - 여러 질문 한꺼번에 하지 않기
- **객관식 선호** - 선택지 제시가 답변하기 쉬움
- **YAGNI 철저** - 불필요한 기능 제거
- **EARS 준수** - 모든 요구사항은 EARS 패턴으로
- **티어 명시** - MVP/Core/Product/RFP 명확히 구분
