---
name: gido:check:gate
description: Use when running CI/CD quality gates to ensure code meets all standards before merge
cli_command: gido check gate [options]
category: check
arguments:
  - name: --tier
    description: Target tier (mvp, core, product, all)
    required: false
    type: string
  - name: --block
    description: Fail-fast mode (block on any failure)
    required: false
    type: boolean
  - name: --coverage
    description: Minimum coverage threshold (default: 80)
    required: false
    type: number
  - name: --skip-tests
    description: Skip test execution (check coverage only)
    required: false
    type: boolean
examples:
  - command: gido check gate
    description: Run all quality gates
  - command: gido check gate --tier mvp --block
    description: MVP gate with fail-fast
  - command: gido check gate --coverage 90
    description: Require 90% coverage
related:
  - gido:check:quality
  - gido:check:compliance
  - gido:check:security
  - gido:verify
workflows:
  - name: "CI/CD Quality Gate"
    steps:
      - gido:check:gate
      - (pass) → Build & Deploy
      - (fail) → Block merge
---

# /gido:check:gate - CI/CD Quality Gate

## Overview

Execute CI/CD quality gates to ensure code meets all standards before merge. Provides pass/fail results for automated pipelines.

**Core principle**: No merge without passing all gates. Quality gates protect production.

## When to Use

**Use when:**
- In CI/CD pipeline (pre-merge)
- Before creating pull request
- Automated quality enforcement
- Release blocking
- Pre-deployment verification

**Don't use when:**
- Development iteration (use individual checks instead)
- Local debugging (run specific checks)
- Just viewing results (use `--block` false)

## CLI Command

```bash
gido check gate [options]
```

## Arguments

No positional arguments. All options are flags.

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--tier` | string | Target tier (mvp, core, product, all) | all |
| `--block` | flag | Fail-fast mode (exit 1 on any failure) | false |
| `--coverage` | number | Minimum coverage threshold (0-100) | 80 |
| `--skip-tests` | flag | Skip test execution, check coverage only | false |

## Quality Gates

### Core Gates (All Tiers)

| Gate | Metric | Threshold | MVP | Core | Product |
|------|--------|-----------|-----|------|---------|
| **Coverage** | Test coverage | ≥ 80% | ✓ | ✓ | ✓ |
| **Complexity** | Cyclomatic complexity | < 10 | ✓ | ✓ | ✓ |
| **Spec Compliance** | Features in spec | 100% | ✓ | ✓ | ✓ |
| **TDD** | Tests first | Yes | ✓ | ✓ | ✓ |
| **Security** | OWASP Top 10 | Pass | ✓ | ✓ | ✓ |
| **Secrets** | No hardcoded secrets | 0 | ✓ | ✓ | ✓ |
| **Build** | Build success | Pass | ✓ | ✓ | ✓ |
| **Lint** | Linter pass | Pass | ✓ | ✓ | ✓ |

### Additional Gates (Higher Tiers)

| Gate | Metric | Threshold | Core | Product |
|------|--------|-----------|------|---------|
| **Performance** | Response time | < 200ms | ✓ | ✓ |
| **Accessibility** | WCAG Level | AA | ✓ | ✓ |
| **Documentation** | API docs | Complete | | ✓ |
| **E2E Tests** | Critical paths | Pass | ✓ | ✓ |

## Usage Examples

### Full Gate Check

```bash
gido check gate
```

**Output:**
```markdown
## Quality Gate Results

### Core Gates
| Gate | Status | Metric | Threshold | Actual |
|------|--------|--------|-----------|--------|
| Coverage | ✅ PASS | 85% | ≥ 80% | 85% |
| Complexity | ✅ PASS | 7.2 | < 10 | 7.2 |
| Spec Compliance | ✅ PASS | 100% | 100% | 100% |
| TDD | ✅ PASS | Yes | Yes | Yes |
| Security | ✅ PASS | 0 issues | 0 | 0 |
| Secrets | ✅ PASS | 0 found | 0 | 0 |
| Build | ✅ PASS | Success | Success | Success |
| Lint | ✅ PASS | 0 warnings | 0 | 2 |

### Overall Result: ✅ ALL GATES PASSED
```

### MVP Tier with Fail-Fast

```bash
gido check gate --tier mvp --block
```

Only checks MVP requirements. Exits with code 1 on any failure (blocks CI/CD).

### Custom Coverage Threshold

```bash
gido check gate --coverage 90
```

Requires 90% test coverage instead of default 80%.

### Skip Tests (Coverage Check Only)

```bash
gido check gate --skip-tests
```

Checks existing coverage report without running tests.

## Gate Execution Order

```
1. Build Gate
   ↓ (pass)
2. Test Gate (Coverage)
   ↓ (pass)
3. Lint Gate
   ↓ (pass)
4. Complexity Gate
   ↓ (pass)
