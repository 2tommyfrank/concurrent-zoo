//! A collection of synchronization primitives and synchronized data structures adapted to Rust
//! from *The Art of Multiprocessor Programming*, 2nd edition.
//! 
//! Currently, this crate includes three submodules, each of which consists of multiple algorithms
//! that each implement a trait in the top-level module. Items in the following modules are meant
//! to be used directly:
//! 
//! * [`set`]: concurrent sets, which implement the [`Set`] trait.
//! 
//! On the other hand, the following modules are meant to be used in conjunction with other types:
//! 
//! * [`lock`]: spinlocks, which implement the [`Lock`] trait. These can be used with
//!   [`Mutex`][lock::Mutex].
//! * [`link`]: concurrent linked lists, which implement the [`Link`] trait. These can be used with
//!   [`ListSet`][set::ListSet].
//! 
//! The algorithms in each module vary in parallelizability, complexity, runtime, and memory
//! consumption. Thus, traits are `dyn`-compatible where possible, allowing for specific algorithms
//! to be switched out with minimal adjustments.

#![feature(box_vec_non_null)]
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

pub mod link;
pub mod lock;
pub mod set;

mod atomic;
mod count;
mod error;
mod tests;
mod timing;

pub use error::{TimedOut, WouldBlock};
pub use link::Link;
pub use lock::{Lock, TimeoutLock, TryLock};
pub use set::Set;

#[doc(hidden)] pub use timing::duration_as_nanos; // used by `Ebo!`
