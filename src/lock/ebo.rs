#![cfg(target_has_atomic = "8")]

use std::hint;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use crate::atomic::Atomic;
use crate::error::{TimedOut, WouldBlock};
use crate::timing::{self, Backoff};

use super::{Lock, TimeoutLock, TryLock};

/// A locking algorithm that uses exponential backoff with atomic swaps on a boolean flag.
/// 
/// This algorithm requires minimal space and performs better than [`Tas`] or [`Ttas`] under high contention, but it
/// requires the tuning of two parameters: `INIT` determines the initial backoff limit in nanoseconds, and `MAX`
/// determines the maximal backoff limit in nanoseconds. The ideal values of these parameters are system-dependent and
/// should be benchmarked; the [`lock`] module has a private tests submodule which contains a sample benchmark for
/// `Ebo`.
/// 
/// Rather than providing the backoff limit parameters directly in nanoseconds, it is suggested to use the [`Ebo!`]
/// macro, which takes constant [`Duration`] parameters.
/// 
/// [`Tas`]: super::Tas
/// [`Ttas`]: super::Ttas
/// [`Ebo!`]: crate::Ebo
/// [`lock`]: crate::lock
pub struct Ebo<const INIT: u64, const MAX: u64> { locked: Atomic<bool> }

/// Expands to a concrete instance of the [`Ebo`] locking algorithm.
/// 
/// Two parameters `init` and `max` must be provided as [`Duration`] values, indicating the initial
/// and maximal backoff limits.
/// 
/// # Examples
/// 
/// ```
/// use std::time::Duration;
/// use menagerie::Ebo;
/// 
/// // expands to Ebo<100_000_000, 1_000_000_000>
/// # #[expect(non_camel_case_types)]
/// type Ebo_100ms_to_1s = Ebo![Duration::from_millis(100), Duration::from_secs(1)];
/// ```
#[macro_export]
macro_rules! Ebo {
    [$init:expr, $max:expr] => {
        $crate::lock::Ebo<{ $crate::duration_as_nanos($init) }, { $crate::duration_as_nanos($max) }>
    };
}

#[doc(hidden)]
impl<const INIT: u64, const MAX: u64> Default for Ebo<INIT, MAX> {
    fn default() -> Self {
        assert!(MAX >= INIT, "the maximum backoff interval should not be less than the initial backoff interval");
        Self { locked: Atomic::new(false) }
    }
}

impl<const INIT: u64, const MAX: u64> Lock for Ebo<INIT, MAX> {
    type Guard = ();
    fn acquire(&self) -> Self::Guard {
        let mut backoff = Backoff::new(Duration::from_nanos(INIT), Duration::from_nanos(MAX));
        loop {
            while self.locked.load(Ordering::Relaxed) { hint::spin_loop(); }
            if !self.locked.swap(true, Ordering::Acquire) { return; }
            backoff.delay();
        }
    }
    fn release(&self, (): Self::Guard) { self.locked.store(false, Ordering::Release); }
}

impl<const INIT: u64, const MAX: u64> TryLock for Ebo<INIT, MAX> {
    fn is_locked(&self) -> bool { self.locked.load(Ordering::Relaxed) }
    fn try_acquire(&self) -> Result<Self::Guard, WouldBlock> {
        if self.locked.load(Ordering::Relaxed) { return Err(WouldBlock); }
        if self.locked.swap(true, Ordering::Acquire) { Err(WouldBlock) } else { Ok(()) }
    }
}

impl<const INIT: u64, const MAX: u64> TimeoutLock for Ebo<INIT, MAX> {
    fn timeout_acquire(&self, timeout: Instant) -> Result<Self::Guard, TimedOut> {
        let mut backoff = Backoff::new(Duration::from_nanos(INIT), Duration::from_nanos(MAX));
        loop {
            while self.locked.load(Ordering::Relaxed) {
                timing::check_timeout(timeout)?;
                hint::spin_loop();
            }
            if !self.locked.swap(true, Ordering::Acquire) { return Ok(()); }
            backoff.delay_until(timeout)?;
        }
    }
}
