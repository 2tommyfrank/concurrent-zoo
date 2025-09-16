//! A collection of synchronization primitives and synchronized data structures that make use of atomic operations.
//! Algorithms adapted from *The Art of Multiprocessor Programming*, 2nd edition.

#![feature(integer_atomics)]
#![feature(ptr_as_ref_unchecked)]
#![feature(random)]
#![feature(strict_provenance_lints)]
#![feature(unsafe_cell_access)]

#![deny(fuzzy_provenance_casts)]
#![deny(lossy_provenance_casts)]
#![warn(missing_docs)]
#![warn(private_bounds)]
#![warn(redundant_imports)]
#![warn(unnameable_types)]
#![warn(unused_crate_dependencies)]

pub mod lock;
pub mod count;

mod atomic;
mod error;
mod timing;

pub use error::{WouldBlock, TimedOut, WaitfreeResult, TimeoutResult};

#[doc(hidden)] pub use timing::duration_as_nanos; // used by `Ebo!`
