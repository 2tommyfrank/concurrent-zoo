//! A unified interface for linked list algorithms which permit concurrent modification, implemented via mutual
//! exclusion and atomic operations.

use crate::WouldBlock;

/// A concurrent algorithm for managing linked lists of `T`.
#[expect(private_bounds)]
pub trait Link<T>: Sealed {
    /// An owned sequential collection of `T` which can be queried and modified concurrently from a shared reference.
    #[doc(hidden)] type LinkedList;

    /// A shared pointer which can concurrently query and modify a list of `T`.
    #[expect(private_bounds)]
    #[doc(hidden)] type LinkCursor<'a>: Cursor<Item = T, Sequence = Self::LinkedList>;

    /// Creates an empty list.
    #[doc(hidden)] fn empty() -> Self::LinkedList;

    /// Returns `true` if the list contains no elements.
    #[doc(hidden)] fn is_empty(list: &Self::LinkedList) -> bool;

    /// Removes all items from a list.
    #[doc(hidden)] fn clear(list: &Self::LinkedList);

    /// Creates a cursor positioned at the front of a list.
    #[doc(hidden)] fn front(list: &Self::LinkedList) -> Self::LinkCursor<'_>;
}

/// Returned when a [`Cursor`] fails to remove or replace an item from a sequence.
pub(super) enum CursorRemoveError {
    /// Indicates that a [`Cursor`] was not positioned in front of an item.
    EndOfSequence,
    /// Indicates that a [`Cursor`] could not complete an operation because it was invalid.
    WouldBlock,
}

/// A pointer into a sequence which can seek forward, query, insert, and remove items.
/// 
/// Unlike an iterator, which partitions a borrow of a container into borrows of individual items, a cursor cannot
/// yield multiple items at once. Instead, a cursor is positioned either at the beginning or end of a sequence or
/// between two items, called the predecessor and successor; it may mutate the structure of the sequence at that
/// position only.
/// 
/// Cursors are used in linked list algorithms; see [`Link`].
/// 
/// # Validity
/// 
/// A cursor is considered valid if and only if one of the following is true:
/// 
/// 1. The cursor is at the beginning of the sequence and its successor is the first element of the sequence;
/// 2. The cursor is at the end of the sequence and its predecessor is the last element of the sequence;
/// 3. The cursor is between a predecessor and a sucessor which are contiguous within the sequence.
/// 
/// Whenever a cursor inserts, replaces, or removes an item, it may become invalidated, along with any other co-located
/// cursors. Also, if a cursor replaces or removes an item, any cursor immediately following the modified item may
/// become invalidated. Invalid cursors do not have undefined behavior, but any attempts to modify the sequence through
/// them will fail. An invalid cursor can sometimes be made valid again by advancing it.
// 
// Note: A position p in a sequence is considered *co-located* with a cursor if both of the following are true:
// 1. the cursor having a predecessor implies that p is after the predecessor;
// 2. the cursor having a successor implies that p is before the successor.
pub(super) trait Cursor {
    /// The type which can be queried, inserted, and removed by the cursor.
    type Item;

    /// A collection of [`Item`] which can be queried and modified by the cursor.
    /// 
    /// [`Item`]: Cursor::Item
    type Sequence;

    /// Moves the cursor forward past the successor and returns `true`, or returns `false` if the cursor is at the end
    /// of the sequence. The current successor becomes the new predecessor, and the item immediately following it
    /// becomes the new successor.
    /// 
    /// If the cursor is invalid when this method is called, it may become valid again by the time the method returns.
    /// In particular, if the successor belongs to the sequence, the cursor will become valid at some point during the
    /// method call. On the other hand, if the successor does not belong to the sequence, the cursor will remain
    /// invalid, and the new successor will be some unspecified item either inside or outside of the sequence.
    fn advance(&mut self) -> bool;

    /// Returns the successor item, or `None` if the cursor is at the end of the sequence.
    /// 
    /// If the cursor is invalid when this method is called, the returned item may not actually be in the sequence.
    /// After peeking, call [`Cursor::validate`] to double-check.
    fn peek(&self) -> Option<&Self::Item>;

    /// Returns whether the cursor is valid, i.e. whether the predecessor and successor items are contiguous in the
    /// sequence.
    /// 
    /// A cursor becomes invalid when either the item before or after it is modified, or when an item is inserted where
    /// the cursor is located. Cursors sometimes become valid again when they are advanced; see [`Cursor::advance`].
    fn validate(&self) -> bool;

    /// Returns whether the cursor's successor is currently in the sequence.
    /// 
    /// This also determines whether advancing the cursor will make it valid; see [`Cursor::advance`].
    fn validate_next(&self) -> bool;

    /// Inserts an item where the cursor is located, between the predecessor and successor; invalidates the cursor.
    /// 
    /// If the cursor is already invalid when this method is called, it errors instead and returns the item passed as
    /// an argument.
    fn insert(&mut self, item: Self::Item) -> Result<(), (WouldBlock, Self::Item)>;

    /// Replaces and returns the successor item; invalidates the cursor.
    /// 
    /// If the cursor is already invalid, or if the cursor is at the end of the sequence when this method is called, it
    /// errors instead and returns the item passed as an argument.
    fn replace(&mut self, item: Self::Item) -> Result<Self::Item, (CursorRemoveError, Self::Item)>;

    /// Removes and returns the successor item; invalidates the cursor.
    /// 
    /// If the cursor is already invalid, or if the cursor is at the end of the sequence when this method is called, it
    /// errors instead.
    fn remove(&mut self) -> Result<Self::Item, CursorRemoveError>;
}

trait Sealed { }
