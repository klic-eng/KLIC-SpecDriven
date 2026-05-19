## Auto-Fixable Issues

### LOW Severity (Safe to Auto-Fix)

| Issue | Pattern | Fix | Safety |
|-------|---------|-----|--------|
| **console.log** | `console.log(...)` | Remove line | ✅ Safe |
| **debug println** | `println!(...)` | Remove line | ✅ Safe |
| **TODO comment** | `// TODO:` | Remove line | ✅ Safe |
| **FIXME comment** | `// FIXME:` | Remove line | ✅ Safe |
| **HACK comment** | `// HACK:` | Remove line | ✅ Safe |
| **Trailing whitespace** | Line ending with spaces | Trim | ✅ Safe |
| **Multiple blank lines** | 3+ consecutive newlines | Reduce to 2 | ✅ Safe |

### MEDIUM Severity (Conditional Auto-Fix)

| Issue | Pattern | Fix | Condition |
|-------|---------|-----|-----------|
| **Unused imports** | `import { unused }` | Remove | If `--fix-all` |
| **Unused variables** | `const x = ...` (unused) | Comment out | If `--fix-all` |
| **Inconsistent quotes** | Mixed `'` and `"` | Standardize | If `--fix-all` |
| **Missing semicolons** | ASI risk points | Add semicolon | If `--fix-all` |

### NEVER Auto-Fixed (Manual Review Required)

| Issue | Severity | Reason |
|-------|----------|--------|
| Hardcoded secrets | CRITICAL | Security risk |
| SQL injection | CRITICAL | Logic change needed |
| XSS vulnerabilities | CRITICAL | Security review needed |
| Deep nesting | HIGH | Refactoring judgment needed |
| Long functions | HIGH | Extraction decisions needed |

## 자동 수정 미리보기 (드라이 런)

### 안전하게 수정 가능: 4개 이슈

#### src/utils.rs
- 5번 줄: `console.log("debug")` 제거
- 12번 줄: `// TODO: Refactor this` 제거
- 23번 줄: 후행 공백 제거

#### src/api.rs
- 8번 줄: `println!("Request: {:?}", req)` 제거

### 수동 수정 필요: 2개 이슈

#### src/auth.rs
- 15번 줄: 하드코딩된 JWT 시크릿 (치명적)
  제안: `let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");`

#### src/db.rs
- 42번 줄: 중첩 깊이 6 (높음)
  제안: Early Return 패턴 적용

### 요약
- 자동 수정 가능: 4개
- 수동 수정 필요: 2개
- 영향받는 파일: 3개

### 다음 명령어로 수정 적용: gido code fix
```

### Apply Fixes

```bash
# Preview first (recommended)
gido code fix --dry-run

# Apply fixes
gido code fix
```

### Fix Specific Directory

```bash
gido code fix src/commands/
```

### Fix Medium Severity Issues

```bash
gido code fix . --severity medium
```

Fixes LOW and MEDIUM severity issues (requires `--fix-all` for MEDIUM).

### Fix All Safe Issues

```bash
gido code fix . --fix-all
```

Includes formatting, unused imports, quote standardization.

## Fix Process

### 1. Dry Run (Always First)

```bash
gido code fix --dry-run
```

**What it shows:**
- Files that will be modified
- Lines that will be removed
- Issues requiring manual fix

**Review the output carefully before proceeding.**

### 2. Apply Fixes

```bash
gido code fix
```

**What it does:**
- Removes debug statements
- Removes TODO/FIXME comments
- Trims whitespace
- Creates backup of modified files

### 3. Verify

```bash
# Re-check quality
gido check quality

# Run tests
cargo test

# Review changes
git diff
```

## Before and After

### Before

```rust
// src/auth.rs
pub fn login(email: &str, password: &str) -> Result<AuthResponse> {
    console.log("Login attempt");  // ← Will be removed
    let user = db::find_user(email)?;
    // TODO: Add rate limiting  // ← Will be removed

    if verify_password(&user, password) {
        println!("User logged in");  // ← Will be removed
        Ok(AuthResponse { token: generate_token(user.id) })
    } else {
        Err(Error::Unauthorized)
    }
}
```

### After

```rust
// src/auth.rs
pub fn login(email: &str, password: &str) -> Result<AuthResponse> {
    let user = db::find_user(email)?;

    if verify_password(&user, password) {
        Ok(AuthResponse { token: generate_token(user.id) })
    } else {
        Err(Error::Unauthorized)
    }
}
```

## Safety Principles

### 1. Dry Run First

Always preview changes before applying:
```bash
gido code fix --dry-run  # Review output
gido code fix            # Apply
```

### 2. No Security Changes

Security issues are NEVER auto-fixed:
- Hardcoded secrets → Manual review required
- SQL injection → Manual fix required
- XSS vulnerabilities → Manual fix required

### 3. No Logic Changes

Auto-fix only removes/adjusts, never changes logic:
- ✅ Remove `console.log`
- ✅ Remove `// TODO:`
- ✅ Trim whitespace
- ❌ Don't refactor functions
- ❌ Don't change conditionals
- ❌ Don't add new code

### 4. Backup Created

Modified files are backed up:
```
src/auth.rs → src/auth.rs.backup
src/api.rs → src/api.rs.backup
```

## Workflow Context

```mermaid
graph LR
    A["/gido:check:quality"] --> B["/gido:code:fix --dry-run"]
    B --> C{Review}
    C -->|Approved| D["/gido:code:fix"]
    C -->|Concerns| E[Manual Review]
    D --> F["/gido:check:quality"]
    F -->|Pass| G["Commit"]
    F -->|Fail| E
```

## Restore from Backup

If auto-fix breaks something:

```bash
# Restore single file
mv src/auth.rs.backup src/auth.rs

# Restore all backups
find . -name "*.backup" | while read f; do
  mv "$f" "${f%.backup}"
done
```

> 📎 [Exit Codes](references/exit-codes.md)

## Fix Frequency

### When to Run Auto-Fix

- **Pre-commit**: Clean up before committing
- **Pre-PR**: Prepare code for review
- **After refactoring**: Remove leftovers
- **Regularly**: Weekly cleanup

### When NOT to Run

- **During active debugging**: Debug statements useful
- **Before reviewing**: TODO comments contain information
- **Mid-feature**: Work in progress

## Advanced Usage

### Fix Specific Patterns Only

```bash
# Only console.log (custom grep + sed)
grep -r "console.log" src/ | cut -d: -f1 | sort -u | xargs sed -i '/console.log/d'

# Only TODO comments
grep -r "// TODO:" src/ | cut -d: -f1 | sort -u | xargs sed -i '/\/\/ TODO:/d'
```

### Combine with Git

```bash
# Fix only staged changes
git diff --name-only --cached | xargs gido code fix

# Fix and commit
gido code fix
git add .
git commit -m "chore: auto-fix quality issues"
```

## Manual Fix Guidance

For issues that can't be auto-fixed, the tool provides guidance:

### Hardcoded Secrets

```rust
// BAD
const API_KEY = "sk-proj-abc123";

// GOOD
let api_key = std::env::var("OPENAI_API_KEY")
    .expect("OPENAI_API_KEY must be set");
```

### Deep Nesting

```rust
// BAD (nesting depth 4)
fn process(user: Option<User>) {
    if let Some(u) = user {
        if u.is_active {
            if u.has_permission {
                do_action();
            }
        }
    }
}

// GOOD (nesting depth 1)
fn process(user: Option<User>) {
    let user = match user {
        Some(u) if u.is_active => u,
        _ => return,
    };

    if !user.has_permission {
        return;
    }

    do_action();
}
```