5. Spec Compliance Gate
   ↓ (pass)
6. Security Gate
   ↓ (pass)
7. Secrets Gate
   ↓ (pass)
8. ALL PASSED → Exit 0
```

## Exit Codes

| Code | Meaning | CI/CD Action |
|------|---------|--------------|
| 0 | All gates passed | Continue to merge |
| 1 | One or more gates failed | Block merge, show failures |
| 2 | Build failed | Stop pipeline |
| 3 | Tests failed | Stop pipeline |
| 4 | Lint failed | Stop pipeline |
| 5 | Coverage below threshold | Stop pipeline |
| 6 | Spec compliance failed | Stop pipeline |
| 7 | Security issues found | Stop pipeline |
| 8 | Secrets detected | Stop pipeline |

## CI/CD Integration

### GitHub Actions

```yaml
# .github/workflows/quality-gate.yml
name: GIDO Quality Gate
on: [pull_request]

jobs:
  quality-gate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install GIDO
        run: cargo install gido

      - name: Run Quality Gate
        run: gido check gate --tier ${{ matrix.tier }} --block

    strategy:
      matrix:
        tier: [mvp]
```

### GitLab CI

```yaml
# .gitlab-ci.yml
quality-gate:
  stage: test
  script:
    - cargo install gido
    - gido check gate --tier mvp --block
  only:
    - merge_requests
```

### Jenkins

```groovy
// Jenkinsfile
pipeline {
    stages {
        stage('Quality Gate') {
            steps {
                sh 'cargo install gido'
                sh 'gido check gate --tier mvp --block'
            }
        }
    }
}
```

## Gate Metrics

### Coverage Thresholds by Tier

| Tier | Minimum | Target | Excellence |
|------|---------|--------|------------|
| MVP | 80% | 85% | 90%+ |
| Core | 80% | 85% | 90%+ |
| Product | 80% | 90% | 95%+ |

### Complexity Thresholds

| Metric | Good | Warning | Critical |
|--------|------|---------|----------|
| Cyclomatic | < 10 | 10-20 | > 20 |
| Nesting Depth | < 4 | 4-6 | > 6 |
| Function Size | < 50 | 50-100 | > 100 |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:check:quality` | Detailed quality analysis |
| `/gido:check:compliance` | Constitution compliance |
| `/gido:check:security` | Security vulnerability scan |
| `/gido:verify` | Full verification before merge |

## Workflow Context

```mermaid
graph LR
    A[Code Push] --> B[Build Gate]
    B -->|PASS| C[Test Gate]
    B -->|FAIL| Z[Block Pipeline]
    C -->|PASS| D[Lint Gate]
    C -->|FAIL| Z
    D -->|PASS| E[Quality Gate]
    D -->|FAIL| Z
    E -->|PASS| F[Security Gate]
    E -->|FAIL| Z
    F -->|PASS| G[✅ All Passed]
    F -->|FAIL| Z
    G --> H[Merge Allowed]
```

## Tips

- **Use --block**: For CI/CD, always use fail-fast mode
- **Start with MVP**: MVP tier is fastest, catches critical issues
- **Monitor Coverage**: Keep coverage above threshold
- **Fix Failures Fast**: Gate failures block progress
- **Custom Thresholds**: Adjust `--coverage` for project needs

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Build gate failed" | Fix build errors first |
| "Coverage below threshold" | Add tests for uncovered code |
| "Lint failures" | Fix lint issues automatically |
| "Spec compliance failed" | Remove features not in spec |
| "Secrets detected" | Remove hardcoded secrets |

## Gate Configuration

### Project-Level Config (`.gido/config/quality-gate.toml`)

```toml
[tier.mvp]
coverage_min = 80
complexity_max = 10
require_tdd = true
require_security = true

[tier.core]
coverage_min = 85
complexity_max = 10
require_performance = true
require_a11y = true

[tier.product]
coverage_min = 90
complexity_max = 8
require_docs = true
require_e2e = true
```

## Gate Results Interpretation

### ✅ ALL GATES PASSED

All metrics meet or exceed thresholds. Safe to merge.

### ⚠️ PASSED WITH WARNINGS

All gates passed, but some metrics are close to thresholds. Monitor these.

### ❌ GATE FAILED

One or more gates failed. Review output and fix before retry.

## Progressive Rollout

### Phase 1: MVP Only (Week 1-2)

```yaml
quality-gate:
  tier: mvp
  gates:
    - build
    - test
    - lint
```

### Phase 2: Add Core (Week 3-4)

```yaml
quality-gate:
  tier: core
  gates:
    - build
    - test
    - lint
    - security
    - spec-compliance
```

### Phase 3: Full Rollout (Week 5+)

```yaml
quality-gate:
  tier: product
  gates:
    - all-core
    - performance
    - accessibility
    - documentation
```
