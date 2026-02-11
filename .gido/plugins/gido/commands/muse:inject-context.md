---
name: gido:claude:inject-context
description: Claude Code 세션에 MUSE 컨텍스트 주입 시 사용
cli_command: gido claude inject-context [options]
category: muse
arguments: []
options:
  - name: --query
    description: 패턴 필터링을 위한 검색 쿼리
    required: false
    type: string
  - name: --domain
    description: 도메인별 필터링 (rust, auth, database, 등)
    required: false
    type: string
  - name: --confidence
    description: 최소 신뢰도 임계값 (0-100)
    required: false
    type: number
  - name: --format
    description: 출력 형식 (markdown, json, compact)
    required: false
    type: string
examples:
  - command: gido claude inject-context --query "authentication"
    description: 인증 컨텍스트 주입
  - command: gido claude inject-context --confidence 90
    description: 높은 신뢰도 패턴만 주입
related:
  - gido:claude:muse
  - gido:muse:analyze
  - gido:muse:search
workflows:
  - name: "컨텍스트 주입 워크플로우"
    steps:
      - gido muse analyze
      - gido claude inject-context --query <topic>
      - 주입된 컨텍스트 검토
      - 컨텍스트와 함께 Claude Code 시작
---

# /gido:claude:inject-context - 컨텍스트 주입

## 개요

Claude Code 세션에 MUSE 학습 패턴을 주입합니다. 향상된 AI 지원을 위한 컨텍스트 지식을 제공합니다.

**핵심 원칙**: 컨텍스트 인식 AI. 더 나은 제안을 위해 Claude Code에 학습된 패턴에 대한 액세스를 제공하세요.

## 사용 시기

**다음 경우에 사용:**
- 도메인 지식으로 Claude Code 시작 시
- 특정 작업을 위한 컨텍스트 제공 시
- 높은 신뢰도 패턴 주입 시
- Claude Code와 학습된 패턴 공유 시

**다음 경우에 사용하지 마세요:**
- MUSE 파일 관리 시 (`/gido:muse:write` 사용)
- 새 패턴 분석 시 (`/gido:muse:analyze` 사용)
- 스킬로 패턴 진화 시 (`gido claude muse evolve` 사용)

## CLI 명령어

```bash
gido claude inject-context [options]
```

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|-------------|---------|
| `--query` | string | 필터링을 위한 검색 쿼리 | 모든 패턴 |
| `--domain` | string | 필터: rust, auth, database, api, test | 모든 도메인 |
| `--confidence` | number | 최소 신뢰도 (0-100) | 70 |
| `--format` | string | 출력: markdown, json, compact | markdown |
| `--limit` | number | 주입할 최대 패턴 수 | 50 |
| `--output` | path | stdout 대신 파일에 쓰기 | - |

## 사용 예시

### 모든 컨텍스트 주입

```bash
gido claude inject-context
```

**출력:**
```markdown
## Claude Code를 위한 MUSE 컨텍스트

### 프로젝트 정체성 (soul.md)
GIDO CLI: EARS + RFC 2119를 사용하는 스펙 주도 개발 도구

### 학습된 패턴 (142개)

#### 높은 신뢰도 (90%+)

1. **JWT 인증** (95%)
   - 15분 만료로 토큰 생성
   - API 인증에 사용
   - 도메인: authentication

2. **오류 전파** (92%)
   - Result 타입에 `?` 연산자 사용
   - 경계에서 오류 매핑
   - 도메인: rust

3. **비밀번호 해싱** (88%)
   - bcrypt를 12+ 라운드로 사용
   - 절대 평문 비밀번호 저장 금지
   - 도메인: authentication

#### 중간 신뢰도 (80-89%)

4. **트랜잭션 블록** (85%)
   - 데이터베이스 쓰기를 트랜잭션으로 래핑
   - Diesel 트랜잭션 API 사용
   - 도메인: database

5. **테스트 구성** (82%)
   - 테스트 이름: `*_test.rs`
   - `mod tests`로 그룹화
   - 도메인: testing

### 프로젝트 규칙
- K-TDD-001: 테스트 먼저 작성
- K-SPEC-001: requirements.md 따르기
- K-THINK-001: 영어로 생각하기

### 도메인 요약
- Authentication: 42개 패턴
- Database: 38개 패턴
- API Design: 35개 패턴
- Testing: 31개 패턴
```

### 쿼리로 주입

```bash
gido claude inject-context --query "authentication"
```

