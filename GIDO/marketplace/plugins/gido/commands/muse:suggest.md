---
name: gido:muse:suggest
description: 학습된 패턴에서 제안 생성 시 사용 (SKILL.md, rules, hooks)
cli_command: gido muse suggest [options]
category: muse
arguments:
  - name: --analyze
    description: 제안 전 패턴 분석
    required: false
    type: boolean
  - name: --type
    description: 제안 유형 (skill, rule, hook, all)
    required: false
    type: string
  - name: --confidence
    description: 최소 신뢰도 임계값 (0-100)
    required: false
    type: number
examples:
  - command: gido muse suggest --analyze
    description: 분석 및 제안 생성
  - command: gido muse suggest --type skill --confidence 90
    description: 높은 신뢰도 스킬만 제안
related:
  - gido:muse:analyze
  - gido:muse:suggestions
  - gido:muse:evolve
workflows:
  - name: "MUSE 제안 워크플로우"
    steps:
      - gido:muse:analyze
      - gido:muse:suggest
      - 제안 검토
      - gido:muse:evolve 또는 gido:muse:append
---

# /gido:muse:suggest - 제안 생성

## 개요

학습된 MUSE 패턴에서 제안을 생성합니다. 높은 신뢰도 패턴을 기반으로 SKILL.md 파일, 규칙, 훅을 생성합니다.

**핵심 원칙**: 패턴 주도 자동화. 학습된 패턴을 실행 가능한 제안으로 변환하세요.

## 사용 시기

**다음 경우에 사용:**
- 패턴을 재사용 스킬로 변환 시
- 패턴에서 강제 가능한 규칙 생성 시
- 자동화 훅 설정 시
- 학습된 지식 검토 시
- 패턴 진화 계획 시

**다음 경우에 사용하지 마세요:**
- 기존 제안 읽기 시 (`/gido:muse:suggestions` 사용)
- 패턴 분석 시 (`/gido:muse:analyze` 사용)
- 메모리에 직접 추가 시 (`/gido:muse:append` 사용)

## CLI 명령어

```bash
gido muse suggest [options]
```

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|-------------|---------|
| `--analyze` | flag | 제안 전 패턴 분석 | false |
| `--type` | string | 필터: skill, rule, hook, all | all |
| `--confidence` | number | 최소 신뢰도 (0-100) | 70 |
| `--limit` | number | 생성할 최대 제안 수 | 20 |
| `--interactive` | flag | 확인과 함께 대화형 모드 | false |
| `--apply` | flag | 높은 신뢰도 제안 자동 적용 | false |

## 제안 유형

| 유형 | 출력 | 신뢰도 임계값 | 사용 사례 |
|------|--------|---------------------|----------|
| skill | SKILL.md 파일 | 80%+ | 재사용 가능한 기능 |
| rule | .toml 규칙 | 85%+ | 강제 가능한 표준 |
| hook | .json 훅 | 75%+ | 이벤트 자동화 |

## 사용 예시

### 모든 제안 생성

```bash
gido muse suggest
```

**출력:**
```markdown
✅ 학습된 패턴에서 제안 생성 중...

### 패턴 분석
  전체 패턴: 142개
  높은 신뢰도 (80%+): 67개
  중간 신뢰도 (70-79%): 45개

### 생성된 제안: 8개

#### SKILL 제안 (5개)
  ✅ authentication.md (12개 패턴, 92% 신뢰도)
  ✅ database.md (18개 패턴, 88% 신뢰도)
  ✅ testing.md (8개 패턴, 85% 신뢰도)
  ✅ api-endpoint.md (15개 패턴, 83% 신뢰도)
  ✅ error-handling.md (9개 패턴, 81% 신뢰도)

#### 규칙 제안 (2개)
  ✅ K-ERROR-001 (67회 발생, 95% 신뢰도)
  ✅ K-AUTH-001 (42회 발생, 88% 신뢰도)

#### 훅 제안 (1개)
  ✅ post-edit:format-code (23회 발생, 82% 신뢰도)

### 다음 단계:
  제안 검토: gido muse suggestions
  제안 적용: gido muse suggest --apply
  수동 진화: gido muse evolve
```

### 분석 및 제안

```bash
gido muse suggest --analyze
```

**출력:**
```markdown
✅ 제안 전 패턴 분석 중...

### 분석 단계
  instincts.jsonl 스캔 중... 156개 패턴
  도메인별 클러스터링 중... 8개 도메인
  신뢰도 계산 중... 완료

### 발견된 패턴 클러스터
  Authentication: 42개 패턴 (85% 평균 신뢰도)
  Database: 38개 패턴 (82% 평균 신뢰도)
  API Design: 35개 패턴 (78% 평균 신뢰도)
  Testing: 31개 패턴 (75% 평균 신뢰도)
  Error Handling: 10개 패턴 (92% 평균 신뢰도)

### 제안 생성 중...

### 높은 가치 제안
  🔥 error-handling.md - 92% 신뢰도, 10개 패턴
     → 권장: SKILL로 생성
     → 영향: 높음 (중요한 실무)

  🔥 authentication.md - 85% 신뢰도, 42개 패턴
     → 권장: SKILL로 생성
     → 영향: 높음 (보안 중요)
```

