//! Error types which may be returned by concurrent operations.

use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter};
use std::hash::{Hash, Hasher};

use super::atomic::{Atom, Primitive};

/// Indicates that [`compare_exchange`] or [`compare_exchange_weak`] failed.
/// 
/// [`compare_exchange`]: super::Atomic::compare_exchange
/// [`compare_exchange_weak`]: super::Atomic::compare_exchange_weak
#[derive(Clone, Copy)]
pub struct CompareExchangeError<T: Atom> {
    /// The current value of the builtin atomic, as a primitive.
    pub actual: Primitive<T>,
    /// The value that would have replaced `actual` if the operation had succeeded.
    pub recovered: T,
}

/// Returned when a [`Cursor`] fails to remove or replace an item from a sequence.
/// 
/// [`Cursor`]: super::link::Cursor
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CursorRemoveError {
    /// Indicates that a [`Cursor`][super::link::Cursor] was not positioned in front of an item.
    EndOfSequence,
    /// Indicates that a [`Cursor`][super::link::Cursor] could not complete an operation because it
    /// was invalid.
    WouldBlock,
}

/// Indicates that a time-bound operation, such as [`try_lock_until`], exceeded its time limit.
/// 
/// [`try_lock_until`]: super::lock::Mutex::try_lock_until
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimedOut;

/// Indicates that a wait-free operation, such as [`try_lock`], failed where a blocking operation
/// might have succeeded.
/// 
/// [`try_lock`]: super::lock::Mutex::try_lock
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WouldBlock;

impl<T: Atom + Debug> Debug for CompareExchangeError<T> where Primitive<T>: Debug {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut debug_struct = f.debug_struct("CompareExchangeError");
        debug_struct.field("actual", &self.actual);
        debug_struct.field("recovered", &self.recovered);
        debug_struct.finish()
    }
}

impl<T: Atom> Display for CompareExchangeError<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt("compare exchange failed", f)
    }
}

impl<T: Atom + Hash> Hash for CompareExchangeError<T> where Primitive<T>: Hash {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.actual.hash(state);
        self.recovered.hash(state);
    }
}

impl Display for CursorRemoveError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::EndOfSequence => Display::fmt("there was no item to remove", f),
            Self::WouldBlock => Display::fmt("cannot remove from invalid cursor", f),
        }
    }
}

impl Display for TimedOut {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt("operation timed out", f)
    }
}

impl Display for WouldBlock {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt("operation not completed because it would block", f)
    }
}

impl<T: Atom + Debug> Error for CompareExchangeError<T> where Primitive<T>: Debug { }
impl Error for CursorRemoveError { }
impl Error for TimedOut { }
impl Error for WouldBlock { }
