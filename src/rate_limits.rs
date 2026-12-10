use core::num::NonZeroU32;
use governor::{DefaultDirectRateLimiter, Quota, RateLimiter};

#[derive(Debug)]
pub struct RateLimits {
    pub compute_units: DefaultDirectRateLimiter,
}

impl Default for RateLimits {
    fn default() -> Self {
        let free_plan_compute_units_per_second = NonZeroU32::new(300).expect("always succeeds because 300 is not zero");
        Self::from(free_plan_compute_units_per_second)
    }
}

impl From<NonZeroU32> for RateLimits {
    fn from(compute_units_per_second: NonZeroU32) -> Self {
        Self::from(Quota::per_second(compute_units_per_second))
    }
}

impl From<Quota> for RateLimits {
    fn from(compute_units: Quota) -> Self {
        Self {
            compute_units: RateLimiter::direct(compute_units),
        }
    }
}