### 유형별 필터

```bash
gido muse suggest --type skill
```

**출력:**
```markdown
✅ 스킬 제안만 생성 중...

### 스킬 제안: 5개

1. **error-handling** (92% 신뢰도)
   - 67회 발생에서 10개 패턴
   - Rust Result 타입 오류 전파
   - 권장: SKILL.md 생성

2. **authentication** (85% 신뢰도)
   - 인증 모듈에서 42개 패턴
   - JWT, 비밀번호 해싱, 토큰 검증
   - 권장: SKILL.md 생성

3. **database** (88% 신뢰도)
   - 데이터 계층에서 18개 패턴
   - Diesel ORM, 트랜잭션, 풀링
   - 권장: SKILL.md 생성

### 이 스킬들을 생성하려면 --apply 사용
```

### 높은 신뢰도만

```bash
gido muse suggest --confidence 90
```

**출력:**
```markdown
✅ 높은 신뢰도 제안 생성 중 (90%+)...

### 자격 있는 제안: 2개

#### SKILL: error-handling (95% 신뢰도)
**패턴**: 10개
**발생**: 67회
**출처**: 코드 분석

**권장 작업**: SKILL.md 생성
**이유**: 코드베이스 전체의 일관된 패턴

#### RULE: K-ERROR-001 (92% 신뢰도)
**패턴**: Result 전파에 `?` 연산자 사용
**발생**: 67회
**강제 가능**: 예

**권장 작업**: quality.toml 규칙 생성
**이유**: 명확하고, 일관되며, 자동화된 검사
```

### 대화형 모드

```bash
gido muse suggest --interactive
```

**출력:**
```markdown
✅ 대화형 제안 모드...

### 제안 1/5: error-handling SKILL
신뢰도: 92% | 패턴: 10개

67회의 Result 오류 처리 발생 기반:
- 전파를 위한 `?` 연산자 사용
- `.map_err()`로 오류 매핑
- 경계에서 오류 변환

이 스킬을 생성하시겠습니까? [Y/n/a/d/?]
  Y = 예, 생성
  n = 아니오, 건너뜀
  a = 나머지 모두 적용
  d = 세부 정보 표시
  ? = 도움말

> Y

✅ 생성됨: .gido/muse/skills/error-handling.md

### 제안 2/5: authentication SKILL
신뢰도: 85% | 패턴: 42개

이 스킬을 생성하시겠습니까? [Y/n/a/d/?]
> d

### 세부 정보:
패턴:
- jwt_creation (95%, 42회 발생)
- password_hashing (88%, 15회 발생)
- token_validation (82%, 28회 발생)

예시:
```rust
let token = create_jwt_token(user.id, Duration::from_secs(900));
```

이 스킬을 생성하시겠습니까? [Y/n/a/d/?]
> Y

✅ 생성됨: .gido/muse/skills/authentication.md
```

### 높은 신뢰도 자동 적용

```bash
gido muse suggest --confidence 90 --apply
```

**출력:**
```markdown
✅ 높은 신뢰도 제안 자동 적용 중 (90%+)...

### 2개 제안 적용 중

1. error-handling SKILL
   ✅ 생성됨: .gido/muse/skills/error-handling.md
   ✅ skills/index.toml에 추가됨

2. K-ERROR-001 규칙
   ✅ 생성됨: .gido/muse/rules/error-propagation.toml
   ✅ quality.toml에 추가됨

### 적용됨: 2/2
### 건너뜀: 0
### 실패: 0

### 적용 항목 검토:
  gido muse list --type skills
  gido muse list --type rules
```

## 제안 기준

### 스킬 생성

| 기준 | 임계값 | 설명 |
|----------|-----------|-------------|
| 패턴 수 | 5개 이상 | 스킬 형성 최소 패턴 |
| 신뢰도 | 80% 이상 | 패턴 신뢰성 |
| 발생 | 10회 이상 | 실제 사용 |
| 도메인 | 고유 | 명확한 도메인 경계 |

**예시:**
```
패턴: JWT 토큰 생성
발생: 42회
신뢰도: 95%
도메인: authentication
→ CREATE: authentication.md SKILL
```

### 규칙 생성

| 기준 | 임계값 | 설명 |
|----------|-----------|-------------|
| 패턴 수 | 3개 이상 | 최소 패턴 |
| 신뢰도 | 85% 이상 | 높은 신뢰성 |
| 강제 가능 | 예 | 자동 확인 가능 |
| 명확한 위반 | 예 | 쉽게 감지 |

**예시:**
```
패턴: Result 전파에 `?` 사용
발생: 67회
신뢰도: 92%
강제 가능: 예 (AST 확인)
→ CREATE: K-ERROR-001 규칙
```

