---
name: gido:muse:append
description: MUSE 메모리 파일에 새 엔트리를 추가할 때 사용
cli_command: gido muse append --type <type> --title <title> --content <content>
category: muse
arguments:
  - name: --type
    description: 파일 타입 (soul, memory, heartbeat)
    required: true
    type: string
  - name: --title
    description: 엔트리 제목
    required: true
    type: string
  - name: --content
    description: 엔트리 내용
    required: true
    type: string
  - name: --tags
    description: 엔트리 태그 (쉼표로 구분)
    required: false
    type: string
examples:
  - command: gido muse append --type memory --title "JWT 패턴" --content "JWT 토큰 15분 만료"
    description: 메모리에 패턴 추가
  - command: gido muse append --type heartbeat --title "분석 완료" --content "12개 패턴 학습"
    description: 활동 기록
related:
  - gido:muse:read
  - gido:muse:write
  - gido:muse:list
workflows:
  - name: "MUSE 업데이트 워크플로우"
    steps:
      - gido:muse:analyze
      - gido:muse:append
      - gido:muse:read
      - 엔트리 추가 확인
---

# /gido:muse:append - MUSE 파일에 추가

## 개요

MUSE 메모리 파일에 새 엔트리를 추가합니다. 구조화된 포맷으로 soul.md, memory.md, heartbeat.md에 추가하는 것을 지원합니다.

**핵심 원칙**: MUSE 지식을 유기적으로 성장시키세요. 패턴이 발견되면 학습 내용을 추가하세요.

## 사용 시점

**사용 경우:**
- 메모리에 학습된 패턴을 추가할 때
- MUSE 활동을 기록할 때
- 프로젝트 soul을 업데이트할 때
- 새로운 통찰을 기록할 때
- 학습한 교훈을 문서화할 때

**사용하지 않는 경우:**
- 전체 파일을 덮어쓸 때 (대신 `/gido:muse:write` 사용)
- 본능 패턴을 추가할 때 (대신 `/gido:muse:analyze` 사용)
- 새 파일을 생성할 때 (대신 `gido muse init` 사용)

## CLI 명령어

```bash
gido muse append --type <type> --title <title> --content <content> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `--type` | string | 예 | 파일 타입: soul, memory, heartbeat |
| `--title` | string | 예 | 엔트리 제목/헤더 |
| `--content` | multi | 예 | 엔트리 내용 |
| `--tags` | string | 아니오 | 쉼표로 구분된 태그 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--timestamp` | flag | 타임스탬프 자동 추가 | true |
| `--author` | string | 작성자 속성 | 현재 사용자 |
| `--priority` | string | 엔트리 우선순위 (high, medium, low) | medium |

## 타입별 엔트리 형식

### soul.md 형식

```bash
gido muse append --type soul --title "핵심 가치" --content "품질은 타협할 수 없음" --tags philosophy
```

**soul.md에 추가:**
```markdown
## 핵심 가치

품질은 타협할 수 없음

*추가됨: 2026-02-09 17:30*
*태그: philosophy*
```

### memory.md 형식

```bash
gido muse append --type memory --title "JWT 패턴" --content "인증용 15분 만료 JWT 토큰 사용" --tags auth,security
```

**memory.md에 추가:**
```markdown
### JWT 패턴

**날짜**: 2026-02-09 17:30
**태그**: auth, security
**우선순위**: 높음

인증용 15분 만료 JWT 토큰 사용

**발생 횟수**: 42
**신뢰도**: 95%
**출처**: 코드 분석
```

### heartbeat.md 형식

```bash
gido muse append --type heartbeat --title "패턴 학습" --content "인증 도메인에서 12개 새 패턴 학습" --priority high
```

**heartbeat.md에 추가:**
```markdown
| 2026-02-09 17:30 | 패턴 학습 | 인증 도메인에서 12개 새 패턴 학습 | 높음 |
```

## 사용 예시

### 메모리에 추가

```bash
gido muse append --type memory \
  --title "오류 전파 패턴" \
  --content "Rust Result 타입 오류 전파용 ? 연산자 사용" \
  --tags rust,error-handling
```

**출력:**
```markdown
✅ memory.md에 추가 중...

### 엔트리 추가됨
**타입**: memory
**제목**: 오류 전파 패턴
**태그**: rust, error-handling
**타임스탬프**: 2026-02-09 17:30:00

### 엔트리 미리보기:
```markdown
### 오류 전파 패턴

**날짜**: 2026-02-09 17:30
**태그**: rust, error-handling
**우선순위**: 중간

Rust Result 타입 오류 전파용 ? 연산자 사용
```
```

### 활동 기록

```bash
gido muse append --type heartbeat \
  --title "스킬 추출" \
  --content "67개 코드 발생에서 오류 처리 스킬 추출" \
  --priority high
```

**출력:**
```markdown
✅ heartbeat.md에 추가 중...

### 활동 기록됨
| 2026-02-09 17:30 | 스킬 추출 | 67개 코드 발생에서 오류 처리 스킬 추출 | 높음 |
```

### Soul에 추가

```bash
gido muse append --type soul \
  --title "새 가치" \
  --content "접근성 중요 - 도구는 PM과 기획자가 사용할 수 있어야 함" \
  --tags philosophy,identity
```

