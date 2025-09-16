//! Error types used in the signatures of various algorithms.

use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// Indicates that a wait-free operation, such as `try_lock`, failed where a blocking operation might have succeeded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WouldBlock;

/// Indicates that a time-bound operation, such as `try_lock_until`, exceeded its time limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimedOut;

/// The result of a non-blocking operation, such as `try_lock`.
pub type WaitfreeResult<T> = Result<T, WouldBlock>;

/// The result of a time-bound operation, such as `try_lock_until`.
pub type TimeoutResult<T> = Result<T, TimedOut>;

impl Display for WouldBlock {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt("operation not completed because it would block", f)
    }
}

impl Error for WouldBlock { }

impl Display for TimedOut {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { Display::fmt("operation timed out", f) }
}

impl Error for TimedOut { }
