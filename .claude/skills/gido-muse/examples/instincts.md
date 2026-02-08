# 본능 검색 예시

## Testing 도메인

```
/gido:muse instincts testing
```

**예상 출력:**
```
=== MUSE Instincts: testing ===

Found 7 instincts:

[inst_001] confidence: 0.92
Trigger: "when writing new functions"
Action: "Write test first, then implement"
Evidence: "Observed 23 instances of TDD pattern"

[inst_002] confidence: 0.85
Trigger: "when test coverage is below 80%"
Action: "Add additional test cases"
Evidence: "Coverage warning triggered 15 times"
...
```

## Code Style 도메인

```
/gido:muse instincts code-style
```

**예상 출력:**
```
=== MUSE Instincts: code-style ===

Found 5 instincts:

[inst_010] confidence: 0.88
Trigger: "when naming functions"
Action: "Use snake_case for function names"
Evidence: "Function naming pattern consistent"

[inst_011] confidence: 0.82
Trigger: "when struct has >5 fields"
Action: "Consider builder pattern"
Evidence: "Large refactored to builder 3 times"
...
```
