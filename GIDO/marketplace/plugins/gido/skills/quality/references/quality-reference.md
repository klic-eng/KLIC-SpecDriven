## Quality Actions

### 1. TRUST+ 5 (`trust`)

Spec quality assessment using TRUST+ 5 framework:

```bash
gido quality trust
```

**TRUST+ 5 Metrics:**

| Metric | Weight | Description | Calculation |
|--------|--------|-------------|-------------|
| **T_map** (Traceability) | 20% | Requirements mapped to code | (Mapped / Total) × 100 |
| **R_syntax** (EARS Syntax) | 20% | EARS + RFC 2119 compliance | Syntax score |
| **U_std** (Standards) | 20% | Template structure compliance | Template adherence |
| **S_sec** (Security) | 20% | Security requirements coverage | Security reqs / Total |
| **T_cov** (Coverage) | 20% | Test coverage & TDD | (Cov + TDD) / 2 |

**Output:**
```markdown
## TRUST+ 5 품질 점수: 82/100

### 상세
| 메트릭 | 점수 | 가중치 | 가중합 |
|--------|-------|--------|---------|
| T_map (추적가능성) | 85% | 20% | 17.0 |
| R_syntax (EARS 문법) | 90% | 20% | 18.0 |
| U_std (표준) | 75% | 20% | 15.0 |
| S_sec (보안) | 80% | 20% | 16.0 |
| T_cov (커버리지) | 80% | 20% | 16.0 |
| **전체** | **82%** | **100%** | **82.0** |

### 상태: ✅ 통과 (기준: 70)

### 권장사항
- 템플릿 구조 사용 개선 (+5% 가능)
- 갭에 보안 요구사항 추가 (+10% 가능)
```

### 2. Code Quality Check (`check`)

10-rule code quality analysis:

```bash
gido quality check src/
```

**Quality Rules:**

| ID | Rule | Severity | Description |
|----|------|----------|-------------|
| Q-001 | No Hardcoded Secrets | CRITICAL | Secrets in code |
| Q-002 | No SQL Injection | CRITICAL | SQL injection vulnerabilities |
| Q-003 | No Command Injection | CRITICAL | Command injection vulnerabilities |
| Q-004 | No XSS | CRITICAL | XSS vulnerabilities |
| Q-005 | Max Complexity | MEDIUM | Cyclomatic complexity ≤ 10 |
| Q-006 | Max Nesting | HIGH | Nesting depth ≤ 4 |
| Q-007 | Max Function Length | HIGH | Function length ≤ 50 lines |
| Q-008 | Max Parameters | MEDIUM | Parameters ≤ 5 |
| Q-009 | No TODO/FIXME | LOW | TODO comments present |
| Q-010 | No Console Log | LOW | Debug statements present |

**Output:**
```markdown
## Code Quality Check: src/

### Summary
| Severity | Count | Status |
|----------|-------|--------|
| CRITICAL | 0 | ✅ PASS |
| HIGH | 2 | ⚠️ WARNING |
| MEDIUM | 5 | ⚠️ WARNING |
| LOW | 12 | ℹ️ INFO |

### Issues Found

#### CRITICAL (0)
None

#### HIGH (2)
- Q-006: Max nesting exceeded
  - src/auth/login.rs:42 - Nesting depth: 5 (limit: 4)
  - src/api/handler.rs:78 - Nesting depth: 6 (limit: 4)

#### MEDIUM (5)
- Q-008: Too many parameters
  - src/services/user.rs:15 - 7 parameters (limit: 5)

### Score: 75/100
```

### 3. Auto-Fix (`fix`)

Automatically fix safe quality issues:

```bash
gido quality fix src/
```

**Auto-Fixable Issues:**

| Issue | Fix | Safety |
|-------|-----|--------|
| Console log | Remove line | ✅ Safe |
| TODO comment | Remove line | ✅ Safe |
| Trailing whitespace | Trim | ✅ Safe |
| Extra blank lines | Normalize | ✅ Safe |

**Not Auto-Fixed:**

| Issue | Reason |
|-------|--------|
| Hardcoded secrets | Security risk |
| SQL injection | Logic change needed |
| High complexity | Refactoring required |

**Output:**
```markdown
## Auto-Fix: src/

### Fixed: 8 issues
✅ Removed console.log (3)
✅ Removed TODO comments (4)
✅ Trimmed trailing whitespace (1)

### Skipped: 7 issues (manual fix required)
⚠️ Hardcoded secrets (2) - Security risk
⚠️ High complexity (3) - Refactoring needed
⚠️ SQL injection (2) - Logic change needed

### Dry-run mode: Use --dry-run to preview
```

### 4. Quality Report (`report`)

Generate comprehensive quality report:

```bash
gido quality report --format html --output quality-report.html
```

**Report Sections:**
- Executive Summary
- TRUST+ 5 Scores
- Code Quality Analysis
- Security Assessment
- Test Coverage
- Recommendations
- Trend Analysis

### 5. Security Scan (`security`)

OWASP Top 10 security analysis:

```bash
gido quality security src/
```

See `/gido:check:security` for details.

## Workflow

```
gido quality trust      → Check spec quality
         ↓
gido quality check      → Check code quality
         ↓
gido quality fix        → Auto-fix safe issues
         ↓
gido quality report     → Generate report
```

## Strict Mode

```bash
gido quality trust --strict
```

Requires 80+ score to pass. Exits with code 1 if below threshold.

## Custom Threshold

```bash
gido quality trust --threshold 90
```

Sets custom passing score (0-100).

## Quality Trends

Track quality over time:

```bash
# Run weekly
gido quality trust --output weekly/quality-$(date +%Y%m%d).json
```

**Trend Analysis:**
```
Quality Score Trend
Week 1: 65 → Week 2: 72 → Week 3: 78 → Week 4: 82
```

