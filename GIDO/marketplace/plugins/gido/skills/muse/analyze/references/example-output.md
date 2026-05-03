## MUSE Analysis: authentication

### Patterns Found: 12

#### Instincts (8)
| Pattern | Confidence | Occurrences |
|---------|------------|-------------|
| JWT token creation | 95% | 42 |
| Password hashing with Argon2id | 88% | 15 |
| Error propagation with ? operator | 92% | 67 |
| Early return on validation failure | 85% | 23 |

#### Skills (3)
| Skill | Files | Reusability |
|-------|-------|-------------|
| Login flow | auth/login.rs, api/auth.rs | HIGH |
| Token refresh | auth/refresh.rs, tests/ | MEDIUM |
| Password reset | auth/reset.rs | HIGH |

#### Rules (1)
| Rule | Severity | Enforcement |
|------|----------|-------------|
| No plaintext passwords | CRITICAL | ✅ Active |

### Learning Opportunities
- Extract login flow as reusable skill
- Create rule for token expiration handling
- Add instinct for OAuth integration

### Next Steps
1. Extract: `gido analyze muse extract --pattern skill --domain auth`
2. Learn: `gido analyze muse learn --confidence 0.8`
3. Suggest: `gido analyze muse suggest --domain auth`
```

### Extract Patterns

```bash
gido analyze muse extract --pattern skill --domain authentication --output SKILL.md
```

Extracts reusable skill from analyzed patterns.

### Learn Patterns

```bash
gido analyze muse learn --confidence 0.8
```

**Output:**
```markdown
