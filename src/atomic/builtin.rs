//! Temporary implementation detail to capture common behavior of the various builtin atomic types
//! in [`std::sync`].

use std::sync::atomic::*;

/// One of the builtin atomic types in [`std::sync`].
pub trait BuiltinAtomic: Send + Sync {
    type Inner: Copy;
    fn new(inner: Self::Inner) -> Self;
    fn get_mut(&mut self) -> &mut Self::Inner;
    fn load(&self, order: Ordering) -> Self::Inner;
    fn store(&self, inner: Self::Inner, order: Ordering);
    fn swap(&self, inner: Self::Inner, order: Ordering) -> Self::Inner;
    fn compare_exchange(
        &self, current: Self::Inner, new: Self::Inner, success: Ordering, failure: Ordering
    ) -> Result<Self::Inner, Self::Inner>;
    fn compare_exchange_weak(
        &self, current: Self::Inner, new: Self::Inner, success: Ordering, failure: Ordering
    ) -> Result<Self::Inner, Self::Inner>;
}

pub trait BuiltinBitwiseAtomic: BuiltinAtomic {
    fn fetch_and(&self, value: Self::Inner, order: Ordering) -> Self::Inner;
    fn fetch_nand(&self, value: Self::Inner, order: Ordering) -> Self::Inner;
    fn fetch_or(&self, value: Self::Inner, order: Ordering) -> Self::Inner;
    fn fetch_xor(&self, value: Self::Inner, order: Ordering) -> Self::Inner;
}

pub trait BuiltinNumericAtomic: BuiltinBitwiseAtomic {
    fn fetch_add(&self, value: Self::Inner, order: Ordering) -> Self::Inner;
    fn fetch_sub(&self, value: Self::Inner, order: Ordering) -> Self::Inner;
    fn fetch_max(&self, value: Self::Inner, order: Ordering) -> Self::Inner;
    fn fetch_min(&self, value: Self::Inner, order: Ordering) -> Self::Inner;
}

macro_rules! impl_builtin_atomic {
    ($builtin:ty, $inner:ty) => {
        type Inner = $inner;
        fn new(inner: $inner) -> $builtin { <$builtin>::new(inner) }
        fn get_mut(&mut self) -> &mut $inner { <$builtin>::get_mut(self) }
        fn load(&self, order: Ordering) -> $inner { <$builtin>::load(self, order) }
        fn store(&self, inner: $inner, order: Ordering) { <$builtin>::store(self, inner, order); }
        fn swap(&self, inner: $inner, order: Ordering) -> $inner {
            <$builtin>::swap(self, inner, order)
        }
        fn compare_exchange(
            &self, current: $inner, new: $inner, success: Ordering, failure: Ordering
        ) -> Result<$inner, $inner> {
            <$builtin>::compare_exchange(self, current, new, success, failure)
        }
        fn compare_exchange_weak(
            &self, current: $inner, new: $inner, success: Ordering, failure: Ordering
        ) -> Result<$inner, $inner> {
            <$builtin>::compare_exchange_weak(self, current, new, success, failure)
        }
    };
}

macro_rules! impl_builtin_bitwise_atomic {
    ($builtin:ty) => {
        fn fetch_and(&self, value: Self::Inner, order: Ordering) -> Self::Inner {
            <$builtin>::fetch_and(self, value, order)
        }
        fn fetch_nand(&self, value: Self::Inner, order: Ordering) -> Self::Inner {
            <$builtin>::fetch_nand(self, value, order)
        }
        fn fetch_or(&self, value: Self::Inner, order: Ordering) -> Self::Inner {
            <$builtin>::fetch_or(self, value, order)
        }
        fn fetch_xor(&self, value: Self::Inner, order: Ordering) -> Self::Inner {
            <$builtin>::fetch_xor(self, value, order)
        }
    };
}

macro_rules! impl_builtin_numeric_atomic {
    ($builtin:ty) => {
        fn fetch_add(&self, value: Self::Inner, order: Ordering) -> Self::Inner {
            <$builtin>::fetch_add(self, value, order)
        }
        fn fetch_sub(&self, value: Self::Inner, order: Ordering) -> Self::Inner {
            <$builtin>::fetch_sub(self, value, order)
        }
        fn fetch_max(&self, value: Self::Inner, order: Ordering) -> Self::Inner {
            <$builtin>::fetch_max(self, value, order)
        }
        fn fetch_min(&self, value: Self::Inner, order: Ordering) -> Self::Inner {
            <$builtin>::fetch_min(self, value, order)
        }
    };
}

#[cfg(target_has_atomic = "8")] impl BuiltinAtomic for AtomicBool {
    impl_builtin_atomic!(AtomicBool, bool);
}
#[cfg(target_has_atomic = "8")] impl BuiltinAtomic for AtomicU8 {
    impl_builtin_atomic!(AtomicU8, u8);
}
#[cfg(target_has_atomic = "32")] impl BuiltinAtomic for AtomicU32 {
    impl_builtin_atomic!(AtomicU32, u32);
}
#[cfg(target_has_atomic = "ptr")] impl BuiltinAtomic for AtomicUsize {
    impl_builtin_atomic!(AtomicUsize, usize);
}
#[cfg(target_has_atomic = "ptr")] impl<T> BuiltinAtomic for AtomicPtr<T> {
    impl_builtin_atomic!(AtomicPtr<T>, *mut T);
}

#[cfg(target_has_atomic = "8")] impl BuiltinBitwiseAtomic for AtomicBool {
    impl_builtin_bitwise_atomic!(AtomicBool);
}
#[cfg(target_has_atomic = "8")] impl BuiltinBitwiseAtomic for AtomicU8 {
    impl_builtin_bitwise_atomic!(AtomicU8);
}
#[cfg(target_has_atomic = "32")] impl BuiltinBitwiseAtomic for AtomicU32 {
    impl_builtin_bitwise_atomic!(AtomicU32);
}
#[cfg(target_has_atomic = "ptr")] impl BuiltinBitwiseAtomic for AtomicUsize {
    impl_builtin_bitwise_atomic!(AtomicUsize);
}

#[cfg(target_has_atomic = "8")] impl BuiltinNumericAtomic for AtomicU8 {
    impl_builtin_numeric_atomic!(AtomicU8);
}
#[cfg(target_has_atomic = "32")] impl BuiltinNumericAtomic for AtomicU32 {
    impl_builtin_numeric_atomic!(AtomicU32);
}
#[cfg(target_has_atomic = "ptr")] impl BuiltinNumericAtomic for AtomicUsize {
    impl_builtin_numeric_atomic!(AtomicUsize);
}
