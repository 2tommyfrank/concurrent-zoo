use std::borrow::Borrow;
use std::cmp::Ordering;

use crate::error::{CursorRemoveError, WouldBlock};
use crate::link::{Cursor, Link};

use super::Set;

/// A set implemented with a concurrent linked list.
pub struct ListSet<T: PartialOrd, K: Link<T>>(K::LinkedList);

impl<T: PartialOrd, K: Link<T>> ListSet<T, K> {
    /// Creates an empty set.
    pub fn new() -> Self { ListSet(K::empty()) }
}

impl<T: PartialOrd, K: Link<T>> Default for ListSet<T, K> {
    /// Creates an empty set.
    fn default() -> Self { Self::new() }
}

impl<T: PartialOrd, K: Link<T>> FromIterator<T> for ListSet<T, K> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let set = Self::new();
        for value in iter.into_iter() { set.insert(value); }
        set
    }
}

impl<Q: ?Sized + PartialOrd, T: Borrow<Q> + PartialOrd, K: Link<T>> Set<T, Q> for ListSet<T, K> {
    fn is_empty(&self) -> bool { K::is_empty(&self.0) }

    fn clear(&self) { K::clear(&self.0); }

    fn contains(&self, key: &Q) -> bool {
        let mut cursor = K::front(&self.0);
        find(&mut cursor, key) && cursor.validate_next()
    }

    fn insert(&self, mut value: T) -> bool {
        loop {
            let mut cursor = K::front(&self.0);
            if find(&mut cursor, value.borrow()) {
                if cursor.validate_next() { return false; }
            } else {
                match cursor.insert(value) {
                    Ok(()) => return true,
                    Err((WouldBlock, recovered)) => { value = recovered; },
                }
            }
        }
    }

    fn replace(&self, mut value: T) -> Option<T> {
        loop {
            let mut cursor = K::front(&self.0);
            if find(&mut cursor, value.borrow()) {
                match cursor.replace(value) {
                    Ok(value) => return Some(value),
                    Err((CursorRemoveError::EndOfSequence, _)) => panic!(
                        "value was successfully found, so cursor should not be at the end of the list"
                    ),
                    Err((CursorRemoveError::WouldBlock, recovered)) => { value = recovered; },
                }
            } else {
                match cursor.insert(value) {
                    Ok(()) => return None,
                    Err((WouldBlock, recovered)) => { value = recovered; },
                }
            }
        }
    }

    fn take(&self, key: &Q) -> Option<T> {
        loop {
            let mut cursor = K::front(&self.0);
            if find(&mut cursor, key) {
                match cursor.remove() {
                    Ok(value) => return Some(value),
                    Err(CursorRemoveError::EndOfSequence) => panic!(
                        "key was successfully found, so cursor should not be at the end of the list"
                    ),
                    Err(CursorRemoveError::WouldBlock) => continue,
                }
            } else { return None; }
        }
    }
}

/// Advances a cursor to the point in a list where a given key should be placed.
/// 
/// The list must be sorted in ascending order, as determined by the [`PartialOrd`] implementation. If the given key is
/// present in the list, the cursor is advanced so that the corresponding value is the cursor's successor, and `true`
/// is returned. If the given key is not present, `false` will be returned, and either the cursor will be at the end of
/// the list or its sucessor will be some value greater than the given key. By contrast, the cursor's predecessor will
/// never have a value greater than or equal to the key, assuming this is true when the function is called. It is a
/// logical error if the [`PartialOrd`] implementations differ between `T` and `Q`.
fn find<Q: ?Sized + PartialOrd, T: Borrow<Q>, C: Cursor<Item = T>>(cursor: &mut C, key: &Q) -> bool {
    while let Some(value) = cursor.peek() {
        match Q::partial_cmp(key, value.borrow()) {
            // the cursor has not yet reached where the value should be placed
            None | Some(Ordering::Less) => { cursor.advance(); },
            // the cursor has found the value
            Some(Ordering::Equal) => return true,
            // the cursor has reached where the value should be placed, but it is absent
            Some(Ordering::Greater) => return false,
        }
    }
    // the cursor is at the end of the list, where the value should be placed
    false
}
