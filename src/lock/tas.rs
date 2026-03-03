#![cfg(target_has_atomic = "8")]

use std::hint;
use std::sync::atomic::Ordering;
use std::time::Instant;

use crate::atomic::Atomic;
use crate::error::{TimedOut, WouldBlock};
use crate::timing;

use super::{Lock, TimeoutLock, TryLock};

/// A locking algorithm that uses atomic swaps on a boolean flag.
/// 
/// This algorithm is simple and requires minimal space, but it is very slow when the lock is contended. Even unlocking
/// can perform poorly due to repeated cache invalidations.
pub struct Tas { locked: Atomic<bool> }

#[doc(hidden)]
impl Default for Tas {
    fn default() -> Self {
        Self { locked: Atomic::new(false) }
    }
}

impl Lock for Tas {
    type Guard = ();
    fn acquire(&self) -> Self::Guard {
        while self.locked.swap(true, Ordering::Acquire) { hint::spin_loop(); }
    }
    fn release(&self, (): Self::Guard) { self.locked.store(false, Ordering::Release); }
}

impl TryLock for Tas {
    fn is_locked(&self) -> bool { self.locked.load(Ordering::Relaxed) }
    fn try_acquire(&self) -> Result<Self::Guard, WouldBlock> {
        if self.locked.swap(true, Ordering::Acquire) { Err(WouldBlock) } else { Ok(()) }
    }
}

impl TimeoutLock for Tas {
    fn timeout_acquire(&self, timeout: Instant) -> Result<Self::Guard, TimedOut> {
        while self.locked.swap(true, Ordering::Acquire) {
            timing::check_timeout(timeout)?;
            hint::spin_loop();
        }
        Ok(())
    }
}
