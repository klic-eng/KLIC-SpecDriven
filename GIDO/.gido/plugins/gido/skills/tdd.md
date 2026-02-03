# GIDO TDD Guide

Test-Driven Development 사이클 실행 가이드입니다.

## TDD Cycle

```
    +------------------+
    |    1. RED        |
    | Write failing    |
    | test first       |
    +--------+---------+
             |
             v
    +------------------+
    |    2. GREEN      |
    | Write minimum    |
    | code to pass     |
    +--------+---------+
             |
             v
    +------------------+
    |   3. REFACTOR    |
    | Improve code     |
    | (keep tests)     |
    +--------+---------+
             |
             +---> Loop back to RED
```

## Step-by-Step Process

### 1. RED: Write Failing Test

Start with the requirement:
```markdown
AUTH-001: Login
WHEN user submits valid credentials
THE SYSTEM SHALL return JWT token (MUST)
```

Write test first:
```typescript
describe('Login API', () => {
  it('returns JWT token for valid credentials', async () => {
    const response = await login({
      email: 'test@example.com',
      password: 'validPassword123'
    });

    expect(response.status).toBe(200);
    expect(response.body.token).toBeDefined();
    expect(response.body.token).toMatch(/^eyJ/); // JWT format
  });

  it('returns 401 for invalid credentials', async () => {
    const response = await login({
      email: 'test@example.com',
      password: 'wrongPassword'
    });

    expect(response.status).toBe(401);
    expect(response.body.error).toBe('Invalid credentials');
  });
});
```

Run test - should FAIL (RED).

### 2. GREEN: Minimum Implementation

Write minimum code to pass:
```typescript
async function login(credentials) {
  const user = await db.users.findByEmail(credentials.email);

  if (!user || !await verifyPassword(credentials.password, user.passwordHash)) {
    return { status: 401, body: { error: 'Invalid credentials' } };
  }

  const token = jwt.sign({ userId: user.id }, SECRET, { expiresIn: '24h' });
  return { status: 200, body: { token } };
}
```

Run test - should PASS (GREEN).

### 3. REFACTOR: Improve Quality

Improve code while keeping tests passing:
```typescript
interface LoginCredentials {
  email: string;
  password: string;
}

interface LoginResponse {
  status: number;
  body: { token?: string; error?: string };
}

async function login(credentials: LoginCredentials): Promise<LoginResponse> {
  const user = await findUserByEmail(credentials.email);

  if (!user) {
    return unauthorizedResponse();
  }

  const isValidPassword = await verifyPassword(
    credentials.password,
    user.passwordHash
  );

  if (!isValidPassword) {
    return unauthorizedResponse();
  }

  const token = generateJWT(user);
  return successResponse(token);
}

function unauthorizedResponse(): LoginResponse {
  return { status: 401, body: { error: 'Invalid credentials' } };
}

function successResponse(token: string): LoginResponse {
  return { status: 200, body: { token } };
}
```

Run test - should still PASS.

## Constitution Rules

| Rule | Description |
|------|-------------|
| K-TDD-001 | Write failing test BEFORE production code |
| K-TDD-002 | No merge without tests |

## Coverage Target

- Minimum: 80% line coverage
- Ideal: 90%+ with edge cases covered

## Test Categories

1. **Unit Tests**: Individual functions
2. **Integration Tests**: Component interactions
3. **E2E Tests**: Full workflow verification

## Best Practices

1. One assertion per test (when possible)
2. Descriptive test names
3. Arrange-Act-Assert pattern
4. Mock external dependencies
5. Test edge cases and error paths
