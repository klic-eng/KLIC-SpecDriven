## Impact Scope

### Direct Impact

Components that directly reference the target:
- Functions calling this function
- Modules importing this module
- Tests testing this code
- API endpoints using this service

### Indirect Impact

Components transitively affected:
- Callers of callers
- Downstream dependencies
- Dependent features

### Test Impact

Tests affected by changes:
- Unit tests for target
- Integration tests using target
- E2E tests covering target functionality

## 영향 분석: user-auth

### 직접적 영향 (5개 컴포넌트)

| 컴포넌트 | 타입 | 위험도 | 조치 |
|-----------|------|------|--------|
| src/api/auth.rs | API 엔드포인트 | 높음 | 토큰 처리 검토 |
| src/middleware/auth.rs | 미들웨어 | 높음 | 인증 확인 업데이트 |
| tests/auth_test.rs | 테스트 | 중간 | 테스트 케이스 업데이트 |
| src/services/user.rs | 서비스 | 중간 | 인증 흐름 확인 |
| web/src/pages/Login.tsx | 프론트엔드 | 낮음 | API 호출 확인 |

### 간접적 영향 (3개 컴포넌트)

| 컴포넌트 | 경로 | 위험도 |
|-----------|------|------|
| 결제 흐름 | → api/auth → services/payment | 중간 |
| 관리 패널 | → middleware/auth → admin/routes | 낮음 |
| 사용자 프로필 | → services/user → api/profile | 낮음 |

### Test Impact (4 tests)

| Test | File | Status |
|------|------|--------|
| test_login | tests/auth_test.rs:15 | Needs update |
| test_token_refresh | tests/auth_test.rs:42 | Needs update |
| test_logout | tests/auth_test.rs:67 | OK |
| test_auth_middleware | tests/middleware_test.rs:23 | Needs review |

### Estimated Effort
- High risk changes: 2
- Medium risk changes: 3
- Tests to update: 2
- **Total effort**: ~4 hours

### Recommendations
1. Update middleware/auth.rs for new token format
2. Add tests for token refresh edge cases
3. Verify payment flow integration
```

### Reverse Analysis (What Affects This)

```bash
gido analyze impact file:src/auth.rs --reverse
```

Shows what would break if src/auth.rs changes.

### Dependency Graph (Mermaid)

```bash
gido analyze impact file:src/auth.rs --format mermaid
```

**Output:**
```mermaid
graph TD
    A[src/auth.rs] --> B[src/api/auth.rs]
    A --> C[src/middleware/auth.rs]
    A --> D[src/services/user.rs]
    B --> E[web/src/pages/Login.tsx]
    C --> F[src/routes/admin.rs]
    D --> G[src/services/payment.rs]
```

### Deep Analysis

```bash
gido analyze impact spec:user-auth --depth 5
```

Analyzes 5 levels of dependencies.

### Simulation Mode

```bash
gido analyze impact spec:user-auth --simulate
```

Shows impact without making any changes.

## Impact Levels

| Level | Description | Example |
|-------|-------------|---------|
| **CRITICAL** | Breaking change for many components | Auth service API change |
| **HIGH** | Affects multiple components | Database schema change |
| **MEDIUM** | Affects some components | Utility function change |
| **LOW** | Minimal impact | Comment update, typo fix |

## Risk Assessment

### Change Risk Matrix

| Impact | Likelihood | Risk | Action |
|--------|------------|------|--------|
| High | High | CRITICAL | Block, extensive testing |
| High | Medium | HIGH | Careful review, full test suite |
| High | Low | MEDIUM | Review, targeted tests |
| Medium | High | MEDIUM | Review, targeted tests |
| Medium | Medium | LOW | Review |
| Low | Any | LOW | Standard process |

## Workflow Context

```mermaid
graph LR
    A[Plan Change] --> B["/gido:analyze:impact"]
    B --> C{Review Impact}
    C -->|CRITICAL| D[Reconsider]
    C -->|HIGH| E[Plan Tests]
    C -->|MEDIUM/LOW| F[Implement]
    E --> F
    F --> G[Run Tests]
```

## Impact Analysis Checklist

Before making changes:
- [ ] Forward analysis complete
- [ ] Reverse analysis complete
- [ ] Test impact assessed
- [ ] Effort estimated
- [ ] High-risk components identified
- [ ] Tests planned for affected areas


### Use Case 1: Spec Change Impact

```bash
# Planning to add MFA to auth
gido analyze impact spec:user-auth

# Result: Shows 8 components affected
# Decision: Plan for 1 day of testing
```

### Use Case 2: Refactoring Impact

```bash
# Refactoring auth service
gido analyze impact file:src/auth.rs --reverse

# Result: 12 components depend on auth.rs
# Decision: Create feature branch, extensive tests
```

### Use Case 3: Risk Assessment

```bash
# Before changing database schema
gido analyze impact spec:database --depth 5

# Result: 25+ components affected at depth 5
# Decision: Schedule migration window, create rollback plan
```

> 📎 [Exit Codes](references/exit-codes.md)
