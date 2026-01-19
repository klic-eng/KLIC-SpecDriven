# Python 가이드라인

## 규칙 목록

| ID | 규칙 | 심각도 |
|----|------|--------|
| PY_001 | 모든 함수에 타입 힌트 사용 | warning |
| PY_002 | Optional 대신 X \| None 사용 | info |
| PY_010 | 함수는 한 가지 일만 수행 | warning |
| PY_020 | bare except 금지 | error |

## 예시

```python
# ❌ Bad
def add(a, b): return a + b

# ✅ Good
def add(a: int, b: int) -> int: return a + b
```

## 타입 힌트

```python
from typing import Optional, Union

# Union 대신 | (Python 3.10+)
def process(data: str | None) -> str:
    return data or "default"
```
