---
name: gido:brainstorm
description: 아이디어 탐색 및 설계 브레인스토밍 수행
cli_command: gido brainstorm [topic] [options]
category: planning
arguments:
  - name: topic
    description: 브레인스토밍 주제 (예: "사용자 인증 시스템")
    required: false
    type: string
  - name: --alternatives
    description: 대안 개수 (기본값: 3)
    required: false
    type: number
  - name: --with-diagrams
    description: 아키텍처 다이어그램 포함
    required: false
    type: boolean
examples:
  - command: gido brainstorm "사용자 인증 시스템"
    description: 인증 시스템 아이디어 탐색
  - command: gido brainstorm "결제 시스템" --alternatives 5
    description: 5개 대안 탐색
  - command: gido brainstorm "마이크로서비스 아키텍처" --with-diagrams
    description: 다이어그램 포함 브레인스토밍
related:
  - gido:spec
  - gido:plan
  - gido:project:init
workflows:
  - name: "아이디어 탐색 워크플로우"
    steps:
      - gido:brainstorm
      - gido:spec
      - gido:plan
---

# /gido:brainstorm - 브레인스토밍

## 개요

아이디어 탐색 및 설계 브레인스토밍을 수행합니다. 여러 대안을 비교 분석하고 최적의 접근 방식을 도출합니다.

**핵심 원칙**: 다양한 관점에서 아이디어를 탐색하고 신중하게 결정하세요.

## 사용 시점

**다음 경우에 사용:**
- 새로운 기능을 계획할 때
- 기술적 의사결정이 필요할 때
- 아키텍처 대안을 비교할 때
- 설계 방향을 모색할 때

**다음 경우에 사용하지 마세요:**
- 이미 스펙이 작성된 경우 (대신 `/gido:plan` 사용)
- 구현 단계 (대신 `/gido:code:create` 사용)

## CLI 명령어

```bash
gido brainstorm [topic] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `topic` | string | 아니요 | 브레인스토밍 주제 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--alternatives` | number | 탐색할 대안 개수 | 3 |
| `--with-diagrams` | flag | 아키텍처 다이어그램 포함 | false |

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
1. `/gido:spec user-auth` - 상세 스펙 작성
```

## 사용 예시

### 기본 브레인스토밍

```bash
gido brainstorm "사용자 인증 시스템"
```

### 5개 대안 탐색

```bash
gido brainstorm "결제 시스템" --alternatives 5
```

### 다이어그램 포함

```bash
gido brainstorm "마이크로서비스 아키텍처" --with-diagrams
```

## 분석 기준

일반적으로 사용되는 분석 기준:

| 기준 | 설명 |
|------|------|
| **확장성** | 향후 성장 가능성 |
| **보안** | 보안 요구사항 충족 |
| **구현 복잡도** | 개발 난이도 |
| **성능** | 응답 시간, 처리량 |
| **유지보수성** | 장기 관리 용이성 |
| **비용** | 개발 및 운영 비용 |

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:spec` | 스펙 작성 |
| `/gido:plan` | 구현 계획 |
| `/gido:project:init` | 프로젝트 초기화 |

## 팁

- **명확한 문제 정의**: 좋은 해결책은 명확한 문제 정의에서 시작
- **다양한 관점**: 기술, 비즈니스, 사용자 관점 모두 고려
- **트레이드오프 명시화**: 모든 선택에는 장단점이 있음
- **문서화**: 결정 근거를 기록하여 나중에 참조

## 다음 단계

1. `/gido:spec` - 스펙 작성
2. `/gido:plan` - 구현 계획
3. `/gido:code:create` - 코드 생성
