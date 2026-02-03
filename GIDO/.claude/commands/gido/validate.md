---
name: gido:validate
description: 스펙 문서 EARS + RFC 2119 형식 검증
arguments:
  - name: feature
    description: 기능명 (예: post-editor)
    required: false
  - name: --all
    description: 모든 스펙 검증
    required: false
  - name: --strict
    description: 엄격 모드 (경고도 오류 처리)
    required: false
---

# /gido:validate - 스펙 검증

스펙 문서가 EARS + RFC 2119 형식을 준수하는지 검증합니다.

## 검증 항목

### 1. EARS 형식 검증

- [ ] WHEN 절 존재 여부
- [ ] THE SYSTEM 주어 사용
- [ ] SHALL/MUST/SHOULD/MAY 키워드 사용
- [ ] 동사 원형 사용

### 2. RFC 2119 검증

- [ ] 키워드 일관성 (대문자)
- [ ] 의무/권장/선택 구분 명확
- [ ] 키워드 남용 없음

### 3. 완전성 검증

- [ ] 모든 요구사항에 고유 ID
- [ ] 테스트 가능성 확인
- [ ] 모호한 표현 없음 ("빠르게", "적절히" 등)
- [ ] 검증 기준 명시

### 4. 일관성 검증

- [ ] 요구사항 간 충돌 없음
- [ ] 용어 일관성
- [ ] ID 체계 일관성

## 검증 규칙

### 모호한 표현 감지

```
❌ "빠르게 응답해야 한다"
✅ "100ms 이내에 응답해야 한다"

❌ "적절한 에러 처리"
✅ "400 Bad Request와 에러 메시지 반환"

❌ "사용자 친화적"
✅ "3초 이내 피드백 제공"
```

### EARS 패턴 검증

```
✅ WHEN 사용자가 로그인하면 THE SYSTEM SHALL 토큰을 반환해야 한다
❌ 사용자 로그인 시 토큰 반환 (EARS 형식 아님)
```

## 출력 형식

```markdown
## 스펙 검증 결과: post-editor

### 형식 검증
✅ EARS 형식: 10/10 준수
✅ RFC 2119: 10/10 준수

### 품질 검증
✅ 완전성: PASS
⚠️ 모호성: 1건 발견
  - AUTH-003: "빠르게" → 구체적 시간 명시 필요

### 일관성 검증
✅ 충돌 없음
✅ 용어 일관성

### 상세 결과
| ID | 항목 | EARS | RFC | 테스트 가능 |
|----|------|------|-----|------------|
| AUTH-001 | 로그인 | ✅ | ✅ | ✅ |
| AUTH-002 | 실패 처리 | ✅ | ✅ | ✅ |
| AUTH-003 | 응답 시간 | ✅ | ✅ | ⚠️ |

### 전체 점수: 95/100
```

## 사용 예시

```bash
# 특정 기능 스펙 검증
/gido:validate post-editor

# 모든 스펙 검증
/gido:validate --all

# 엄격 모드 (경고도 오류 처리)
/gido:validate post-editor --strict

# 자동 수정 제안
/gido:validate post-editor --fix
```

## 다음 단계

검증 통과 후:
1. `/gido:plan` - 구현 계획 수립
2. `/gido:amen` - TDD 구현 시작
