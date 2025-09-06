//! Timing operations used by time-sensitive algorithms and tests.

mod tests;

use std::cmp::min;
use std::random::random;
use std::time::{Duration, Instant};

use super::{TimedOut, TimeoutResult};

/// A length of time during which short non-blocking code is expected to complete. Used in time-sensitive tests.
#[cfg(test)] pub const BUFFER: Duration = Duration::from_millis(10);

/// An exponential backoff manager.
pub struct Backoff { limit: Duration, max_limit: Duration }

/// Returns [`Err(TimedOut)`] if the given timeout has been reached, and `Ok` if not.
/// 
/// [`Err(TimedOut)`]: `TimedOut`
pub fn check_timeout(timeout: Instant) -> TimeoutResult<()> {
    if Instant::now() < timeout { Ok(()) }
    else { Err(TimedOut) }
}

impl Backoff {
    /// Constructs a new backoff manager. The first time [`Backoff::delay`] is called on the result, it delays for a
    /// random time less than `init`. Each subsequent time, the upper limit on the delay is doubled until it reaches
    /// `max`.
    pub const fn new(init: Duration, max: Duration) -> Self {
        Backoff { limit: init, max_limit: max }
    }
    /// Sleeps for up to the currently stored limit; either doubles the next limit or sets it to the stored maximum.
    pub fn delay(&mut self) {
        spin_until(Instant::now() + random_duration(self.limit));
        self.limit = min(2 * self.limit, self.max_limit);
    }
    /// Sleeps either for a random delay less than the currently stored limit, or until the given timeout: whichever is
    /// earlier. If the timeout is not reached, the next delay is either doubled or set to the stored maximum. This
    /// function has a bounded excess runtime beyond the given [`Instant`].
    pub fn delay_until(&mut self, timeout: Instant) -> TimeoutResult<()> {
        let end = Instant::now() + random_duration(self.limit);
        if end < timeout {
            spin_until(end);
            self.limit = min(2 * self.limit, self.max_limit);
            Ok(())
        } else {
            spin_until(timeout);
            Err(TimedOut)
        }
    }
}

/// Sleeps until a given [`Instant`] using a spin loop.
pub fn spin_until(end: Instant) {
    while Instant::now() < end { std::hint::spin_loop(); }
}

/// Converts a [`Duration`] to a [`u64`], measured in nanoseconds.
/// 
/// # Panics
/// 
/// Panics if the number of nanoseconds in the given duration does not fit in a `u64`.
pub const fn duration_as_nanos(duration: Duration) -> u64 {
    let nanos = duration.as_nanos();
    assert!(nanos <= u64::MAX as u128, "duration too long to fit in u64");
    nanos as u64
}

/// Computes a random nonnegative [`Duration`] bounded by the given limit. Some [`Duration`] values may be returned
/// slightly more likely than others.
/// 
/// # Panics
/// 
/// Panics if `limit == Duration::ZERO`.
pub fn random_duration(limit: Duration) -> Duration {
    Duration::from_nanos(random::<u64>(..) % duration_as_nanos(limit))
}
