//! 

mod list;

pub use list::ListSet;

/// An unordered collection with no duplicates which can be modified from a shared reference.
/// 
/// This collection has two type parameters, `T` and `Q`, which can be thought of as "value" and
/// "key", respectively. Elements that exist within the set are represented by `T` values, while
/// queries of set elements are represented by `Q` values. Typically, `T` will implement
/// [`Borrow<Q>`]; for example, if `T` is [`String`], then `Q` could be [`str`]. Alternatively, for
/// a hash set, `Q` could be the hash type. Regardless, the trait implementor must declare when two
/// values are considered duplicates and how keys are matched to values.
/// 
/// Implementors must ensure all methods are linearizable; that is, it should not be possible to
/// distinguish different set implementations using the set interface alone.
/// 
/// [`Borrow<Q>`]: std::borrow::Borrow
pub trait Set<T, Q: ?Sized = T> {
    /// Returns `true` if the set contains no elements.
    fn is_empty(&self) -> bool;

    /// Removes all values from the set.
    fn clear(&self);

    /// Returns `true` if the set contains a value that matches the given key.
    fn contains(&self, key: &Q) -> bool;

    /// Adds the given value to the set and returns `true`, unless it is a duplicate of an existing
    /// set element, in which case `false` is returned.
    fn insert(&self, value: T) -> bool;

    /// Unconditionally adds the given value to the set, replacing and returning an existing
    /// duplicate value if one is present.
    fn replace(&self, value: T) -> Option<T>;

    /// Removes and returns a value in the set that matches the given key, if such a value is
    /// present.
    fn take(&self, key: &Q) -> Option<T>;

    /// Removes a value in the set that matches the given key and returns `true`, unless no such
    /// value is present, in which case `false` is returned.
    fn remove(&self, key: &Q) -> bool { self.take(key).is_some() }
}