**출력:**
```markdown
## MUSE 컨텍스트: 인증

### 관련 패턴 (5개)

1. **JWT 토큰 생성** (95%, 42회 발생)
   ```rust
   let token = create_jwt_token(user.id, Duration::from_secs(900));
   ```
   사용자 인증 시 15분 만료 JWT 생성

2. **비밀번호 해싱** (88%, 15회 발생)
   ```rust
   let hash = bcrypt::hash(password, bcrypt::DEFAULT_COST)?;
   ```
   저장 전 항상 비밀번호 해싱

3. **토큰 검증** (82%, 28회 발생)
   ```rust
   let claims = validate_token(token)?;
   ```
   보안 라우트에서 JWT 검증

### 관련 스킬
- `.gido/muse/skills/authentication.md` (92% 신뢰도)

### 도메인 규칙
- 절대 평문 비밀번호 저장 금지
- 단기 토큰 사용 (15분)
- 모든 요청에서 토큰 검증

### 핵심 통찰
- 15분 만료 JWT 토큰은 보안과 UX의 균형
- 12+ 라운드 bcrypt는 업계 표준
- 토큰 검증은 미들웨어 계층에서 수행
```

### 높은 신뢰도만 주입

```bash
gido claude inject-context --confidence 90
```

**출력:**
```markdown
## 높은 신뢰도 MUSE 컨텍스트 (90%+)

### 선택된 패턴 (3개)

1. **JWT 토큰 생성** (95%)
   도메인: authentication
   트리거: 사용자 인증됨
   작업: 15분 만료로 토큰 생성

2. **Result 전파** (92%)
   도메인: rust
   트리거: 함수가 Result 반환
   작업: `?` 연산자 사용

3. **API 응답 형식** (91%)
   도메인: api
   트리거: JSON 응답 반환
   작업: 일관된 ApiResponse<T> 구조체 사용

### Claude Code 사용 준비 완료
  이 패턴들은 검증되고 신뢰할 수 있습니다
  자신 있게 사용하세요
```

### 도메인별 주입

```bash
gido claude inject-context --domain rust
```

**출력:**
```markdown
## MUSE 컨텍스트: Rust

### Rust 패턴 (67개)

#### 오류 처리 (10개 패턴)
- **Result 전파** (92%): `?` 연산자 사용
- **오류 매핑** (88%): 경계에서 `.map_err()`
- **사용자 정의 오류** (82%): `thiserror` derive 사용

#### 비동기 (12개 패턴)
- **Tokio 런타임** (89%): 진입점에 `#[tokio::main]`
- **비동기 트레이트** (85%): 트레이트 메서드에 `async_trait`
- **태스크 생성** (87%): 동시성에 `tokio::spawn()`

#### 데이터 구조 (15개 패턴)
- **빌더 패턴** (84%): 복잡한 구조체용
- **Clone vs Copy** (81%): 작은 타입에 Copy 구현
- **HashMap 사용** (86%): 일반적으로 BTreeMap보다 선호

### 코드 예시

#### 오류 처리
```rust
fn authenticate(id: Uuid) -> Result<Token, Error> {
    let user = get_user(id)?;           // ? 연산자 (92%)
    create_token(user)
}
```

#### 비동기 핸들러
```rust
#[tokio::main]
async fn main() {
    let listener = TcpListener::bind(...).await?;
    // ... (89%)
}
```

### Rust 특정 규칙
- 실패 가능한 연산에 Result<T, E> 사용
- 오류 전파에 `match`보다 `?` 선호
- 모든 오류 타입에 `Debug` 구현
```

### JSON 형식

```bash
gido claude inject-context --format json
```

**출력:**
```json
{
  "project": {
    "name": "GIDO CLI",
    "identity": "스펙 주도 개발 도구",
    "philosophy": "명확한 요구사항을 위한 EARS + RFC 2119"
  },
  "patterns": [
    {
      "id": "jwt_creation",
      "confidence": 0.95,
      "domain": "authentication",
      "trigger": "user_authenticated",
      "action": "create_jwt_token_with_15min_expiration",
      "occurrences": 42
    },
    {
      "id": "result_propagation",
      "confidence": 0.92,
      "domain": "rust",
      "trigger": "function_returns_result",
      "action": "use_question_operator",
      "occurrences": 67
    }
  ],
  "rules": [
    {
      "id": "K-TDD-001",
      "severity": "critical",
      "description": "코드 전에 테스트 작성"
    }
  ],
  "stats": {
    "total_patterns": 142,
    "high_confidence": 67,
    "injected_patterns": 50
  }
}
```

### 파일에 쓰기

```bash
gido claude inject-context --query "database" --output db-context.md
```

**출력:**
```markdown
✅ 파일에 데이터베이스 컨텍스트 주입 중...

### 발견된 패턴: 18개
### 신뢰도 임계값: 70%
### 출력: db-context.md

