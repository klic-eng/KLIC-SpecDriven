---
name: validate
description: 스펙 검증. EARS + RFC 2119 형식 준수 여부 확인.
disable-model-invocation: true
argument-hint: "[spec-id]"
---

# GIDO Validate - 스펙 검증

EARS + RFC 2119 형식 준수 여부를 검증합니다.

## 사용법

```
/gido:validate AUTH-001    # 특정 스펙 검증
/gido:validate --all       # 전체 스펙 검증
/gido:validate --ci        # CI 모드 (종료 코드 반환)
```

## 검증 항목

### EARS 형식

| 검증 | 설명 |
|------|------|
| 패턴 사용 | WHEN/WHILE/WHERE/IF-THEN |
| 구조 완성 | 조건 + 동작 쌍 |
| 명확성 | 모호한 표현 없음 |

### RFC 2119

| 검증 | 설명 |
|------|------|
| 키워드 | MUST/SHALL/SHOULD/MAY 사용 |
| 일관성 | 강제 수준 적절성 |
| 완전성 | 모든 요구사항에 키워드 |

### 추가 검증

| 검증 | 설명 |
|------|------|
| ID 중복 | 요구사항 ID 유일성 |
| 참조 무결성 | 상호 참조 유효성 |
| 테스트 가능성 | 검증 가능한 표현 |

## 출력 예시

```
🔍 스펙 검증: AUTH-001
─────────────────────

✅ EARS 형식: Pass
✅ RFC 2119: Pass
⚠️ 경고: AUTH-001-3에 SHOULD/MAY 없음

총 요구사항: 5개
  ✅ 유효: 4개
  ⚠️ 경고: 1개
  ❌ 오류: 0개
```
