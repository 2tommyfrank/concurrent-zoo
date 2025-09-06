#![cfg(test)]

use std::ptr;
use std::sync::atomic::{AtomicU8, Ordering::*};

use super::*;

/// Tests that methods on the generic atomic update the inner value correctly.
#[test] fn test_copy_atomic() {
    let mut atomic = Atomic::new(CopyAtom(false));
    assert_eq!(atomic.get(), CopyAtom(false), "value should be false");
    assert_eq!(atomic.load(Relaxed), CopyAtom(false), "value should be false");
    atomic.set(CopyAtom(true));
    assert_eq!(atomic.get(), CopyAtom(true), "value should be true");
    assert_eq!(atomic.load(Relaxed), CopyAtom(true), "value should be true");
    atomic.store(CopyAtom(false), Relaxed);
    assert_eq!(atomic.get(), CopyAtom(false), "value should be false");
    assert_eq!(atomic.load(Relaxed), CopyAtom(false), "value should be false");
    let result = atomic.compare_exchange(2, CopyAtom(true), Relaxed, Relaxed);
    assert!(result.is_err(), "compare_exchange should fail with invalid primitive");
    assert_eq!(atomic.get(), CopyAtom(false), "value should be false");
    assert_eq!(atomic.load(Relaxed), CopyAtom(false), "value should be false");
    let result = atomic.compare_exchange(0, CopyAtom(true), Relaxed, Relaxed);
    assert!(result.is_ok(), "compare_exchange should succeed with correct primitive");
    assert_eq!(atomic.get(), CopyAtom(true), "value should be true");
    assert_eq!(atomic.load(Relaxed), CopyAtom(true), "value should be true");
}

/// Tests drop behavior with the generic atomic.
#[test] fn test_noncopy_atomic() {
    let detector = AtomicU8::new(0);
    let atomic = Atomic::new(DetectDrop(&detector));
    assert_eq!(detector.load(Relaxed), 0, "atom should not have been dropped during atomic intialization");
    let atom2 = DetectDrop(&detector);
    let primitive1 = Atom::as_primitive(&atom2);
    let atom1 = atomic.swap(atom2, Relaxed);
    assert_eq!(detector.load(Relaxed), 0, "atom should not have been dropped during swap");
    drop(atom1);
    match atomic.compare_exchange(primitive1, DetectDrop(&detector), Relaxed, Relaxed) {
        Ok(atom2) => {
            assert_eq!(detector.load(Relaxed), 1, "atom should not have been dropped during compare_exchange");
            drop(atom2);
        },
        Err(_) => panic!("compare_exchange should have succeeded"),
    }
    match atomic.compare_exchange(ptr::null_mut(), DetectDrop(&detector), Relaxed, Relaxed) {
        Ok(_) => panic!("compare_exchange should have failed"),
        Err(CompareExchangeError { actual: _, recovered: atom3 }) => {
            assert_eq!(detector.load(Relaxed), 2, "recovered atom should not have been dropped");
            drop(atom3);
        },
    }
    let atom4 = atomic.into_inner();
    assert_eq!(detector.load(Relaxed), 3, "atom should not have been dropped during into_inner");
    drop(atom4);
    let atomic = Atomic::new(DetectDrop(&detector));
    drop(atomic);
    assert_eq!(detector.load(Relaxed), 5, "atom should have been dropped when atomic was dropped");
}

/// A boolean whose primitive representation is a u8 (so there are invalid representations for test purposes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CopyAtom(bool);

impl Atom for CopyAtom {
    type Builtin = AtomicU8;
    fn as_primitive(this: &Self) -> Primitive<Self> {
        if this.0 { 1 } else { 0 }
    }
    unsafe fn from_primitive(primitive: Primitive<Self>) -> Self {
        match primitive {
            0 => Self(false),
            1 => Self(true),
            i => panic!("should not have attempted to convert invalid primitive {i} to CopyAtom"),
        }
    }
}

/// A struct that increments a referenced integer when dropped.
struct DetectDrop<'a>(&'a AtomicU8);

impl Atom for DetectDrop<'_> {
    type Builtin = AtomicPtr<AtomicU8>;
    fn as_primitive(this: &Self) -> Primitive<Self> { (&raw const *this.0).cast_mut() }
    unsafe fn from_primitive(primitive: Primitive<Self>) -> Self {
        // SAFETY: the caller ensures that `detector` is a valid reference.
        let detector = unsafe { primitive.as_ref_unchecked() };
        DetectDrop(detector)
    }
}

impl Drop for DetectDrop<'_> {
    fn drop(&mut self) { self.0.fetch_add(1, Relaxed); }
}
