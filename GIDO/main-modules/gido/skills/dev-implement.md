---
name: dev-implement
description: 스펙 기반 TDD 구현 (Claude 자동 선택)
trigger: 스펙 구현, 기능 구현, TDD 구현, 코드 작성 요청 시
---

# dev-implement

`.specs/` 디렉토리의 스펙 문서를 읽고 TDD 방식으로 코드를 구현합니다.

> **Note**: 이 스킬은 Claude가 컨텍스트에 따라 자동으로 선택합니다.
> 명시적 실행은 `/gido:amen` 명령어를 사용하세요.

## 트리거 조건

### 직접 요청
- "스펙을 구현해줘"
- "post-editor 기능 구현"
- "로그인 기능 TDD로 구현"
- "이 스펙 코드로 만들어줘"

### 자연어 표현
- "코딩 시작하자"
- "구현 들어가자"
- "이제 개발해보자"
- "코드 작성해줘"

### 질문 형태
- "어떻게 구현하면 돼?"
- "이거 어떻게 코딩해?"

### 컨텍스트 기반 (스펙 파일 논의 후)
- "이제 만들어줘"
- "구현해"
- "코딩 ㄱㄱ"

## 워크플로우

1. `.specs/{feature}/requirements.md`에서 스펙 파일을 찾습니다
2. 스펙의 EARS + RFC 2119 시나리오를 분석합니다
3. 먼저 테스트 파일을 작성합니다 (RED)
4. 테스트가 실패하는 것을 확인합니다
5. 구현 코드를 작성합니다 (GREEN)
6. 테스트가 통과하는 것을 확인합니다
7. 필요시 리팩토링합니다 (REFACTOR)

## 예시

```
# 트리거 예시 (Claude 자동 선택)
"content/editor 스펙 구현해줘"
"미디어 갤러리 TDD로 구현"
```

## 참고사항

- TDD (Red-Green-Refactor) 사이클을 따릅니다
- 스펙에 정의된 계약(Input/Output)을 준수합니다
- `tdd-guide` 에이전트를 활용합니다
- Constitution 규칙 준수 (TEST_001: 테스트 먼저)

## 관련 명령어

- `/gido:amen` - 명시적 TDD 구현
- `/gido:spec` - 스펙 작성
- `/gido:tdd` - TDD 사이클 관리
