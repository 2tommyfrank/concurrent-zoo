use std::borrow::Borrow;
use std::cmp::Ordering;

use crate::WouldBlock;
use crate::link::{Cursor, CursorRemoveError, Link};

use super::Set;

/// A set implemented with a concurrent linked list.
// 
// # Invariants
// 
// No two items in the linked list are equal. Furthermore, if `a < b` for two items `a` and `b`, then `a` is sequenced
// before `b` in the list.
// 
// # Abstraction map
// 
// An item is an element of the set if and only if it is in the linked list.
pub struct ListSet<T: PartialOrd, K: Link<T>>(K::LinkedList);

impl<T: PartialOrd, K: Link<T>> ListSet<T, K> {
    /// Creates an empty set.
    pub fn new() -> Self {
        // INVARIANTS: Vacuously true since the list does not have at least two elements to compare.
        ListSet(K::empty())
    }
}

impl<T: PartialOrd, K: Link<T>> Default for ListSet<T, K> {
    /// Creates an empty set.
    fn default() -> Self { Self::new() }
}

impl<T: PartialOrd, K: Link<T>> FromIterator<T> for ListSet<T, K> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let set = Self::new();
        // INVARIANTS: True via induction. Both invariants are true before the for loop, and they are upheld on each
        // iteration of the loop by `ListSet::insert`.
        for value in iter.into_iter() { set.insert(value); }
        set
    }
}

impl<Q: ?Sized + PartialOrd, T: Borrow<Q> + PartialOrd, K: Link<T>> Set<T, Q> for ListSet<T, K> {
    // LINEARIZATION POINT: at `Link::is_empty`.
    fn is_empty(&self) -> bool { K::is_empty(&self.0) }

    // LINEARIZATION POINT: at `Link::clear`.
    fn clear(&self) {
        // INVARIANTS: Vacuously true when all items are removed from the list.
        K::clear(&self.0);
    }

    // LINEARIZATION POINT: at either the last call to `Cursor::validate` when it returns `true`, or the last call to
    // `find` when it returns `false`.
    fn contains(&self, key: &Q) -> bool {
        let mut cursor = K::front(&self.0);
        find(&mut cursor, key) && cursor.validate_next()
    }

    // LINEARIZATION POINT: at either the last call to `Cursor::validate` when it returns `true`, or the last call to
    // `Cursor::insert` when it returns `Ok`.
    fn insert(&self, mut value: T) -> bool {
        loop {
            let mut cursor = K::front(&self.0);
            if find(&mut cursor, value.borrow()) {
                if cursor.validate_next() { return false; }
            } else {
                // INVARIANTS: Let y be the value to insert. If `insert` returns `Err`, then the list is unchanged, and
                // both invariants are upheld. Otherwise, if `insert` returns `Ok`, then the cursor is valid
                // immediately when the insertion happens. In this case, we must prove the invariants are upheld:
                // 
                // 1. None of the existing items in the list are equal; it suffices to show that none of them equal y,
                //    either. From Invariant 2, an item equal to y cannot be positioned after the cursor, for if the
                //    cursor has a successor, it is greater than y, and thus greater than any item equal to y. However,
                //    the lemma below shows that even this case is impossible.
                // 2. All existing items in the list are sequenced correctly as long as Invariant 2 is upheld
                //    elsewhere; it suffices to show first that y will be sequenced after any existing item less than
                //    y, and second that y will be sequenced before any existing item greater than y. The former is
                //    proven here; the latter is proven in the lemma below.
                //    
                //    Let w be an item in the list less than y. If the cursor is at the end of the list, then y will be
                //    inserted after any other item, including w. Otherwise, the cursor has a sucessor z. Since the
                //    cursor has not been modified since `find` returned, z must be greater than y. By transitivity,
                //    z > y > w, so by Invariant 2, w must be sequenced before z in the list. Then z is not the first
                //    element in the list even though the cursor is valid, so the cursor must also have a predecessor
                //    x. Since x and z are contiguous, w must be either x or some other item sequenced before x, which
                //    will remain sequenced before y once it is inserted.
                //    
                // Lemma: Assume towards contradiction that the cursor is valid, but that there exists some list item
                // before the cursor which is greater than or equal to y. Such an item could not have been in the list
                // while the cursor was traversing it; otherwise, it would at some point have been the cursor's
                // successor, and `find` would have halted then. Instead, there must have been an earliest time since
                // `find` was called at which an item w was inserted into the list at or in front of the cursor, even
                // though w >= y. (Note that w could not have replaced an existing item, since the replaced item would
                // equal w and thus also be greater than or equal to y.) At the time w was inserted, the cursor could
                // not have been at the end of the list; otherwise, `find` would halt with the predecessor set to an
                // item before w, making the cursor invalid. Instead, the cursor must have had a successor, so w could
                // not have been inserted at the end of the list. Thus, w was inserted in front an item x, which is
                // greater than w. By transitivity, x > w >= y, but x is still sequenced before y: even though the
                // cursor's successor may be set to x, it must advance beyond this point to become valid again. The
                // fact that x existed in the list before w and was greater than or equal to y contradicts the fact
                // that w was the earliest such item to be inserted. The resolution to this contradiction is that no
                // item greater than or equal to y can be sequenced before it.
                match cursor.insert(value) {
                    Ok(()) => return true,
                    Err((WouldBlock, recovered)) => { value = recovered; },
                }
            }
        }
    }

    // LINEARIZATION POINT: at either the last call to `Cursor::replace` when it returns `Ok`, or the last call to
    // `Cursor::insert` when it returns `Ok`.
    fn replace(&self, mut value: T) -> Option<T> {
        loop {
            let mut cursor = K::front(&self.0);
            if find(&mut cursor, value.borrow()) {
                // INVARIANTS: Let x be the item to insert, and let y be the item to remove, which equals x.
                // 1. None of the existing items in the list are equal. It suffices to show that none of them equal x
                //    except for y. Let z be any item in the list equal to x. Since z = x = y, and since no two items
                //    in the list may be equal, z and y must be the same item.
                // 2. All the existing items in the list are sequenced correctly. For any existing item w which is less
                //    than x, w is also less than y, so it must be sequenced before y. Since the cursor must be valid
                //    for the replacement to succeed, w is either the cursor's predecessor or some item before it, so y
                //    is inserted after w. On the other hand, for any existing item z which is greater than x, z is
                //    also greater than y, so it must be sequenced after y; x will be inserted before z.
                match cursor.replace(value) {
                    Ok(value) => return Some(value),
                    Err((CursorRemoveError::EndOfSequence, _)) => panic!(
                        "value was successfully found, so cursor should not be at the end of the list"
                    ),
                    Err((CursorRemoveError::WouldBlock, recovered)) => { value = recovered; },
                }
            } else {
                // INVARIANTS: Same as for `ListSet::insert`.
                match cursor.insert(value) {
                    Ok(()) => return None,
                    Err((WouldBlock, recovered)) => { value = recovered; },
                }
            }
        }
    }

    // LINEARIZATION POINT: at either the last call to `Cursor::remove` when it returns `Ok`, or the last call to
    // `Cursor::validate` when it returns `true`.
    fn take(&self, key: &Q) -> Option<T> {
        loop {
            let mut cursor = K::front(&self.0);
            if find(&mut cursor, key) {
                // INVARIANTS: Not violated by removing an element since they both use a universal quantifier over the
                // list items.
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
