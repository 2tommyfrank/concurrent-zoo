#![cfg(target_has_atomic = "8")]

use std::hint;
use std::sync::atomic::{AtomicBool, Ordering::*};
use std::time::{Duration, Instant};

use crate::error::{TimeoutResult, WaitfreeResult, WouldBlock};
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
pub struct Ebo<const INIT: u64, const MAX: u64> { locked: AtomicBool }

/// Expands to a concrete instance of the [`Ebo`] locking algorithm.
/// 
/// Two parameters `init` and `max` must be provided as [`Duration`] values, indicating the initial and maximal
/// backoff limits.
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
        Self { locked: AtomicBool::new(false) }
    }
}

// SAFETY:
// 1. Suppose two threads return from `acquire`. Both of them must have atomically observed `self.locked == false` and
//    set `self.locked == true`. This is only possible if `self.locked` was reset to `false` in between these two
//    atomic operations, which implies that the first thread called `release`.
// 2. When a thread returns from `acquire`, it must have called `self.locked.swap` with `Acquire` ordering at least
//    once. A thread that calls `release` performs a `Release` operation on the same atomic variable.
// 3. Since `release` consists of a single atomic store, it is wait-free and never panics.
unsafe impl<const INIT: u64, const MAX: u64> Lock for Ebo<INIT, MAX> {
    type Guard = ();
    fn acquire(&self) -> Self::Guard {
        let mut backoff = Backoff::new(Duration::from_nanos(INIT), Duration::from_nanos(MAX));
        loop {
            while self.locked.load(Relaxed) { hint::spin_loop(); }
            if !self.locked.swap(true, Acquire) { return; }
            backoff.delay();
        }
    }
    fn release(&self, (): Self::Guard) { self.locked.store(false, Release); }
}

// SAFETY:
// 1. If `try_acquire` returns `Ok`, then it must have atomically observed `self.locked == false` and set `self.locked
//    == true`. This is done with an `Acquire` ordering.
// 2. Both methods use a constant number of wait-free atomic operations, so they are wait-free.
unsafe impl<const INIT: u64, const MAX: u64> TryLock for Ebo<INIT, MAX> {
    fn is_locked(&self) -> bool { self.locked.load(Relaxed) }
    fn try_acquire(&self) -> WaitfreeResult<Self::Guard> {
        if self.locked.load(Relaxed) { return Err(WouldBlock); }
        if self.locked.swap(true, Acquire) { Err(WouldBlock) } else { Ok(()) }
    }
}

// SAFETY:
// 1. If `timeout_acquire` returns `Ok`, then it must have atomically observed `self.locked == false` and set
//    `self.locked == true`. This is done with an `Acquire` ordering.
// 2. Once the given timeout instant has been reached, at most one operation, either `Atomic::swap` or `Atomic::load`,
//    will happen until either the function returns `Ok`, `check_timeout` is called, or `delay_until` is called. All
//    these operations are wait-free except `delay_until`, which itself has a bounded excess runtime past the provided
//    parameter `timeout`. The sum of these excess runtimes bounds the excess runtime of `timeout_acquire`.
// 3. If `timeout_acquire` returns `Err`, then either `check_timeout` or `delay_until` must have returned `Err`, which
//    means the timeout has been reached.
unsafe impl<const INIT: u64, const MAX: u64> TimeoutLock for Ebo<INIT, MAX> {
    fn timeout_acquire(&self, timeout: Instant) -> TimeoutResult<Self::Guard> {
        let mut backoff = Backoff::new(Duration::from_nanos(INIT), Duration::from_nanos(MAX));
        loop {
            while self.locked.load(Relaxed) {
                timing::check_timeout(timeout)?;
                hint::spin_loop();
            }
            if !self.locked.swap(true, Acquire) { return Ok(()); }
            backoff.delay_until(timeout)?;
        }
    }
}
