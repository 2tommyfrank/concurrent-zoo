//! Extension of the builtin atomics to handle arbitrary types.

#[cfg(target_has_atomic = "32")]
use std::sync::atomic::AtomicU32;
#[cfg(target_has_atomic = "ptr")]
use std::sync::atomic::AtomicUsize;
#[cfg(target_has_atomic = "8")] use std::sync::atomic::{AtomicBool, AtomicU8};

use super::builtin::BuiltinAtomic;

/// A type which supports atomic operations via conversion to and from a primitive type.
pub trait Atom {
    /// Any builtin atomic type in [`std::sync`] of size larger than or equal to `Self`.
    type Builtin: BuiltinAtomic;
    /// Converts a value of type `Self` into a primitive value which can be used with the builtin
    /// atomic type. This function is a right inverse of `from_primitive`.
    fn as_primitive(this: &Self) -> Primitive<Self>;
    /// Converts a primitive value which can be used with the builtin atomic type into a value of
    /// type `Self`. This function is a left inverse of `as_primitive`.
    /// 
    /// # Safety
    /// 
    /// The caller must ensure that the resulting value is valid, and that no duplication will
    /// occur unless [`Self: Copy`][Copy].
    unsafe fn from_primitive(primitive: Primitive<Self>) -> Self;
}

/// The [`Copy`] type used as the current value in compare-and-swap operations on `T`.
pub type Primitive<T> = <<T as Atom>::Builtin as BuiltinAtomic>::Inner;

pub trait BitwiseAtom: Atom + Copy { }
pub trait NumericAtom: BitwiseAtom { }

macro_rules! impl_builtin_atom {
    ($atom:ty, $builtin:ty) => {
        type Builtin = $builtin;
        fn as_primitive(this: &Self) -> Primitive<Self> { *this }
        unsafe fn from_primitive(primitive: Primitive<Self>) -> Self { primitive }
    };
}

#[cfg(target_has_atomic = "8")] impl Atom for bool { impl_builtin_atom!(bool, AtomicBool); }
#[cfg(target_has_atomic = "8")] impl Atom for u8 { impl_builtin_atom!(u8, AtomicU8); }
#[cfg(target_has_atomic = "32")] impl Atom for u32 { impl_builtin_atom!(u32, AtomicU32); }
#[cfg(target_has_atomic = "ptr")] impl Atom for usize { impl_builtin_atom!(usize, AtomicUsize); }

#[cfg(target_has_atomic = "8")] impl BitwiseAtom for bool { }
#[cfg(target_has_atomic = "8")] impl BitwiseAtom for u8 { }
#[cfg(target_has_atomic = "32")] impl BitwiseAtom for u32 { }
#[cfg(target_has_atomic = "ptr")] impl BitwiseAtom for usize { }

#[cfg(target_has_atomic = "8")] impl NumericAtom for u8 { }
#[cfg(target_has_atomic = "32")] impl NumericAtom for u32 { }
#[cfg(target_has_atomic = "ptr")] impl NumericAtom for usize { }