### 훅 생성

| 기준 | 임계값 | 설명 |
|----------|-----------|-------------|
| 트리거 | 명확함 | 이벤트 유형 식별됨 |
| 작업 | 스크립트 가능 | 자동화 가능 |
| 신뢰도 | 75% 이상 | 합리적 신뢰성 |
| 안전성 | 높음 | 워크플로우 방해 안 함 |

**예시:**
```
트리거: 파일 편집 후
작업: rustfmt로 코드 포맷
신뢰도: 82%
안전성: 높음 (포맷만)
→ CREATE: post-edit:format 훅
```

## 제안 형식

### SKILL.md 템플릿

```markdown
---
name: error-handling
description: Rust 오류 처리 패턴
confidence: 92
patterns: 10
occurrences: 67
domain: rust
---

# 오류 처리 스킬

## 패턴: Result 전파

Result 타입 오류 전파에 `?` 연산자를 사용하세요.

**발생**: 67회
**신뢰도**: 95%

```rust
fn authenticate(user_id: Uuid) -> Result<Token, Error> {
    let user = get_user(user_id)?;  // ? 연산자
    create_token(user)
}
```

## 패턴: 오류 매핑

모듈 경계에서 오류를 변환하세요.
```

### 규칙 템플릿

```toml
[rule]
id = "K-ERROR-001"
name = "result-propagation"
severity = "high"
confidence = 92

[rule.pattern]
description = "Result 전파에 ? 연산자 사용"
occurrences = 67

[rule.check]
type = "ast"
pattern = "question_operator"
```

### 훅 템플릿

```json
{
  "id": "post-edit:format",
  "event": "PostToolUse",
  "trigger": {
    "tool": "Write",
    "extension": ".rs"
  },
  "action": {
    "command": "rustfmt",
    "args": ["$FILE"]
  },
  "confidence": 0.82
}
```

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:muse:analyze` | 패턴 분석 |
| `/gido:muse:suggestions` | 보류 중인 제안 나열 |
| `/gido:muse:evolve` | 명령어/에이전트로 패턴 진화 |

## 팁

- **높은 신뢰도**: 프로덕션 준비 제안에 `--confidence 90` 사용
- **대화형 모드**: 선택적 적용에 `--interactive` 사용
- **먼저 검토**: `--apply`로 적용하기 전에 제안 나열
- **패턴 품질**: 더 높은 신뢰도 = 더 신뢰할 수 있는 패턴
- **도메인 집중**: 특정 영역 집중에 `--type` 사용

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "제안 없음" | 먼저 `gido muse analyze` 실행 또는 `--confidence` 낮추기 |
| "너무 많은 제안" | `--confidence` 높이기 또는 `--limit` 사용 |
| "낮은 품질 스킬" | 패턴 출처 검토, 도메인별 필터링 |
| "훅 생성 실패" | 스크립트 경로와 권한 확인 |

## 종료 코드

| 코드 | 의미 | 작업 |
|------|---------|--------|
| 0 | 제안 생성됨 | 검토 및 적용 |
| 1 | 패턴을 찾을 수 없음 | `gido muse analyze` 실행 |
| 2 | 자격 있는 제안 없음 | 신뢰도 임계값 낮추기 |
| 3 | 분석 실패 | MUSE 파일 확인 |
| 4 | 적용 실패 | 파일 권한 확인 |

## 신뢰도 수준

| 수준 | 범위 | 작업 |
|-------|-------|--------|
| 매우 높음 | 95-100% | 검토 없이 자동 적용 |
| 높음 | 90-94% | 로깅과 함께 자동 적용 |
| 중간 | 80-89% | 적용 전 검토 |
| 낮음 | 70-79% | 수동 검토만 |
| 매우 낮음 | <70% | 무시 |

## 워크플로우 예시

### 일일 학습 워크플로우

```bash
# 1. 최근 코드 분석
gido muse analyze

# 2. 제안 생성
gido muse suggest --confidence 85

# 3. 제안 검토
gido muse suggestions

# 4. 높은 신뢰도 적용
gido muse suggest --confidence 90 --apply

# 5. 나머지 진화
gido muse evolve --interactive
```

### 주간 검토 워크플로우

```bash
# 1. 전체 분석
gido muse analyze --full

# 2. 모든 제안 유형
gido muse suggest --type all

# 3. 대화형 검토
gido muse suggest --interactive

# 4. 메모리 업데이트
gido muse append --type heartbeat --content "주간 검토: 12개 새 스킬 생성됨"
```

## 패턴 진화

suggest 명령은 패턴 진화의 첫 단계입니다:

```
instincts.jsonl (원시 패턴)
    ↓
gido muse suggest (제안 생성)
    ↓
SKILL.md / rules / hooks (구조화된 지식)
    ↓
gido muse evolve (명령어/에이전트로 완전 진화)
```
