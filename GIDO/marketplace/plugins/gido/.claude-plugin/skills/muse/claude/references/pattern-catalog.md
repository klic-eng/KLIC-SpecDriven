## MUSE Patterns (142)

### High Confidence (90%+)

1. **jwt_creation** (95%, 42 occurrences)
   Trigger: User authenticated
   Action: Create JWT token with 15min expiration
   Domain: authentication

2. **result_propagation** (92%, 67 occurrences)
   Trigger: Function returns Result
   Action: Use `?` operator for propagation
   Domain: rust

### Medium Confidence (80-89%)

3. **transaction_handling** (85%, 23 occurrences)
   Trigger: Database write
   Action: Use transaction blocks
   Domain: database

4. **error_mapping** (88%, 15 occurrences)
   Trigger: Module boundary
   Action: Map errors with .map_err()
   Domain: rust

### Available for Claude Code
  High confidence patterns ready for evolution
  Run: gido claude muse evolve <pattern>
```

### Show Instincts

```bash
gido claude muse instincts
```

**Output:**
```json
{"id": "instinct_001", "pattern": "jwt_creation", "trigger": "user_authenticated", "action": "create_jwt_token_with_15min_expiration", "confidence": 0.95, "occurrences": 42, "created_at": "2026-02-09T10:00:00Z", "source": "code_analysis"}
{"id": "instinct_002", "pattern": "result_propagation", "trigger": "function_returns_result", "action": "use_question_operator_for_propagation", "confidence": 0.92, "occurrences": 67, "created_at": "2026-02-09T10:05:00Z", "source": "code_analysis"}
```

### Search Patterns

```bash
gido claude muse search "authentication"
```

**Output:**
```markdown
> 📎 [Search examples](references/search-examples.md)

