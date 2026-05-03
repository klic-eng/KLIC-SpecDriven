## Pattern: Result Propagation

Use `?` operator for Result type error propagation.

**Occurrences**: 67
**Confidence**: 95%

```rust
fn authenticate(user_id: Uuid) -> Result<Token, Error> {
    let user = get_user(user_id)?;  // ? operator
    create_token(user)
}
```

