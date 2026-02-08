//! Resilience Strategies
//!
//! 에러 복구 및 재시도 전략

/// 복구 가능한 결과
pub enum ResilientResult<T> {
    /// 성공
    Ok(T),
    /// 일시적 실패 (재시도 가능)
    Retryable(String),
    /// 영구적 실패
    Fatal(String),
}

impl<T> ResilientResult<T> {
    pub fn is_ok(&self) -> bool {
        matches!(self, ResilientResult::Ok(_))
    }

    pub fn unwrap(self) -> T {
        match self {
            ResilientResult::Ok(v) => v,
            ResilientResult::Retryable(e) => panic!("Retryable error: {}", e),
            ResilientResult::Fatal(e) => panic!("Fatal error: {}", e),
        }
    }
}

/// 복원력 전략
pub struct ResilienceStrategy {
    /// 최대 재시도 횟수
    max_retries: usize,
}

impl ResilienceStrategy {
    /// 새 전략 생성
    pub fn new(max_retries: usize) -> Self {
        Self { max_retries }
    }

    /// 최대 재시도 횟수 반환
    pub fn max_retries(&self) -> usize {
        self.max_retries
    }

    /// 재시도 로직
    pub fn retry<F, T>(mut f: F, max_attempts: usize) -> Result<T, String>
    where
        F: FnMut() -> Result<T, String>,
    {
        let mut last_error = String::new();

        for attempt in 0..max_attempts {
            match f() {
                Ok(result) => return Ok(result),
                Err(e) => {
                    last_error = e;
                    if attempt < max_attempts - 1 {
                        std::thread::sleep(std::time::Duration::from_millis(100 * (attempt + 1) as u64));
                    }
                }
            }
        }

        Err(format!("Failed after {} attempts: {}", max_attempts, last_error))
    }

    /// 롤백 전략
    pub fn rollback<F>(f: F) -> Result<(), String>
    where
        F: FnOnce() -> Result<(), String>,
    {
        // 롤백 시도 (실패해도 계속 진행)
        let _ = f();
        Ok(())
    }
}

impl Default for ResilienceStrategy {
    fn default() -> Self {
        Self::new(3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rollback_continues_on_error() {
        let result = ResilienceStrategy::rollback(|| {
            Err("rollback failed".to_string())
        });

        // 롤백 실패해도 Ok 반환 (계속 진행)
        assert!(result.is_ok());
    }
}
