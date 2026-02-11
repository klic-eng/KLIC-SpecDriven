---
name: gido:claude:muse
description: MUSE를 Claude Code 스킬과 통합할 때 사용
cli_command: gido claude muse <cmd> [args]
category: muse
arguments:
  - name: cmd
    description: MUSE 명령 (patterns, instincts, memory, search, evolve)
    required: true
    type: string
  - name: args
    description: 명령 인자
    required: false
    type: string
examples:
  - command: gido claude muse patterns
    description: 학습된 패턴 표시
  - command: gido claude muse evolve error-handling
    description: 패턴을 스킬로 진화
related:
  - gido:muse:analyze
  - gido:muse:evolve
  - gido:claude:inject-context
workflows:
  - name: "Claude Code MUSE 워크플로우"
    steps:
      - gido claude muse patterns
      - gido claude muse evolve
      - gido claude inject-context
      - Claude Code에서 사용
---

# /gido:claude:muse - Claude Code MUSE 통합

## 개요

학습된 MUSE 패턴을 Claude Code 스킬과 통합합니다. 패턴, 본능, 메모리, 검색, 진화를 위한 명령을 제공합니다.

**핵심 원칙**: MUSE 지식을 Claude Code로 연결하세요. 개발 중 학습된 패턴을 사용 가능하게 만드세요.

## 사용 시점

**사용 경우:**
- Claude Code에 학습된 패턴을 표시할 때
- 패턴을 Claude Code 스킬로 진화시킬 때
- Claude Code에서 MUSE 메모리를 검색할 때
- 세션에 MUSE 컨텍스트를 주입할 때

**사용하지 않는 경우:**
- 직접 MUSE 작업 (대신 `gido muse` 명령어 사용)
- 코드 패턴 분석 (대신 `/gido:muse:analyze` 사용)
- MUSE 파일 관리 (대신 `/gido:muse:write` 사용)

## CLI 명령어

```bash
gido claude muse <cmd> [args]
```

## 명령어

| 명령어 | 설명 | 출력 |
|---------|-------------|--------|
| `patterns` | 학습된 패턴 표시 | 신뢰도가 포함된 패턴 목록 |
| `instincts` | 원시 본능 표시 | JSONL 형식 |
| `memory` | MUSE 메모리 표시 | 포맷된 메모리 내용 |
| `search` | 패턴 검색 | 검색 결과 |
| `evolve` | 스킬로 진화 | SKILL.md 파일 |
| `export` | Claude Code용 내보내기 | 포맷된 내보내기 |

## 사용 예시

### 패턴 표시

```bash
gido claude muse patterns
```

**출력:**
```markdown
## MUSE 패턴 (142개)

### 높은 신뢰도 (90%+)

1. **jwt_creation** (95%, 42회 발생)
   트리거: 사용자 인증됨
   작업: 15분 만료 JWT 토큰 생성
   도메인: authentication

2. **result_propagation** (92%, 67회 발생)
   트리거: 함수가 Result 반환
   작업: 전파용 `?` 연산자 사용
   도메인: rust

### 중간 신뢰도 (80-89%)

3. **transaction_handling** (85%, 23회 발생)
   트리거: 데이터베이스 쓰기
   작업: 트랜잭션 블록 사용
   도메인: database

4. **error_mapping** (88%, 15회 발생)
   트리거: 모듈 경계
   작업: .map_err()로 오류 매핑
   도메인: rust

### Claude Code 사용 가능
  진화 준비가 된 높은 신뢰도 패턴
  실행: gido claude muse evolve <pattern>
```

### 본능 표시

```bash
gido claude muse instincts
```

**출력:**
```json
{"id": "instinct_001", "pattern": "jwt_creation", "trigger": "user_authenticated", "action": "create_jwt_token_with_15min_expiration", "confidence": 0.95, "occurrences": 42, "created_at": "2026-02-09T10:00:00Z", "source": "code_analysis"}
{"id": "instinct_002", "pattern": "result_propagation", "trigger": "function_returns_result", "action": "use_question_operator_for_propagation", "confidence": 0.92, "occurrences": 67, "created_at": "2026-02-09T10:05:00Z", "source": "code_analysis"}
```

### 패턴 검색

```bash
gido claude muse search "authentication"
```

**출력:**
```markdown
## 검색 결과: "authentication"

### 5개 패턴 발견

1. **jwt_creation** (95%)
   15분 만료 JWT 토큰 생성
   인증 코드에서 42회 발생

2. **password_hashing** (88%)
   bcrypt로 비밀번호 해싱 (12+ 라운드)
   사용자 관리에서 15회 발생

3. **token_validation** (82%)
   보호된 경로에서 JWT 토큰 검증
   API 핸들러에서 28회 발생

### 관련 스킬:
  - authentication.md (92% 신뢰도)
  고려: gido claude muse evolve authentication
```

### 패턴을 스킬로 진화

```bash
gido claude muse evolve error-handling
```

