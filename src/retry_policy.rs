use core::time::Duration;

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
pub struct RetryPolicy {
    pub retries_max: u32,
    pub backoff_max: Duration,
}

impl RetryPolicy {
    pub fn backoff(&self, retries: u32) -> Duration {
        let jitter = Duration::from_millis(fastrand::u64(0..=1000));
        1u64.checked_shl(retries)
            .map(Duration::from_secs)
            .and_then(|backoff| backoff.checked_add(jitter))
            .map_or(self.backoff_max, |backoff| backoff.min(self.backoff_max))
    }
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            retries_max: 8,
            backoff_max: Duration::from_secs(32),
        }
    }
}
