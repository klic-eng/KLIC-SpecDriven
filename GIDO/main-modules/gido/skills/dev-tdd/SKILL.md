---
name: dev-tdd
description: TDD 사이클 관리. RED-GREEN-REFACTOR 워크플로우 실행.
disable-model-invocation: true
argument-hint: "[feature]"
---

# GIDO Dev TDD - TDD 사이클 관리

RED → GREEN → REFACTOR 사이클을 체계적으로 관리합니다.

## 사용법

```
/gido:dev-tdd auth-login    # 특정 기능 TDD 시작
/gido:dev-tdd --continue    # 중단된 TDD 재개
```

## TDD 단계

### 1. RED (실패하는 테스트)

```typescript
// 테스트 먼저 작성 - 반드시 실패해야 함
describe('login', () => {
  it('should return JWT token for valid credentials', async () => {
    const result = await login('user@test.com', 'password');
    expect(result.token).toBeDefined();
  });
});
```

### 2. GREEN (최소 구현)

```typescript
// 테스트 통과하는 최소한의 코드
async function login(email: string, password: string) {
  // 최소 구현
  return { token: 'jwt-token' };
}
```

### 3. REFACTOR (코드 정리)

```typescript
// 중복 제거, 가독성 개선, 패턴 적용
// 테스트는 여전히 통과해야 함
```

## 참조

- [superpowers/test-driven-development/](../superpowers/test-driven-development/)
