---
name: spec
description: EARS + RFC 2119 형식의 스펙(기도) 작성. 개발자용 직접 명세 작성 도구.
disable-model-invocation: true
argument-hint: "[new|validate|status] [name]"
---

# GIDO Spec - 스펙(기도) 작성

EARS + RFC 2119 표기법을 사용한 요구사항 명세 작성 도구입니다.

## 사용법

```
/gido:spec new auth        # 새 스펙 생성
/gido:spec validate auth   # 스펙 검증
/gido:spec status          # 전체 스펙 상태
```

## EARS 표기법

| 패턴 | 설명 | 예시 |
|------|------|------|
| WHEN | 이벤트 트리거 | WHEN 사용자가 로그인하면 |
| WHILE | 상태 지속 | WHILE 세션이 활성화된 동안 |
| WHERE | 조건/위치 | WHERE 권한이 있는 경우 |
| IF-THEN | 조건부 | IF 입력이 유효하면 THEN |

## RFC 2119 키워드

| 키워드 | 강제 수준 | 예외 허용 |
|--------|----------|----------|
| **MUST/SHALL** | 절대 필수 | ❌ |
| **SHOULD** | 강력 권장 | ⚠️ 정당한 사유 필요 |
| **MAY** | 선택적 | ✅ |

## 스펙 파일 구조

```
.specs/{feature}/
├── requirements.md    # 요구사항 (EARS + RFC 2119)
├── design.md          # 아키텍처, 다이어그램
└── tasks.md           # 구현 체크리스트
```

## 예시

```markdown
## AUTH-001: 사용자 로그인

WHEN 사용자가 유효한 이메일과 비밀번호를 제출하면
THE SYSTEM SHALL 인증하고 JWT 토큰을 반환해야 한다 (MUST)

WHEN 인증에 실패하면
THE SYSTEM SHALL 구체적인 오류 메시지를 반환해야 한다 (MUST)
THE SYSTEM SHOULD 실패 시도를 로깅해야 한다 (SHOULD)
```
