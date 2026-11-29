use std::time::Duration;

use crate::FetchError;

/// Exponential backoff with full jitter. The caller supplies the jitter sample
/// in `[0, 1)` so the policy stays deterministic and testable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base: Duration,
    pub cap: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 4,
            base: Duration::from_millis(250),
            cap: Duration::from_secs(8),
        }
    }
}

impl RetryPolicy {
    /// Delay before retrying after `attempt` (1-based) failed, or `None` to give up.
    pub fn next_delay(&self, attempt: u32, error: &FetchError, jitter: f64) -> Option<Duration> {
        if attempt >= self.max_attempts || !error.is_retryable() {
            return None;
        }
        if let FetchError::RateLimited {
            retry_after_secs: Some(secs),
        } = error
        {
            return Some(Duration::from_secs(u64::from(*secs)).min(self.cap));
        }
        let exp = self.base.saturating_mul(1 << attempt.min(16)).min(self.cap);
        Some(exp.mul_f64(jitter.clamp(0.0, 1.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NET: FetchError = FetchError::Network(String::new());

    #[test]
    fn grows_then_caps() {
        let policy = RetryPolicy {
            max_attempts: 10,
            ..RetryPolicy::default()
        };
        assert_eq!(
            policy.next_delay(1, &NET, 1.0),
            Some(Duration::from_millis(500))
        );
        assert_eq!(
            policy.next_delay(8, &NET, 1.0),
            Some(Duration::from_secs(8))
        );
    }

    #[test]
    fn honors_retry_after() {
        let limited = FetchError::RateLimited {
            retry_after_secs: Some(2),
        };
        let delay = RetryPolicy::default().next_delay(1, &limited, 0.0);
        assert_eq!(delay, Some(Duration::from_secs(2)));
    }

    #[test]
    fn gives_up_on_permanent_errors_and_limit() {
        let policy = RetryPolicy::default();
        assert_eq!(
            policy.next_delay(1, &FetchError::NotFound("x".into()), 0.5),
            None
        );
        assert_eq!(policy.next_delay(4, &NET, 0.5), None);
    }
}
