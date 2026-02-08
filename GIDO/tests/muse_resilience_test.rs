//! Resilience strategies tests

use gido::muse::resilience::{ResilientResult, ResilienceStrategy};

#[test]
fn test_resilient_result_ok() {
    let result = ResilientResult::Ok("success".to_string());

    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "success");
}

#[test]
fn test_resilient_result_retry() {
    let mut attempts = 0;
    let result = ResilienceStrategy::retry(
        || {
            attempts += 1;
            if attempts < 3 {
                Err("retry".to_string())
            } else {
                Ok("success".to_string())
            }
        },
        3
    );

    assert!(result.is_ok());
    assert_eq!(attempts, 3);
}

#[test]
fn test_resilient_result_max_retries() {
    let strategy = ResilienceStrategy::new(3);
    assert_eq!(strategy.max_retries(), 3);
}

#[test]
fn test_rollback_continues_on_error() {
    let result = ResilienceStrategy::rollback(|| {
        Err("rollback failed".to_string())
    });

    // 롤백 실패해도 Ok 반환 (계속 진행)
    assert!(result.is_ok());
}

#[test]
fn test_retry_exhausted() {
    let result: Result<String, String> = ResilienceStrategy::retry(
        || Err::<String, String>("always fails".to_string()),
        2
    );

    assert!(result.is_err());
}

#[test]
fn test_default_strategy() {
    let strategy = ResilienceStrategy::default();
    assert_eq!(strategy.max_retries(), 3);
}
