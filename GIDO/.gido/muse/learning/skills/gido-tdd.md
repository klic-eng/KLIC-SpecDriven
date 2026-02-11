# Skill: GIDO TDD Workflow

## Pattern
When implementing a new feature in GIDO (Rust), always follow RED-GREEN-REFACTOR.

## Trigger
- New CLI command or subcommand
- New module/handler
- Bug fix

## Steps
1. Write failing test in `tests/` or `#[cfg(test)]` block
2. Run `cargo test --lib <module>` → confirm RED
3. Implement minimal code to pass
4. Run `cargo test` → confirm GREEN
5. Refactor, run again to confirm

## Example
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_new_feature() {
        let result = new_feature().await;
        assert!(result.is_ok());
    }
}
```

## Notes
- All cargo commands from `GIDO/` directory
- Use `cargo test --test <filename>` for integration tests
- Confidence: 0.95
