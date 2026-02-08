# 패턴 검색 예시

## TDD 패턴 검색

```
/gido:muse patterns TDD
```

**예상 출력:**
```
=== MUSE Patterns: TDD ===

Found 5 patterns:

[P001] confidence: 0.95, count: 23
"Always write tests before implementation"
Domain: testing

[P002] confidence: 0.88, count: 15
"Test file must mirror src structure"
Domain: testing

[P003] confidence: 0.82, count: 12
"Use table-driven tests for multiple cases"
Domain: testing
...
```

## Borrow Checker 패턴

```
/gido:muse patterns borrow
```

**예상 출력:**
```
=== MUSE Patterns: borrow ===

Found 3 patterns:

[B001] confidence: 0.91, count: 8
"Use clone() when ownership is needed"
Domain: debugging

[B002] confidence: 0.75, count: 5
"Prefer &str over String for function parameters"
Domain: code-style
...
```
