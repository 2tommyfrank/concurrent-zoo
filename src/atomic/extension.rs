//! Extension of the builtin atomics to handle arbitrary types.

use super::builtin::BuiltinAtomic;

/// A type which supports atomic operations via conversion to and from a primitive type.
pub trait Atom {
    /// Any builtin atomic type in `std::sync` of size larger than or equal to `Self`.
    type Builtin: BuiltinAtomic;
    /// Converts a value of type `Self` into a primitive value which can be used with the builtin atomic type. This
    /// function is a right inverse of `from_primitive`.
    fn as_primitive(this: &Self) -> Primitive<Self>;
    /// Converts a primitive value which can be used with the builtin atomic type into a value of type `Self`. This
    /// function is a left inverse of `as_primitive`.
    /// 
    /// # Safety
    /// 
    /// The caller must ensure that the resulting value is valid, and that no duplication will occur unless `Self:
    /// Copy`.
    unsafe fn from_primitive(primitive: Primitive<Self>) -> Self;
}

/// The [`Copy`] type used as the current value in compare-and-swap operations on `T`.
pub type Primitive<T> = <<T as Atom>::Builtin as BuiltinAtomic>::Inner;
