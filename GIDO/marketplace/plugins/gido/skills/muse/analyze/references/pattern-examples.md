## Pattern: Authentication Flow

### When to Use
User login, token validation, session management

### Implementation
1. Validate credentials
2. Generate JWT token
3. Return to client

### Files
- src/auth/login.rs
- src/auth/token.rs
- tests/auth_test.rs
```

**Examples:**
- API endpoint patterns
- Database query patterns
- Frontend component patterns
- Test organization patterns

### 3. Rules (코딩 규칙)

Enforceable coding standards:

```json
{
  "rule": "K-QUAL-001",
  "name": "Cyclomatic Complexity Limit",
  "check": "count decision points in function",
  "limit": 10,
  "severity": "high",
  "autofix": "extract smaller functions"
}
```

**Examples:**
- Complexity limits
- Security requirements
- Performance guidelines
- Testing standards

### 4. Hooks (이벤트 후크)

Trigger points for automation:

```json
{
  "event": "pre_tool_use",
  "condition": "tool == 'Write' && file.endsWith('.ts')",
  "action": "run_prettier",
  "enabled": true
}
```

**Examples:**
- Pre-commit validation
- Post-edit formatting
- Test execution triggers
- Documentation generation

