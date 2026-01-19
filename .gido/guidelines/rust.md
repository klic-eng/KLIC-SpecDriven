# Rust 가이드라인

## 규칙 목록

| ID | 규칙 | 심각도 |
|----|------|--------|
| RS_001 | unwrap() 사용 금지 (prod code) | error |
| RS_002 | Result 반환 함수는 ? 사용 선호 | info |
| RS_003 | panic!/macros 사용 금지 | error |
| RS_010 | 불변 참조 선호 | warning |
| RS_011 | Clone 대신 참조자 전달 | info |
| RS_020 | pub 타입은 반드시 문서화 | warning |

## 예시

```rust
// ❌ Bad
fn get_user(id: &str) -> User {
    user.find(id).unwrap()
}

// ✅ Good
fn get_user(id: &str) -> Result<User, Error> {
    user.find(id).ok_or_else(|| Error::NotFound)
}
```

## 에러 처리

```rust
// Result 체이닝
use std::fs::File;
use std::io::{self, Read};

fn read_file(path: &str) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}
```

## 타입

```rust
// Option/Result 패턴 매칭
match result {
    Ok(data) => process(data),
    Err(e) => return Err(e.into()),
}

// ? 연산자 (더 간결)
fn process() -> Result<()> {
    let data = fetch_data()?;
    Ok(())
}
```

## 소유권

```rust
// ✅ 불변 참조 선호
fn process(data: &Data) -> Result {
    // ...
}

// Clone 지양
fn clone_example(data: Data) -> Result {
    let data2 = data.clone(); // ❌ 비용 높음
    process(&data);            // ✅ 참조 전달
}
```

## 문서화

```rust
/// 사용자 정보를 가져옵니다.
///
/// # Errors
///
/// `id`가 존재하지 않으면 `Error::NotFound` 반환
///
/// # Examples
///
/// ```
/// let user = get_user("user123")?;
/// ```
pub fn get_user(id: &str) -> Result<User, Error> {
    // ...
}
```