**출력:**
```markdown
✅ soul.md에 추가 중...

### Soul 업데이트됨
## 새 가치

접근성 중요 - 도구는 PM과 기획자가 사용할 수 있어야 함

*추가됨: 2026-02-09 17:30*
*태그: philosophy, identity*
```

### 여러 줄 내용

```bash
gido muse append --type memory \
  --title "API 엔드포인트 패턴" \
  --content 'Axum 라우터 패턴:
- 리소스 파라미터용 `/:id` 사용
- 일관된 JSON 형식 반환
- 오류용 ApiError enum 사용' \
  --tags api,rust
```

**출력:**
```markdown
✅ memory.md에 추가 중...

### 엔트리 추가됨
**타입**: memory
**제목**: API 엔드포인트 패턴
**태그**: api, rust
**타임스탬프**: 2026-02-09 17:30:00

### 엔트리 미리보기:
```markdown
### API 엔드포인트 패턴

**날짜**: 2026-02-09 17:30
**태그**: api, rust
**우선순위**: 중간

Axum 라우터 패턴:
- 리소스 파라미터용 `/:id` 사용
- 일관된 JSON 형식 반환
- 오류용 ApiError enum 사용
```
```

## 내용 포맷팅

### Markdown 내용

포맷팅이 포함된 여러 줄 내용:

```bash
gido muse append --type memory \
  --title "테스트 모범 사례" \
  --content '## 테스트 구성
- 테스트 파일 이름: `*_test.rs`
- 설명적인 테스트 이름 사용
- `mod tests { ... }`로 관련 테스트 그룹화'
```

### 코드 스니펫

코드 예제:

```bash
gido muse append --type memory \
  --title "Rust 반복자 패턴" \
  --content '```rust
for item in collection {
    // 항목 처리
}
```'
```

### 목록

불렛 포인트:

```bash
gido muse append --type memory \
  --title "코드 리뷰 체크리스트" \
  --content '- 스펙 준수 확인
- 테스트 커버리지 검토
- 오류 처리 검증
- 보안 문제 확인'
```

## 태그

태그는 검색을 위한 엔트리 구성:

| 태그 | 카테고리 | 예시 |
|-----|----------|----------|
| rust | 언어 | rust, error-handling, async |
| typescript | 언어 | typescript, react, api |
| python | 언어 | python, async, type-hints |
| auth | 도메인 | auth, jwt, session, password |
| database | 도메인 | database, query, transaction |
| testing | 관행 | testing, unit, integration |
| philosophy | 카테고리 | philosophy, values, identity |

### 태그 사용

```bash
# 단일 태그
--tags rust

# 여러 태그
--tags rust,error-handling

# 도메인 + 관행
--tags auth,security

# 철학
--tags philosophy,values
```

## 우선순위 수준

| 우선순위 | 사용 시점 | 아이콘 |
|----------|-------------|------|
| high | 중요 패턴, 보안 문제 | 🔴 |
| medium | 일반적인 관행, 표준 패턴 | 🟡 |
| low | 좋아知道, 선택적 패턴 | 🟢 |

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:muse:read` | MUSE 파일 읽기 |
| `/gido:muse:write` | 전체 파일 쓰기 |
| `/gido:muse:list` | MUSE 파일 목록 |
| `/gido:muse:analyze` | 자동 분석 및 패턴 학습 |

## 팁

- **구체적**: 쉬운 검색을 위해 설명적인 제목 사용
- **태그 사용**: 필터링 및 검색을 위해 관련 태그 추가
- **우선순위 설정**: `--priority high`로 중요 엔트리 표시
- **컨텍스트 추가**: 패턴의 신뢰도 %와 출처 포함
- **정기 업데이트**: 학습할 때 메모리에 추가

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "파일을 찾을 수 없음" | 먼저 `gido muse init` 실행 |
| "추가 실패" | 파일 권한 확인 |
| "엔트리가 너무 김" | 내용이 잘릴 수 있음, 더 짧은 내용 고려 |
| "잘못된 형식" | 내용이 올바르게 인용되었는지 확인 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 엔트리 추가 성공 | 계속 작업 |
| 1 | 파일을 찾을 수 없음 | `gido muse init` 실행 |
| 2 | 잘못된 타입 | 유효한 타입 사용: soul, memory, heartbeat |
| 3 | 쓰기 오류 | 권한 및 디스크 공간 확인 |

## 엔트리 템플릿

### 패턴 엔트리 템플릿

```bash
gido muse append --type memory \
  --title "패턴: <이름>" \
  --content '<설명>

**발생 횟수**: <숫자>
**신뢰도**: <백분율>%
**출처**: <코드/세션 분석>
**도메인**: <auth/database/api/testing>' \
  --tags <도메인>,<언어>
```

### 학습한 교훈 엔트리

```bash
gido muse append --type memory \
  --title "세션 <날짜>: <주제>" \
  --content '**학습한 패턴**: <무엇>

**핵심 통찰**: <왜 중요한지>

**영향**: <작업에 어떤 영향>' \
  --tags lessons-learned,<주제>
```

### 활동 로그 엔트리

```bash
gido muse append --type heartbeat \
  --title "<이벤트 이름>" \
  --content '<무슨 일이 일어났는지 설명>' \
  --priority <high/medium/low>
```

## 엔트리 검색

엔트리 추가 후 검색:

```bash
# 메모리 읽기 및 필터링
gido muse read --type memory --filter "JWT"

# 성장 보기를 위해 파일 목록
gido muse list
```
