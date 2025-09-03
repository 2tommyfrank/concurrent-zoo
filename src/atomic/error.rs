use std::fmt::Debug;

use super::{Atom, Primitive};

/// Indicates that [`compare_exchange`] or [`compare_exchange_weak`] failed.
/// 
/// [`compare_exchange`]: super::Atomic::compare_exchange
/// [`compare_exchange_weak`]: super::Atomic::compare_exchange_weak
#[derive(Clone, Copy, Debug, Hash)]
pub struct CompareExchangeError<T: Atom> {
    /// The current value of the builtin atomic, as a primitive.
    pub actual: Primitive<T>,
    /// The value that would have replaced `actual` if the operation had succeeded.
    pub recovered: T,
}

/// The result of [`compare_exchange`] or [`compare_exchange_weak`]. When `Ok`, the contained value is the old value of
/// the atomic.
/// 
/// [`compare_exchange`]: super::Atomic::compare_exchange
/// [`compare_exchange_weak`]: super::Atomic::compare_exchange_weak
pub type CompareExchangeResult<T> = Result<T, CompareExchangeError<T>>;
