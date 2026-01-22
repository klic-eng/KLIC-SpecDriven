---
name: spec-import
description: 외부 문서에서 GIDO 스펙 생성
trigger: 문서 가져오기, 스펙 변환, 요구사항 임포트, 기획서 변환 요청 시
---

# spec-import

외부 문서에서 GIDO 스펙을 생성합니다.

> **Note**: 이 스킬은 Claude가 컨텍스트에 따라 자동으로 선택합니다.

## 트리거 조건

### 직접 요청
- "이 문서에서 스펙 만들어줘"
- "요구사항 문서 가져와줘"
- "Notion 문서를 스펙으로 변환해줘"
- "README에서 스펙 추출해줘"

### 자연어 표현
- "기획서 스펙으로 바꿔줘"
- "이 문서 임포트"
- "요구사항 변환"
- "외부 문서 가져와"

### 질문 형태
- "이 문서 스펙으로 만들 수 있어?"
- "어떻게 가져와?"
- "Notion 연동 돼?"

### 컨텍스트 기반 (문서 공유 후)
- "스펙으로 변환"
- "임포트"
- "가져오기"
- "이거 스펙화"

## 지원 소스

| 소스 | 예시 |
|------|------|
| Markdown 파일 | docs/requirements.md |
| Notion | notion.so/page-id |
| Confluence | company.atlassian.net/wiki/... |
| Google Docs | docs.google.com/document/d/... |
| 일반 텍스트 | requirements.txt |

## 가져오기 프로세스

### 1. 문서 파싱

```
📄 문서 분석 중...

발견된 섹션:
  - 기능 설명 (1)
  - 요구사항 (5)
  - 시나리오 (3)
  - 제약사항 (2)

스펙 후보:
  1. user-registration
  2. email-verification
  3. password-reset
```

### 2. 스펙 매핑

문서 구조를 GIDO 스펙 형식으로 변환합니다.

```
# 원본 문서
## 로그인 기능
사용자는 이메일과 비밀번호로 로그인할 수 있다.

---

# 변환된 스펙
id: auth/user-login
scenarios:
  - name: 로그인 성공
    given: 유효한 이메일과 비밀번호
    when: 로그인 요청
    then: 인증 토큰 반환
```

### 3. 검토 및 확정

대화형 검토를 통해 변환 결과를 확인합니다.

## 변환 규칙

### 헤딩 → 스펙 이름

```markdown
# 사용자 인증
→ id: content-versioning
```

### 리스트 → 시나리오

```markdown
- 로그인 성공 시 토큰 반환
- 잘못된 비밀번호 시 오류

→ scenarios:
  - name: 로그인 성공
    then: 토큰 반환
  - name: 잘못된 비밀번호
    then: 오류 반환
```

### 코드 블록 → 계약

```typescript
interface LoginRequest {
  email: string;
  password: string;
}

→ contracts:
  - type: input
    signature: LoginRequest
```

## 출력 위치

변환된 스펙은 `.specs/{domain}/{spec-name}/` 디렉토리에 저장됩니다.

## 참고사항

- 변환 결과는 항상 검토가 필요합니다
- 복잡한 문서는 섹션별로 가져오기 권장
- `[IMPORTED]` 태그로 출처 추적
- 원본 문서 링크가 메타데이터에 저장됩니다
