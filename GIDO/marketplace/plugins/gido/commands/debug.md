---
name: gido:debug
description: 5단계 프로세스로 버그를 체계적으로 디버깅할 때 사용
cli_command: gido debug [file] [options]
category: debug
arguments:
  - name: file
    description: 디버깅할 파일 (선택사항, 자동 감지)
    required: false
    type: string
  - name: --error
    description: 디버깅할 특정 에러 메시지
    required: false
    type: string
  - name: --trace
    description: 스택 트레이스 분석
    required: false
    type: boolean
examples:
  - command: gido debug
    description: 자동 감지로 디버깅
  - command: gido debug src/auth.rs
    description: 특정 파일 디버깅
  - command: gido debug --error "TypeError"
    description: 특정 에러 디버깅
related:
  - gido:fix
  - gido:code:review
  - gido:validate
workflows:
  - name: "디버깅 워크플로우"
    steps:
      - gido:debug
      - 근본 원인 식별
      - 최소 수정 적용
      - gido:validate
      - 테스트
---

# /gido:debug - 체계적 디버깅

## 개요

버그를 격리하고 수정하는 5단계 체계적 디버깅 프로세스입니다. 시행착오 대신 체계적인 문제 해결 방법을 사용합니다.

**핵심 원칙**: 체계적으로 디버깅하세요. 재현 → 분석 → 가설 → 검증 → 수정.

## 사용 시점

**다음 경우에 사용:**
- 버그 조사
- 에러 분석
- 실패 이해
- 근본 원인 분석
- 복잡한 문제

**다음 경우에는 사용하지 마세요:**
- 단순 에러 (대신 `gido fix` 사용)
- 타입 에러 (대신 `gido fix type` 사용)
- 빠른 수정 (대신 에디터 사용)

## CLI 명령어

```bash
gido debug [file] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `file` | string | 아니오 | 디버깅할 파일 (생략 시 자동 감지) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--error` | string | 특정 에러 메시지 | 자동 감지 |
| `--trace` | flag | 스택 트레이스 분석 | false |
| `--verbose` | flag | 상세 디버그 출력 | false |
| `--interactive` | flag | 대화형 디버깅 모드 | false |

## 5단계 디버깅 프로세스

### 1단계: 재현 (Reproduce)

버그를 일관되게 재현합니다:

```markdown
## 버그: 특수 문자가 있는 로그인 실패

### 재현 단계
1. /login으로 이동
2. 이메일 입력: test@example.com
3. 비밀번호 입력: P@$$w0rd!
4. 로그인 클릭

### 관찰된 동작
에러: 500 Internal Server Error
```

### 2단계: 분석 (Analyze)

에러와 스택 트레이스를 분석합니다:

```markdown
### 에러 분석

**에러 메시지**: `TypeError: Cannot read property 'hash' of undefined`

**스택 트레이스**:
```
at parsePassword (src/auth/login.ts:42)
at authenticate (src/auth/login.ts:28)
at loginHandler (src/api/auth.ts:88)
```

**분석**:
- 에러가 parsePassword 함수에서 발생
- hash 속성이 undefined
- 가능한 원인: salt 매개변수 누락
```

### 3단계: 가설 (Hypothesize)

가능한 근본 원인을 생성합니다:

```markdown
### 가설 (확률 순위)

1. **높은 확률 (85%)** - salt 매개변수 누락
   - 해시 함수에 salt가 필요하지만 제공되지 않음
   - 증거: hash 속성이 undefined

2. **중간 확률 (40%)** - 잘못된 비밀번호 형식
   - 특수 문자가 파서를 깨뜨림
   - 증거: 특수 문자에서 에러 발생

3. **낮은 확률 (10%)** - 환경 문제
   - crypto 라이브러리 누락
   - 증거: 더 일찍 실패할 것
```

### 4단계: 검증 (Verify)

각 가설을 테스트합니다:

```markdown
### 검증 테스트

#### 가설 1: salt 누락 (높음)
```bash
# 테스트: salt 매개변수 추가
- const hash = crypto.hash(password);
+ const hash = crypto.hash(password, salt);
```
결과: ✅ 수정으로 버그 재현

#### 가설 2: 잘못된 형식 (중간)
```bash
# 테스트: 먼저 입력 sanitize
- const hash = crypto.hash(password);
+ const hash = crypto.hash(sanitize(password));
```
결과: ❌ 버그가 계속 발생

### 결론
가설 1 확인됨: salt 매개변수 누락
```

### 5단계: 수정 (Fix)

최소 수정을 적용합니다:

```diff
### 적용된 수정
- const hash = crypto.hash(password);
+ const hash = crypto.hash(password, config.salt);
```

### 검증
```bash
✅ 수정 적용됨
✅ 버그가 더 이상 재현되지 않음
✅ 테스트: 24/24 통과
✅ 엣지 케이스 테스트됨
```

## 사용 예시

### 자동 감지 및 디버깅

```bash
gido debug
```

최근 에러를 자동 감지하고 디버깅을 시작합니다.

### 특정 파일 디버깅

```bash
gido debug src/auth/login.rs
```

디버깅을 특정 파일에 집중합니다.

### 특정 에러 디버깅

```bash
gido debug --error "TypeError: Cannot read property"
```

이 에러의 모든 인스턴스를 조사합니다.

### 스택 트레이스 분석

```bash
gido debug --trace
```

근본 원인을 위해 스택 트레이스를 분석합니다.

### 대화형 디버깅

```bash
gido debug --interactive
```

대화형으로 디버깅 프로세스를 안내합니다.

## 디버깅 패턴

### 1. 이진 검색 디버깅

검색 공간을 절반으로 나누어 문제를 격리:

