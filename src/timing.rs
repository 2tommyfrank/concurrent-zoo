//! Timing utilities used by time-sensitive algorithms and tests.

mod tests;

use std::cmp::min;
use std::random::random;
use std::hint;
use std::time::{Duration, Instant};

use super::TimedOut;

/// A length of time during which short non-blocking code is expected to complete. Used in
/// time-sensitive tests.
#[cfg(test)] pub const BUFFER: Duration = Duration::from_millis(10);

/// An exponential backoff manager, which allows a thread to spin for a length of time that
/// progressively doubles until reaching a maximum duration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Backoff { next: Duration, max: Duration }

/// Returns [`Err(TimedOut)`][TimedOut] if the given timeout has been reached, and `Ok` if not.
pub fn check_timeout(timeout: Instant) -> Result<(), TimedOut> {
    if Instant::now() < timeout { Ok(()) }
    else { Err(TimedOut) }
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

/// Waits until a given [`Instant`] using a spin loop.
pub fn spin_until(end: Instant) {
    while Instant::now() < end { hint::spin_loop(); }
}

impl Backoff {
    /// Constructs a new backoff manager. The first time [`Backoff::delay`] is called on the
    /// result, it delays for a random time less than `init`. Each subsequent time, the upper limit
    /// on the delay is doubled until it reaches `max`.
    pub const fn new(init: Duration, max: Duration) -> Self {
        Backoff { next: init, max }
    }
    
    /// Spins for up to the currently stored limit; either doubles the next limit or sets it to the
    /// stored maximum.
    pub fn delay(&mut self) {
        spin_until(Instant::now() + random_duration(self.next));
        self.next = min(2 * self.next, self.max);
    }

    /// Spins either for a random delay less than the currently stored limit, or until the given
    /// timeout: whichever is earlier. If the timeout is not reached, the next delay is either
    /// doubled or set to the stored maximum. This function has a bounded excess runtime beyond the
    /// given [`Instant`].
    pub fn delay_until(&mut self, timeout: Instant) -> Result<(), TimedOut> {
        let end = Instant::now() + random_duration(self.next);
        if end < timeout {
            spin_until(end);
            self.next = min(2 * self.next, self.max);
            Ok(())
        } else {
            spin_until(timeout);
            Err(TimedOut)
        }
    }
}

/// Computes a random nonnegative [`Duration`] bounded by the given limit. Some [`Duration`] values
/// may be returned slightly more likely than others.
/// 
/// # Panics
/// 
/// Panics if `limit == Duration::ZERO`.
fn random_duration(limit: Duration) -> Duration {
    Duration::from_nanos(random::<u64>(..) % duration_as_nanos(limit))
}
