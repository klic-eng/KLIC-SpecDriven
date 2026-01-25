---
name: spec-reverse
description: 레거시 코드에서 스펙 역추출
trigger: 레거시 분석, 역공학, 코드에서 스펙 추출, 리버스 엔지니어링 요청 시
---

# spec-reverse

레거시 코드베이스에서 GIDO 스펙을 역추출합니다.

> **Note**: 이 스킬은 Claude가 컨텍스트에 따라 자동으로 선택합니다.
> 명시적 실행은 `/gido:spec reverse` 명령어를 사용하세요.

## 트리거 조건

### 직접 요청
- "기존 코드에서 스펙 추출해줘"
- "레거시 코드 분석해줘"
- "이 프로젝트 역공학해줘"
- "코드 기반으로 스펙 만들어줘"

### 자연어 표현
- "기존 코드 스펙화"
- "레거시에서 스펙 뽑아줘"
- "코드 역분석"
- "구현에서 스펙 추출"

### 질문 형태
- "기존 코드 어떻게 정리해?"
- "스펙 없는데 어떡해?"
- "역공학 가능해?"
- "코드에서 요구사항 뽑을 수 있어?"

### 컨텍스트 기반 (레거시 프로젝트)
- "역추출"
- "리버스"
- "스펙 추출"
- "레거시 정리"

## 전체 워크플로우

```
scan → extract → review → finalize
```

### 1. Scan (스캔)

프로젝트를 분석하여 디렉토리 구조, 언어 분포, 도메인을 추정합니다.

### 2. Extract (추출)

스캔 결과를 기반으로 코드에서 스펙 초안을 추출합니다.

### 3. Review (리뷰)

추출된 스펙 초안을 리뷰하고 승인/거부합니다.

### 4. Finalize (확정)

승인된 스펙을 정식 GIDO 스펙으로 변환합니다.

## 출력 파일

| 단계 | 파일 위치 |
|------|-----------|
| 스캔 결과 | `.specs/.reverse-meta.json` |
| 스펙 초안 | `.specs/.reverse-drafts/{domain}/{spec}.json` |
| 확정 스펙 | `.specs/{domain}/{spec}/requirements.md` |

## 추출 예시

```
📂 src/content/editor.ts 분석 중...

발견된 함수:
  - authenticate(email, password): Promise<Token>
  - validateCredentials(email, password): boolean
  - generateJWT(userId): string

스펙 초안 생성:
  id: auth/user-login
  신뢰도: 87%

  시나리오:
    - GIVEN 유효한 이메일과 비밀번호
      WHEN authenticate 호출
      THEN JWT 토큰 반환
```

## 참고사항

- Serena MCP가 연결되면 심볼 수준 분석이 가능합니다
- 추출된 스펙은 반드시 리뷰 후 확정해야 합니다
- 신뢰도가 낮은 스펙은 수정이 필요할 수 있습니다

## 관련 스킬

- `spec-analyze` - 코드베이스 분석
- `spec-domain` - 도메인 관리
- `spec-import` - 외부 문서 가져오기