```bash
# 1. 코드 절반 주석 처리
# 2. 버그가 여전히 발생하는지 테스트
# 3. 관련 절반 유지, 다른 절반 폐기
# 4. 버그가 격리될 때까지 반복
```

### 2. 오리 덕 디버깅

논리 에러를 찾기 위해 코드를 줄별로 설명:

```bash
gido debug --interactive --method rubber-duck
```

### 3. Null 포인터 분석

undefined/null 값을 추적:

```
Error: Cannot read property 'x' of undefined
       ↑
    undefined 변수를 찾아 거슬러 올라가기
```

### 4. 동시성 버그

경쟁 조건과 타이밍 이슈 디버깅:

```bash
# 경쟁을 식별하기 위해 로깅 추가
# 실행을 일시 중지하기 위해 디버거 사용
# 타이밍 이슈를 노출하기 위해 지연 추가
```

## 디버그 출력

### 전체 디버그 보고서

```bash
gido debug src/auth/login.rs --verbose
```

**출력:**
```markdown
## 디버그 보고서: src/auth/login.rs

### 버그 요약
- **설명**: 비밀번호의 특수 문자로 로그인 실패
- **심각도**: HIGH (인증 중단)
- **빈도**: 항상 (100% 재현 가능)

### 재현
- **단계**: 위 참조
- **환경**: Production, Node 18, PostgreSQL 14
- **데이터**: test@example.com / P@$$w0rd!

### 근본 원인
- **위치**: src/auth/login.ts:42
- **이슈**: 해시 함수에 salt 매개변수 누락
- **유형**: 필수 매개변수 누락

### 적용된 수정
```diff
- const hash = crypto.hash(password);
+ const hash = crypto.hash(password, config.salt);
```

### 검증
- ✅ 버그 수정됨
- ✅ 모든 테스트 통과
- ✅ 엣지 케이스 포함
- ✅ 회귀 도입 없음

### 소요 시간
- 분석: 15분
- 수정: 2분
- 검증: 8분
- **총계**: 25분
```

## 에러 카테고리

### 심각도별

| 심각도 | 설명 | 조치 시간 |
|----------|-------------|-------------|
| CRITICAL | 애플리케이션 중단 | 즉시 |
| HIGH | 주요 기능 중단 | 4시간 내 |
| MEDIUM | 사소한 기능 중단 | 24시간 내 |
| LOW | 미적 문제 | 편리할 때 |

### 유형별

| 유형 | 예시 | 디버그 접근법 |
|------|----------|---------------|
| 논리 | 잘못된 알고리즘, 엣지 케이스 | 오리 덕, 추적 |
| 상태 | 예상치 못한 상태, 경쟁 조건 | 로깅, 중단점 |
| 타입 | 타입 불일치, null 참조 | 타입 검사기, null 검사 |
| 환경 | 누락된 deps, 설정 이슈 | 환경 확인 |

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:fix` | 빠른 에러 수정 |
| `/gido:code:review` | 이슈용 코드 검토 |
| `/gido:validate` | 수정 후 검증 |

## 팁

- **먼저 재현**: 일관된 재현이 핵심
- **메모 작성**: 각 단계와 관찰 사항 기록
- **한 번에 하나의 변경**: 변수 격리
- **버전 관리 사용**: 버그 도입 시점 찾기 위한 git bisect
- **로깅 추가**: 조사를 위한 전략적 로깅

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "재현할 수 없음" | 보고자로부터 정확한 재현 단계 얻기 |
| "여러 원인" | 개별 이슈로 분해 |
| "간헐적 버그" | 로깅 추가, 디버거 사용, 스트레스 테스트 |
| "스택 트레이스 없음" | 더 나은 에러 보고 활성화 |

## 종료 코드

| 코드 | 의미 | 동작 |
|------|---------|--------|
| 0 | 디버그 완료, 수정 적용됨 | 테스트 실행 |
| 1 | 버그를 재현할 수 없음 | 더 나은 재현 단계 얻기 |
| 2 | 근본 원인을 찾을 수 없음 | 더 깊은 분석 도구 사용 |
| 3 | 수정 실패 | 대안 수정 시도 |

## 디버그 모범 사례

### 1. 문서화

```markdown
## 버그 보고서 템플릿

### 버그 설명
잘못된 내용에 대한 명확한 설명

### 재현 단계
1. 첫 번째 단계
2. 두 번째 단계
3. 세 번째 단계

### 예상 동작
일어나야 하는 일

### 실제 동작
실제로 일어난 일

### 환경
- OS:
- 버전:
- 브라우저/런타임:
```

### 2. 체계적 프로세스

```
1. 재현 ✅
2. 분석 ✅
3. 가설 ✅
4. 검증 ✅
5. 수정 ✅
```

### 3. 수정 검증

- 최소 변경만
- 기능 추가 없음
- 테스트 여전히 통과
- 회귀 없음
- 스펙 준수 유지

### 4. 예방

- 버그 시나리오용 단위 테스트 추가
- 문서화 업데이트
- 엣지 케이스용 검증 추가
- 동일한 이슈로 유사 코드 검토

## Git Bisect

시간이 지나며 도입된 버그:

```bash
# 버그가 도입된 시점 찾기
git bisect start
git bisect bad HEAD    # 현재 버전에 버그
git bisect good v1.0.0  # 알려진 좋은 버전
git bisect run        # 커밋 자동 찾기

# 결과: abc1234에서 버그 도입됨
```

## 성능 디버깅

성능 이슈 디버깅:

```bash
gido debug --type performance --file src/api/handler.rs
```

**접근법:**
1. 느린 함수 찾기 위해 프로파일링
2. 복잡도 분석
3. 데이터베이스 쿼리 확인
4. 알고리즘 효율성 검토
5. 적절하면 캐싱 추가
```