### 파일 내용 미리보기:
```markdown
## MUSE 컨텍스트: Database

### Diesel ORM 패턴 (38회 발생)
- 쿼리 구조 패턴
- 트랜잭션 블록
- 연결 풀링

[...]
```

### Claude Code에서 사용:
  cat db-context.md | pbcopy  # 클립보드에 복사
  # Claude Code에 붙여넣기
```

### 간결 형식

```bash
gido claude inject-context --format compact
```

**출력:**
```markdown
MUSE 컨텍스트:
- jwt_creation(95%,auth): 15분 JWT 토큰
- result_propagation(92%,rust): ? 연산자
- password_hashing(88%,auth): bcrypt 12+
- transaction_blocks(85%,db): Diesel 트랜잭션
- api_response(91%,api): ApiResponse<T>

규칙: K-TDD-001(테스트 우선), K-SPEC-001(스펙 따르기)
전체: 142개 패턴, 67개 높은 신뢰도
```

## 컨텍스트 형식

### Markdown 형식
다음에 최적: 사람 검토, 문서화, 직접 입력

**기능:**
- 구조화된 섹션
- 코드 예시
- 읽기 쉬운 형식

### JSON 형식
다음에 최적: 프로그래밍 방식 사용, API 통합

**기능:**
- 기계 판독 가능
- 구조화된 데이터
- 쉬운 파싱

### 간결 형식
다음에 최적: 빠른 참조, 최소 컨텍스트

**기능:**
- 간결함
- 토큰 효율적
- 빠른 스캔

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `gido claude muse` | MUSE 통합 명령어 |
| `/gido:muse:analyze` | 코드 패턴 분석 |
| `/gido:muse:search` | 특정 패턴 검색 |

## 팁

- **쿼리 사용**: 관련 컨텍스트를 위한 주제별 필터링
- **높은 신뢰도**: 검증된 패턴에 `--confidence 90` 사용
- **도메인 필터**: 특정 언어/영역에 `--domain` 사용
- **JSON 출력**: 프로그래밍 방식 Claude Code 통합에 사용
- **간결**: 토큰 수가 중요할 때 사용

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "패턴을 찾을 수 없음" | `--confidence` 낮추거나 쿼리 확장 |
| "컨텍스트가 너무 큼" | `--limit` 또는 `--format compact` 사용 |
| "도메인 결과 없음" | `gido muse list`로 사용 가능한 도메인 확인 |

## 종료 코드

| 코드 | 의미 | 작업 |
|------|---------|--------|
| 0 | 컨텍스트 주입됨 | Claude Code에서 사용 |
| 1 | 일치하는 패턴 없음 | 필터 조정 |
| 2 | 쓰기 실패 | 파일 권한 확인 |

## Claude Code 통합

### 수동 통합

```bash
# 1. 컨텍스트 생성
gido claude inject-context --query "rust" > rust-context.md

# 2. Claude Code에 붙여넣기:
"""
이러한 확립된 패턴으로 Rust 프로젝트를 작업 중입니다:

[rust-context.md 내용]

코드 제안 시 이 패턴들을 따르세요.
"""
```

### 프로그래밍 방식 통합

```bash
# JSON으로 내보내기
gido claude inject-context --format json > context.json

# Claude Code API와 함께 사용 (가능한 경우)
claude-code --context context.json
```

### 세션 템플릿

```bash
# 컨텍스트로 세션 생성
gido claude inject-context --query "authentication" \
  --output auth-context.txt

# 컨텍스트와 함께 Claude Code 시작
cat <<EOF | pbcopy
GIDO CLI에서 인증 작업 중입니다.

## 확립된 패턴:
$(cat auth-context.txt)

이 패턴들을 따르세요.
EOF

# Claude Code에 붙여넣기
```

## 컨텍스트 모범 사례

1. **구체적이세요**: 집중된 컨텍스트에 `--query` 사용
2. **높은 품질**: 프로덕션에 `--confidence 90` 사용
3. **토큰 효율적**: 큰 컨텍스트에 `--format compact` 사용
4. **최신 유지**: 중요한 변경 후 재생성
5. **버전 관리**: 재현성을 위해 컨텍스트 파일 커밋

## 도메인 키워드

| 도메인 | 키워드 | 예제 패턴 |
|--------|----------|------------------|
| rust | rust, error, async, tokio | Result 전파, 비동기 트레이트 |
| auth | auth, jwt, password, token | JWT 생성, 비밀번호 해싱 |
| database | db, sql, diesel, transaction | 트랜잭션 블록, 연결 풀링 |
| api | api, endpoint, handler, response | API 응답 형식, 오류 응답 |
| test | test, spec, mock, assert | 테스트 구성, 어서션 패턴 |
