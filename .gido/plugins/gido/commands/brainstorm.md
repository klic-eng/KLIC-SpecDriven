---
name: gido:brainstorm
description: 브레인스토밍
arguments:
  - name: topic
    description: 브레인스토밍 주제 (예: "사용자 인증 시스템")
    required: false
  - name: --alternatives
    description: 대안 개수 (기본 3)
    required: false
  - name: --with-diagrams
    description: 아키텍처 다이어그램 포함
    required: false
---

# /gido:brainstorm - 브레인스토밍


## 브레인스토밍 결과: 사용자 인증

### 문제 정의
OAuth 지원 인증 시스템 설계

### 탐색된 방안
1. **JWT 기반** - 확장성 중심
2. **세션 기반** - 보안 중심
3. **하이브리드** - 균형 (✅ 선택)

### 결정
하이브리드 방식 채택

### 다음 단계
1. `/gido:spec new user-auth` - 상세 스펙 작성
```


아이디어 탐색 및 설계 브레인스토밍을 수행합니다.

> 📎 [Reference](references/brainstorm-reference.md)
