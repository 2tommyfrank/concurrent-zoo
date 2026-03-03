#![cfg(target_has_atomic = "8")]

use std::hint;
use std::sync::atomic::Ordering;
use std::time::Instant;

use crate::atomic::Atomic;
use crate::error::{TimedOut, WouldBlock};
use crate::timing;

use super::{Lock, TimeoutLock, TryLock};

/// A locking algorithm that uses atomic loads and swaps on a boolean flag.
/// 
/// This algorithm is simple and requires minimal space, but it is very slow when the lock is contended. Unlike
/// [`Tas`], though, it avoids cache invalidations from threads spinning while the lock is held by another thread.
/// 
/// [`Tas`]: super::Tas
pub struct Ttas { locked: Atomic<bool> }

#[doc(hidden)]
impl Default for Ttas {
    fn default() -> Self {
        Self { locked: Atomic::new(false) }
    }
}

impl Lock for Ttas {
    type Guard = ();
    fn acquire(&self) -> Self::Guard {
        loop {
            while self.locked.load(Ordering::Relaxed) { hint::spin_loop(); }
            if !self.locked.swap(true, Ordering::Acquire) { return; }
        }
    }
    fn release(&self, (): Self::Guard) { self.locked.store(false, Ordering::Release); }
}

impl TryLock for Ttas {
    fn is_locked(&self) -> bool { self.locked.load(Ordering::Relaxed) }
    fn try_acquire(&self) -> Result<Self::Guard, WouldBlock> {
        if self.locked.load(Ordering::Relaxed) { return Err(WouldBlock); }
        if self.locked.swap(true, Ordering::Acquire) { Err(WouldBlock) } else { Ok(()) }
    }
}

impl TimeoutLock for Ttas {
    fn timeout_acquire(&self, timeout: Instant) -> Result<Self::Guard, TimedOut> {
        loop {
            while self.locked.load(Ordering::Relaxed) {
                timing::check_timeout(timeout)?;
                hint::spin_loop();
            }
            if !self.locked.swap(true, Ordering::Acquire) { return Ok(()); }
        }
    }
}
