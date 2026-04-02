---
name: analyze:impact
description: 스펙 변경 시 코드 영향 범위 분석
cli_command: gido analyze impact <target>
category: analyze
arguments:
  - name: target
    description: Target to analyze (spec:<name> or file:<path>)
    required: true
    type: string
  - name: --simulate
    description: Simulation mode without actual changes
    required: false
    type: boolean
  - name: --reverse
    description: Reverse analysis (what affects this target)
    required: false
    type: boolean
  - name: --depth
    description: Analysis depth level (1-5)
    required: false
    type: number
  - name: --format
    description: Output format (text, json, mermaid, graphviz)
    required: false
    type: string
examples:
  - command: gido analyze impact spec:user-auth
    description: Analyze impact of user-auth spec changes
  - command: gido analyze impact file:src/auth.rs --reverse
    description: Reverse analysis - what affects auth.rs
  - command: gido analyze impact file:src/auth.rs --format mermaid
    description: Generate mermaid dependency graph
related:
  - gido:analyze:mapping
  - gido:analyze:gap
  - gido:analyze:diff
workflows:
  - name: "Impact Analysis Workflow"
    steps:
      - Plan changes
      - gido:analyze:impact (forward)
      - gido:analyze:impact (reverse)
      - Review affected components
      - Implement with confidence
---

# /gido:analyze:impact - Change Impact Analysis

## Overview

Analyze the impact scope of spec or code changes. Identifies directly and indirectly affected components, tests, and dependencies.

**Core principle**: Know before changing. Impact analysis prevents breaking changes.

## Impact Analysis Rules

영향 분석은 연상이나 추측이 아니라, 관측 가능한 변경과 연결 경로를 근거로 판단한다.
직접 영향, 간접 영향, 운영 영향은 구분해서 제시한다.

변경 사실 없이 영향부터 단정하지 않는다.

## Fact-First Rule

먼저 실제 변경과 연결 관계를 제시하고, 그 다음 영향을 해석한다.
"영향이 클 것 같다"는 식의 서술은 근거가 없는 한 사용하지 않는다.

## When to Use

**Use when:**
- Planning spec changes
- Modifying core components
- Before refactoring
- Estimating change effort
- Risk assessment

**Don't use when:**
- Just viewing code structure (use editor instead)
- Simple bug fixes with clear scope
- Trivial changes

## Output Format

영향 분석 결과는 다음 순서를 따른다:

1. **Evidence** — 어떤 변경이 관측되었는지, 어떤 파일/모듈/인터페이스가 연결되는지
2. **Rebuttal / Limits** — 영향이 없을 수 있는 조건, 간접 영향의 불확실성, 추가 확인 필요 사항
3. **Conclusion** — 직접 영향, 간접 영향, 운영 영향에 대한 최종 판단

## CLI Command

```bash
gido analyze impact <target> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `target` | string | Yes | Target: `spec:<name>` or `file:<path>` |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--simulate` | flag | Simulation mode (no actual changes) | false |
| `--reverse` | flag | Reverse analysis (what affects this) | false |
| `--depth` | number | Analysis depth level (1-5) | 3 |
| `--format` | string | Output: text, json, mermaid, graphviz | text |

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

## Usage Examples

### Forward Analysis (What This Affects)

```bash
gido analyze impact spec:user-auth
```

**출력:**
```markdown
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

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:analyze:mapping` | View spec-code mappings |
| `/gido:analyze:gap` | Check spec vs implementation |
| `/gido:analyze:diff` | Git-based diff analysis |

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

## Tips

- **Analyze Both Directions**: Forward and reverse for complete picture
- **Check Depth**: Higher depth = more comprehensive but slower
- **Review Tests**: Always check test impact
- **Estimate Effort**: Use impact count for time estimation
- **Document Dependencies**: Update docs after changes

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Target not found" | Check spec name or file path |
| "No dependencies found" | Target may have no dependencies |
| "Analysis too slow" | Reduce `--depth` level |
| "Circular dependency" | Review and refactor |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Analysis complete | Review results |
| 1 | Target not found | Check target format |
| 2 | Invalid depth | Use 1-5 |
| 3 | Parse error | Fix target spec/code |

## Impact Analysis Checklist

Before making changes:
- [ ] Forward analysis complete
- [ ] Reverse analysis complete
- [ ] Test impact assessed
- [ ] Effort estimated
- [ ] High-risk components identified
- [ ] Tests planned for affected areas

## Use Cases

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
