## MUSE Context: Authentication

### Related Patterns (5)

1. **JWT Token Creation** (95%, 42 occurrences)
   ```rust
   let token = create_jwt_token(user.id, Duration::from_secs(900));
   ```
   When user authenticates, create JWT with 15min expiration

2. **Password Hashing** (88%, 15 occurrences)
   ```rust
   let hash = bcrypt::hash(password, bcrypt::DEFAULT_COST)?;
   ```
   Always hash passwords before storage

3. **Token Validation** (82%, 28 occurrences)
   ```rust
   let claims = validate_token(token)?;
   ```
   Validate JWT on protected routes

### Related Skills
- `.gido/muse/skills/authentication.md` (92% confidence)

### Domain Rules
- Never store plain passwords
- Use short-lived tokens (15min)
- Validate tokens on every request

### Key Insights
- JWT tokens with 15min expiration balance security and UX
- bcrypt with 12+ rounds is industry standard
- Token validation should happen at middleware layer
```

### Inject High Confidence Only

```bash
gido claude inject-context --confidence 90
```

**Output:**
```markdown
> 📎 [context-examples.md](references/context-examples.md)

## High-Confidence MUSE Context (90%+)

### Selected Patterns (3)

1. **JWT Token Creation** (95%)
   Domain: authentication
   Trigger: User authenticated
   Action: Create token with 15min expiration

2. **Result Propagation** (92%)
   Domain: rust
   Trigger: Function returns Result
   Action: Use `?` operator

3. **API Response Format** (91%)
   Domain: api
   Trigger: Returning JSON response
   Action: Use consistent ApiResponse<T> struct

### Ready for Claude Code
  These patterns are proven and reliable
  Use them with confidence
```

### Inject by Domain

```bash
gido claude inject-context --domain rust
```

**Output:**
```markdown
