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

아이디어 탐색 및 설계 브레인스토밍을 수행합니다.

## 브레인스토밍 프로세스

### 1. 문제 정의

```markdown
### 해결할 문제
- **목표**: 사용자 인증 시스템 구축
- **제약**: 기존 DB 스키마 유지
- **요구사항**: OAuth 지원, 세션 관리
```

### 2. 아이디어 발산

```markdown
**방안 A: JWT 기반**
- 장점: 서버 부하 낮음, 확장성
- 단점: 토큰 무효화 어려움

**방안 B: 세션 기반**
- 장점: 즉시 무효화 가능
- 단점: 서버 상태 관리 필요

**방안 C: 하이브리드**
- 장점: 두 방식 장점 결합
- 단점: 구현 복잡도 증가
```

### 2.5. 이중 시점 조사 (Dual-Perspective Research)

기술 결정 전 반드시 두 시점으로 웹 검색:

```markdown
### 이중 시점 조사

**실무적 시점 검색**: "{기술} production best practices {년도}"
**비판적 시점 검색**: "{기술} worst case vulnerability CVE {년도}"

두 검색을 **병렬 실행**하여 결과를 트레이드오프 분석에 반영.

| 시점 | 핵심 발견 | 프로젝트 시사점 |
|------|-----------|----------------|
| 실무적 | ... | ... |
| 비판적 | ... | ... |
```

### 3. 분석

```markdown
### 트레이드오프 분석

| 기준 | JWT | 세션 | 하이브리드 |
|------|-----|------|-----------|
| 확장성 | ⭐⭐⭐ | ⭐ | ⭐⭐ |
| 보안 | ⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐ |
| 구현 복잡도 | ⭐⭐ | ⭐⭐⭐ | ⭐ |
```

### 4. 수렴

```markdown
**선택**: 방안 C (하이브리드)

**근거**:
1. 보안 요구사항 최우선
2. 향후 확장성 고려
```

## 출력 형식

```markdown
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
1. `/gido:spec content-versioning` - 상세 스펙 작성
```

## 사용 예시

```bash
# 기본 브레인스토밍
/gido:brainstorm "사용자 인증 시스템"

# 5개 대안 탐색
/gido:brainstorm "결제 시스템" --alternatives 5

# 다이어그램 포함
/gido:brainstorm "마이크로서비스 아키텍처" --with-diagrams
```

## 다음 단계

1. `/gido:spec` - 스펙 작성
2. `/gido:plan` - 구현 계획
