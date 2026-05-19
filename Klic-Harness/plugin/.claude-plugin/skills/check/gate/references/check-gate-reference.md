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

## 품질 게이트 결과

### 핵심 게이트
| 게이트 | 상태 | 메트릭 | 임계값 | 실제값 |
|--------|--------|--------|-----------|--------|
| 커버리지 | ✅ 통과 | 85% | ≥ 80% | 85% |
| 복잡도 | ✅ 통과 | 7.2 | < 10 | 7.2 |
| 스펙 준수 | ✅ 통과 | 100% | 100% | 100% |
| TDD | ✅ 통과 | 예 | 예 | 예 |
| 보안 | ✅ 통과 | 0개 이슈 | 0 | 0 |
| 시크릿 | ✅ 통과 | 0개 발견 | 0 | 0 |
| 빌드 | ✅ 통과 | 성공 | 성공 | 성공 |
| 린트 | ✅ 통과 | 0개 경고 | 0 | 2 |

### 전체 결과: ✅ 모든 게이트 통과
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

> 📎 [Exit Codes](references/exit-codes.md)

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

