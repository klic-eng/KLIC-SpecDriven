---
name: analyze:sync
description: 스펙과 코드 간 동기화 상태 확인
cli_command: gido analyze sync [spec]
category: analyze
arguments:
  - name: spec
    description: Spec name to check (checks all if omitted)
    required: false
    type: string
  - name: --verbose
    description: Detailed output with file listings
    required: false
    type: boolean
  - name: --fix
    description: Auto-fix sync issues where possible
    required: false
    type: boolean
  - name: --output
    description: Save sync status to file
    required: false
    type: string
examples:
  - command: gido analyze sync
    description: Check sync status for all specs
  - command: gido analyze sync user-auth --verbose
    description: Detailed sync status for user-auth
  - command: gido analyze sync user-auth --fix
    description: Auto-fix sync issues
related:
  - gido:analyze:gap
  - gido:analyze:mapping
  - gido:code:create
  - gido:verify
workflows:
  - name: "Sync Check Workflow"
    steps:
      - gido:analyze:sync
      - (issues) → gido:code:create or gido:spec edit
      - gido:verify
---

# /gido:analyze:sync - Spec-Code Synchronization Status

## Overview

Check synchronization status between specs and implementation code. Identifies where specs and code have diverged.

**Core principle**: Specs and code should stay in sync. Divergence creates technical debt.

## Sync Analysis Rules

동기화 분석은 스펙, 코드, 테스트, 출력물 사이의 실제 일치 여부를 근거로 판단한다.
추정이나 인상으로 "동기화됨" 또는 "불일치"를 단정하지 않는다.

## When to Use

**Use when:**
- After feature implementation
- Before code review
- Sprint health checks
- After merging PRs
- Documentation updates

**Don't use when:**
- Just checking if tests pass (use test runner directly)
- Quick quality check (use `/gido:check:quality` instead)

## Output Format

동기화 분석 결과는 다음 순서를 따른다:

1. **Evidence** — 어떤 스펙, 코드, 테스트, 또는 산출물이 서로 대응되는지
2. **Rebuttal / Limits** — 우연한 일치 가능성, 해석 차이, 추가 확인 필요 사항
3. **Conclusion** — 동기화됨, 부분 동기화, 불일치 중 최종 판단

## Counter-Check

각 불일치 판정에 대해, "실은 다른 위치나 다른 이름으로 이미 반영된 것 아닌가?"를 최소 한 번 검토한다.
반례 가능성이 크면 확정 불일치 대신 추가 확인 대상으로 남긴다.

## CLI Command

```bash
gido analyze sync [spec] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `spec` | string | No | Spec name to check (checks all if omitted) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--verbose` | flag | Detailed output with file listings | false |
| `--fix` | flag | Auto-fix sync issues where possible | false |
| `--output` | string | Save sync status to file | stdout |

## Sync States

| State | Icon | Meaning | Action |
|-------|------|---------|--------|
| **synced** | ✅ | Spec and code match | None needed |
| **ahead** | 🔵 | Code ahead of spec | Update spec |
| **behind** | 🟡 | Spec ahead of code | Implement features |
| **diverged** | 🔴 | Spec and code differ | Manual resolution |

## Sync Categories

### 1. Synced (✅)

Requirements in spec match implemented code.

### 2. Ahead (Code Ahead)

Code implements features NOT in spec:

```markdown
### user-auth: AHEAD

Code has 2 features not in spec:
- Token refresh rotation (src/auth/refresh.rs)
- OAuth integration (src/auth/oauth.rs)

**Action**: Update spec or remove extra code
```

### 3. Behind (Spec Ahead)

Spec has requirements NOT implemented:

```markdown
### user-auth: BEHIND

Spec has 2 requirements not implemented:
- G-SFR-AUTH-003: Token refresh mechanism (Core)
- G-SER-API-002: Rate limiting (Core)

**Action**: Implement using `/gido:code:create`
```

### 4. Diverged (🔴)

Spec and code have conflicting implementations:

```markdown
### user-auth: DIVERGED

Conflict detected:
- Spec: G-SFR-AUTH-002 says "bcrypt with 12 rounds"
- Code: Uses "Argon2id" instead

**Action**: Manual resolution required
```

## Usage Examples

### Check All Specs

```bash
gido analyze sync
```

