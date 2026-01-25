---
name: gido:tdd
description: TDD 사이클 실행 (RED → GREEN → REFACTOR)
arguments:
  - name: feature
    description: 기능명 (예: post-editor)
    required: false
  - name: --coverage
    description: 커버리지 리포트 포함
    required: false
  - name: --watch
    description: 파일 변경 감시 모드
    required: false
---

# /gido:tdd - 테스트 주도 개발

TDD 사이클을 실행합니다.

## TDD 사이클

```
┌─────────────────────────────────────┐
│           1. RED (실패)             │
│   실패하는 테스트 먼저 작성         │
│   - 요구사항 기반 테스트 케이스     │
│   - 테스트 실행 → 반드시 실패       │
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│          2. GREEN (통과)            │
│   테스트 통과하는 최소 코드 작성    │
│   - 가장 단순한 구현                │
│   - 테스트 실행 → 통과 확인         │
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│        3. REFACTOR (개선)           │
│   코드 품질 개선 (테스트 유지)      │
│   - 중복 제거, 명명 개선            │
│   - 테스트 실행 → 여전히 통과       │
└─────────────────────────────────────┘
```

## 실행 단계

### 1. 요구사항 확인

```markdown
AUTH-001: 로그인
WHEN 사용자가 유효한 자격증명을 제출하면
THE SYSTEM SHALL JWT 토큰을 반환해야 한다 (MUST)
```

### 2. RED: 테스트 작성

```typescript
describe('로그인 API', () => {
  it('유효한 자격증명 시 JWT 토큰 반환', async () => {
    const response = await login({
      email: 'test@example.com',
      password: 'validPassword'
    });

    expect(response.status).toBe(200);
    expect(response.body.token).toBeDefined();
  });
});
```

### 3. GREEN: 최소 구현

```typescript
async function login(credentials) {
  // 최소 구현
  return {
    status: 200,
    body: { token: 'jwt-token' }
  };
}
```

### 4. REFACTOR: 개선

```typescript
async function login(credentials: LoginCredentials): Promise<LoginResponse> {
  const user = await validateCredentials(credentials);
  const token = await generateJWT(user);
  return { status: 200, body: { token } };
}
```

## Constitution 규칙

⚠️ 반드시 준수:

- **TEST_001**: 프로덕션 코드 전에 실패하는 테스트 작성 필수
- **TEST_002**: 테스트 없이 머지 금지

## 출력 형식

```markdown
## TDD 진행: post-editor

### 현재 사이클: EDIT-001 콘텐츠 저장

| 단계 | 상태 | 파일 |
|------|------|------|
| RED | ✅ 완료 | login.test.ts |
| GREEN | 🔄 진행 중 | login.ts |
| REFACTOR | ⏳ 대기 | - |

### 커버리지: 72% → 80% 목표
```

## 사용 예시

```bash
# 기본 TDD 사이클
/gido:tdd post-editor

# 커버리지 리포트 포함
/gido:tdd post-editor --coverage

# 파일 감시 모드
/gido:tdd --watch
```

## 워크플로우 위임

| 워크플로우 | 위임 대상 |
|-----------|----------|
| 모든 경우 | ECC tdd-guide 에이전트 |

> TDD는 항상 ECC의 tdd-guide 에이전트를 사용합니다.

## 다음 단계

TDD 완료 후:
1. `/gido:verify` - 검증
2. `/gido:review` - 코드 리뷰
