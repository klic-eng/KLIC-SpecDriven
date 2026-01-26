---
name: spec-domain
description: 도메인 관리 및 의존성 그래프
trigger: 도메인 생성, 도메인 목록, 의존성 관리, 도메인 관계 요청 시
---

# spec-domain

도메인을 관리하고 의존성 그래프를 시각화합니다.

> **Note**: 이 스킬은 Claude가 컨텍스트에 따라 자동으로 선택합니다.
> 명시적 실행은 `/gido:spec domain` 명령어를 사용하세요.

## 트리거 조건

### 직접 요청
- "도메인 목록 보여줘"
- "새 도메인 만들어줘"
- "의존성 그래프 보여줘"
- "도메인 간 관계 확인해줘"

### 자연어 표현
- "도메인 뭐뭐 있어?"
- "auth 도메인 추가"
- "의존성 정리해줘"
- "관계도 그려줘"

### 질문 형태
- "몇 개 도메인이야?"
- "auth가 뭘 의존해?"
- "순환 의존 있어?"
- "도메인 구조 어때?"

### 컨텍스트 기반
- "도메인 리스트"
- "의존성 확인"
- "관계 파악"
- "도메인 추가"

## 주요 기능

### 도메인 목록 조회

프로젝트의 모든 도메인을 조회합니다.

### 도메인 생성

새 도메인을 생성합니다.

```
도메인: auth
설명: 인증/인가
경로: src/auth
의존성: core
```

### 도메인 상세 정보

```
# auth 도메인
설명: 인증/인가
경로: src/auth
의존성: core (uses)

스펙 목록 (3):
  - user-login (approved)
  - oauth-google (draft)
  - session-management (review)
```

### 의존성 그래프

도메인 간 의존성을 시각화합니다.

```mermaid
graph LR
  core --> auth
  core --> content
  content --> template
  media --> template
```

## 도메인 구조

도메인은 `.gido/specs/domains.yml` 파일로 관리됩니다:

```yaml
version: "1.0"
domains:
  core:
    description: "핵심 기능"
    path: "src/core"
    specs: [data-model, common-utils]
  auth:
    description: "인증/인가"
    path: "src/auth"
    dependencies:
      uses: [core]
```

## 참고사항

- 도메인은 스펙의 논리적 그룹입니다
- 순환 의존성은 자동으로 감지됩니다
- `/gido:validate --domain` 으로 도메인 검증 가능