**Output:**
```markdown
## Sync Status Report

### Summary
| State | Count | Specs |
|--------|-------|-------|
| ✅ Synced | 5 | user-auth, database, api, ... |
| 🔵 Ahead | 2 | payment, admin-panel |
| 🟡 Behind | 1 | cart-service |
| 🔴 Diverged | 0 | - |

### Details

#### 🔵 payment: AHEAD
Code implements features not in spec:
- Refund workflow (src/payment/refund.rs)
- Webhook handler (src/payment/webhook.rs)

**Action**: Run `gido spec edit payment` to add these features

#### 🔵 admin-panel: AHEAD
Code implements features not in spec:
- User management UI (web/src/admin/users.tsx)

**Action**: Run `gido spec edit admin-panel` to add this feature

#### 🟡 cart-service: BEHIND
Spec has requirements not implemented:
- G-SFR-CART-003: Persistent cart (Core)
- G-SFR-CART-004: Guest checkout (Core)

**Action**: Run `gido code create cart-service --tier core`
```

### Single Spec with Details

```bash
gido analyze sync user-auth --verbose
```

Includes line-by-line comparison.

### Auto-Fix Issues

```bash
gido analyze sync user-auth --fix
```

Auto-fixes safe issues like:
- Updates spec with ahead features (interactive)
- Creates TODO list for behind features
- Flags diverged issues for manual resolution

### Export Sync Report

```bash
gido analyze sync --output sync-report.md
```

## Sync Resolution

### Resolution for AHEAD (Code Ahead)

**Option 1: Update Spec**

```bash
# Add missing features to spec
gido spec edit user-auth
# Add G-SFR-AUTH-006 for token refresh
```

**Option 2: Remove Extra Code**

```bash
# Remove features not in spec (violates K-SPEC-001)
# Manually delete extra code
```

### Resolution for BEHIND (Spec Ahead)

**Option 1: Implement Missing**

```bash
# Auto-generate missing features
gido code create user-auth --tier core
```

**Option 2: Update Spec**

```bash
# Remove requirements from spec
gido spec edit user-auth
# Remove requirements you won't implement
```

### Resolution for DIVERGED

Manual resolution required:
1. Review conflicting requirements
2. Decide which is correct
3. Update spec OR code
4. Re-run sync check

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:analyze:gap` | Check spec vs implementation gap |
| `/gido:analyze:mapping` | View spec-code mappings |
| `/gido:code:create` | Implement missing features |
| `/gido:spec` | Edit specs |
| `/gido:verify` | Verify after sync |

## Workflow Context

```mermaid
graph LR
    A["/gido:analyze:sync"] --> B{State?}
    B -->|synced| C["✅ All Good"]
    B -->|ahead| D["Update Spec"]
    B -->|behind| E["Implement Features"]
    B -->|diverged| F["Manual Resolution"]
    D --> A
    E --> A
    F --> A
```

## Tips

- **Check Regularly**: Run sync check weekly or after PRs
- **Fix AHEAD First**: Easier to update spec than remove code
- **Use --fix**: Auto-fix handles simple cases
- **Document Decisions**: For diverged items, document why
- **Track Trends**: Monitor sync health over time

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Always ahead" | Developers adding features without spec updates |
| "Always behind" | Specs changing without implementation |
| "Permanently diverged" | Spec and code drift apart, major sync needed |
| "Can't auto-fix" | Manual resolution required for diverged items |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | All synced | No action needed |
| 1 | Sync issues found | Review and fix |
| 2 | Spec not found | Check spec name |
| 3 | Auto-fix failed | Manual fix required |

## Sync Health Metrics

Track sync health over time:

```markdown
## Sync Health Trend

| Week | Synced | Ahead | Behind | Diverged | Score |
|------|---------|-------|--------|----------|-------|
| W1 | 60% | 20% | 15% | 5% | 60/100 |
| W2 | 75% | 15% | 10% | 0% | 75/100 |
| W3 | 90% | 5% | 5% | 0% | 90/100 |

**Trend**: Improving 📈

**Target**: 95%+ synced
```

## Constitution Compliance

During sync check, verify:

| Rule | Check |
|------|-------|
| **K-SPEC-001** | Only spec features implemented |
| **K-SPEC-003** | Scope limited to target tier |
| **K-TDD-001** | Tests exist for all implemented features |

## Best Practices

### 1. Spec-Driven Development

Always start with spec:
```bash
# RIGHT workflow
gido spec new feature
gido code create feature
gido analyze sync feature  # Should be synced
```

### 2. Update Specs First

When adding features:
```bash
# RIGHT: Update spec first
gido spec edit user-auth
# Add new requirement
gido code create user-auth
gido analyze sync user-auth  # Synced
```

### 3. Regular Sync Checks

Schedule sync checks:
- After each PR merge
- Weekly team review
- Before releases

## Sync Checklist

Before considering work complete:
- [ ] All specs synced
- [ ] No extra features (K-SPEC-001)
- [ ] No missing requirements
- [ ] No diverged items
- [ ] Tests exist for implemented features
