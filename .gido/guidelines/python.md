# Python 가이드라인

## 규칙 목록

| ID | 규칙 | 심각도 |
|----|------|--------|
| PY_001 | 모든 함수에 타입 힌트 사용 | warning |
| PY_002 | Optional 대신 \| None 사용 (Python 3.10+) | info |
| PY_010 | 함수는 한 가지 일만 수행 | warning |
| PY_011 | 매개변수는 기본값 5개 이하 | info |
| PY_020 | bare except 금지 | error |
| PY_021 | 예외는 구체적으로 처리 | warning |
| PY_030 | list comprehension (간단한 경우) | info |
| PY_031 | generator 사용 (대량 데이터) | info |
| PY_040 | 데이터클래스 사용 (데이터 전용) | info |

## 타입 힌트

```python
# ✅ 명시적 타입 힌트
from typing import Optional, Union

def get_user(user_id: str) -> Optional[User]:
    """사용자 정보를 가져옵니다."""
    return db.find(user_id)

# ✅ Union 대신 | (Python 3.10+)
def process(data: str | None) -> str:
    return data or "default"

# ✅ 제너릭
from typing import TypeVar, List

T = TypeVar('T')

def first(items: List[T]) -> T | None:
    return items[0] if items else None
```

## 함수 작성

```python
# ❌ Bad: 여러 일 수행
def process_user(user_id: str):
    user = db.find(user_id)
    user.validate()
    user.save()
    send_email(user)
    return user

# ✅ Good: 단일 책임
def get_user(user_id: str) -> User:
    return db.find(user_id)

def validate_user(user: User) -> bool:
    return user.is_valid()

def save_user(user: User) -> None:
    user.save()

def notify_user(user: User) -> None:
    send_email(user)
```

## 예외 처리

```python
# ❌ Bad: bare except
try:
    risky_operation()
except:
    pass  # 모든 에러를 무시

# ❌ Bad: 너무 광범위
try:
    risky_operation()
except Exception:
    pass  # 시스템 에러도 무시

# ✅ Good: 구체적 예외
try:
    risky_operation()
except ValueError as e:
    logger.error(f"Invalid value: {e}")
except ConnectionError:
    retry_operation()
```

## 데이터 처리

```python
# ✅ list comprehension (간단한 경우)
squares = [x ** 2 for x in range(10)]

# ✅ generator (대량 데이터)
def process_large_file(path: str):
    with open(path) as f:
        for line in f:
            yield process_line(line)

# ✅ 데이터클래스
from dataclasses import dataclass

@dataclass
class User:
    id: str
    name: str
    email: str

# 사용
user = User(id="1", name="Alice", email="alice@example.com")
```

## 컨텍스트 매니저

```python
# ✅ with 문 사용 (자원 정리)
def read_file(path: str) -> str:
    with open(path, 'r') as f:
        return f.read()

# ✅ 커스텀 컨텍스트 매니저
from contextlib import contextmanager

@contextmanager
def db_transaction():
    """데이터베이스 트랜잭션 컨텍스트."""
    try:
        db.begin()
        yield
        db.commit()
    except Exception:
        db.rollback()
        raise

# 사용
with db_transaction():
    user.save()
    order.save()
```

## 데코레이터

```python
# ✅ 함수 타이밍
import time
from functools import wraps

def timer(func: Callable) -> Callable:
    @wraps(func)
    def wrapper(*args, **kwargs):
        start = time.time()
        result = func(*args, **kwargs)
        print(f"{func.__name__}: {time.time() - start:.2f}s")
        return result
    return wrapper

@timer
def slow_operation():
    time.sleep(1)

# ✅ 재시도 데코레이터
def retry(max_attempts: int = 3):
    def decorator(func: Callable) -> Callable:
        @wraps(func)
        def wrapper(*args, **kwargs):
            for attempt in range(max_attempts):
                try:
                    return func(*args, **kwargs)
                except Exception as e:
                    if attempt == max_attempts - 1:
                        raise
                    time.sleep(2 ** attempt)
        return wrapper
    return decorator

@retry(max_attempts=3)
def fetch_data():
    return api.call()
```

## asyncio

```python
# ✅ 비동기 함수
import asyncio

async def fetch_user(user_id: str) -> User:
    response = await aiohttp.get(f"/users/{user_id}")
    return User.from_dict(response)

# ✅ 여러 비동기 작업 병렬 실행
async def fetch_all_users(user_ids: list[str]) -> list[User]:
    tasks = [fetch_user(uid) for uid in user_ids]
    return await asyncio.gather(*tasks)
```

## 패키징

```python
# ✅ __init__.py로 패키지 구조
# users/__init__.py
from .service import UserService
from .models import User

__all__ = ['UserService', 'User']

# ✅ 상대 경로 임포트
from .models import User
from ..database import db
```
