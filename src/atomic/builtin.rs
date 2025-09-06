//! Temporary implementation detail to capture common behavior of the various builtin atomic types in [`std::sync`].

use std::fmt::Debug;
use std::hash::Hash;
use std::sync::atomic::*;

/// One of the builtin atomic types in [`std::sync`].
pub trait BuiltinAtomic: Send + Sync {
    type Inner: Copy + Debug + Hash;
    fn new(inner: Self::Inner) -> Self;
    fn get_mut(&mut self) -> &mut Self::Inner;
    fn load(&self, order: Ordering) -> Self::Inner;
    fn store(&self, inner: Self::Inner, order: Ordering);
    fn swap(&self, inner: Self::Inner, order: Ordering) -> Self::Inner;
    fn compare_exchange(&self, current: Self::Inner, new: Self::Inner, success: Ordering, failure: Ordering)
    -> Result<Self::Inner, Self::Inner>;
    fn compare_exchange_weak(&self, current: Self::Inner, new: Self::Inner, success: Ordering, failure: Ordering)
    -> Result<Self::Inner, Self::Inner>;
}

macro_rules! impl_builtin_atomic {
    ($builtin:ty, $inner:ty) => {
        type Inner = $inner;
        fn new(inner: $inner) -> $builtin { <$builtin>::new(inner) }
        fn get_mut(&mut self) -> &mut $inner { <$builtin>::get_mut(self) }
        fn load(&self, order: Ordering) -> $inner { <$builtin>::load(self, order) }
        fn store(&self, inner: $inner, order: Ordering) { <$builtin>::store(self, inner, order); }
        fn swap(&self, inner: $inner, order: Ordering) -> $inner { <$builtin>::swap(self, inner, order) }
        fn compare_exchange(&self, current: $inner, new: $inner, success: Ordering, failure: Ordering)
        -> Result<$inner, $inner> {
            <$builtin>::compare_exchange(self, current, new, success, failure)
        }
        fn compare_exchange_weak(&self, current: $inner, new: $inner, success: Ordering, failure: Ordering)
        -> Result<$inner, $inner> {
            <$builtin>::compare_exchange_weak(self, current, new, success, failure)
        }
    };
}

#[cfg(target_has_atomic = "8")] impl BuiltinAtomic for AtomicBool { impl_builtin_atomic!(AtomicBool, bool); }
#[cfg(target_has_atomic = "8")] impl BuiltinAtomic for AtomicU8 { impl_builtin_atomic!(AtomicU8, u8); }
#[cfg(target_has_atomic = "ptr")] impl<T> BuiltinAtomic for AtomicPtr<T> {
    impl_builtin_atomic!(AtomicPtr<T>, *mut T);
}