**출력:**
```markdown
✅ 오류 처리 패턴을 Claude Code 스킬로 진화 중...

### 패턴 분석 중
  10개 관련 패턴 발견
  평균 신뢰도: 92%
  총 발생 횟수: 67

### SKILL.md 생성 중
  ✅ 패턴 추출됨
  ✅ 예제 생성됨
  ✅ 프론트매터 생성됨

### 생성됨: .claude/skills/error-handling/SKILL.md

### 스킬 내용:
---
name: error-handling
description: Result 타입이 있는 Rust 오류 처리 패턴
confidence: 92
patterns: 10
---

# Rust 오류 처리

## 패턴: Result 전파

Result 타입 오류 전파용 `?` 연산자 사용.

**신뢰도**: 95% (67회 발생)

```rust
fn authenticate(user_id: Uuid) -> Result<Token, Error> {
    let user = get_user(user_id)?;
    create_token(user)
}
```

## 패턴: 오류 매핑

모듈 경계에서 오류 매핑.

**신뢰도**: 88% (23회 발생)

```rust
.map_err(|e| Error::Authentication(e.to_string()))?
```

### 다음 단계:
  1. SKILL.md 검토
  2. Claude Code에서 테스트
  3. 저장소에 커밋

### Claude Code에서 사용:
  Claude Code가 이제 Rust 오류 처리용 이 스킬을 사용합니다
```

### Claude Code용 내보내기

```bash
gido claude muse export
```

**출력:**
```markdown
✅ Claude Code용 MUSE 지식 내보내기 중...

### 내보내기 내용
  패턴: 142개
  스킬: 5개
  규칙: 3개
  훅: 4개

### 내보내기 파일: .claude/muse-export.json

### Claude Code로 가져오기:
  1. 내보내기 파일을 Claude Code 프로젝트로 복사
  2. 스킬 디렉토리에 추가
  3. Claude Code 재시작

### 직접 통합:
  gido claude inject-context
```

### 메모리 표시

```bash
gido claude muse memory
```

**출력:**
```markdown
## Claude Code용 MUSE 메모리

### 최근 학습 (24시간)

- **JWT 패턴**: 15분 만료, 95% 신뢰도
- **오류 처리**: Result 전파, 92% 신뢰도
- **데이터베이스**: 트랜잭션 블록, 85% 신뢰도

### 도메인 지식

#### 인증 (42개 패턴)
가장 신뢰도 높음: jwt_creation (95%)
핵심 통찰: 항상 단기 토큰 사용

#### 오류 처리 (10개 패턴)
가장 신뢰도 높음: result_propagation (92%)
핵심 통찰: `?` 연산자를 일관되게 사용

### 컨텍스트 주입 사용 가능
  실행: gido claude inject-context --query "error handling"
```

## Claude Code 통합

### 스킬 형식

내보내기된 스킬은 Claude Code SKILL.md 형식을 따릅니다:

```markdown
---
name: error-handling
description: Rust 오류 처리 패턴
confidence: 92
---

# 오류 처리

## 사용 시점
- Result 타입 작업 시
- Rust에서 오류 전파 시
- 경계에서 오류 매핑 시

## 패턴
[패턴 세부정보]
```

### 컨텍스트 주입

```bash
# 특정 컨텍스트 주입
gido claude inject-context --query "authentication"

# 높은 신뢰도 패턴 주입
gido claude inject-context --confidence 90

# 도메인별 주입
gido claude inject-context --domain rust
```

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:muse:analyze` | 코드 패턴 분석 |
| `/gido:muse:evolve` | 패턴을 스킬로 진화 |
| `gido claude inject-context` | MUSE 컨텍스트 주입 |

## 팁

- **높은 신뢰도 진화**: Claude Code 스킬용 90%+ 패턴 집중
- **먼저 검색**: 진화 전 관련 패턴 찾기
- **정기 내보내기**: Claude Code 스킬을 MUSE 학습과 동기화
- **스킬 테스트**: 진화된 스킬이 Claude Code에서 작동하는지 확인

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "패턴을 찾을 수 없음" | 먼저 `gido muse analyze` 실행 |
| "진화 실패" | 패턴 수와 신뢰도 확인 |
| "내보내기 비어있음" | MUSE가 패턴을 학습했는지 확인 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 명령 성공 | 출력 검토 |
| 1 | 명령을 찾을 수 없음 | 유효한 명령 사용 |
| 2 | 패턴 없음 | 먼저 분석 실행 |
| 3 | 진화 실패 | 패턴 품질 확인 |

## Claude Code 워크플로우

```bash
# 1. 코드 분석
gido muse analyze

# 2. 패턴 표시
gido claude muse patterns

# 3. 스킬로 진화
gido claude muse evolve error-handling

# 4. 컨텍스트 주입
gido claude inject-context

# 5. Claude Code에서 사용
# Claude Code가 이제 학습된 패턴에 접근 가능
```

## Claude Code용 패턴 선택

| 신뢰도 | 조치 |
|------------|--------|
| 95-100% | 스킬로 자동 진화 |
| 90-94% | 검토 후 진화 |
| 80-89% | 수동 검토만 |
| <80% | 자동화에 부적합 |
