//! Pointer helpers.

use vstd::prelude::*;

verus! {
/// See [`<*mut T>::is_aligned`](https://doc.rust-lang.org/core/primitive.pointer.html#method.is_aligned).
pub assume_specification<T>[ <*mut T>::is_aligned ](p: *mut T) -> bool
    opens_invariants none
    no_unwind
;

/// See https://doc.rust-lang.org/core/primitive.pointer.html#method.wrapping_add
///
/// TODO: Upstream this model; remove it when equivalent vstd support is available.
pub assume_specification<T>[ <*mut T>::wrapping_add ](p: *mut T, count: usize) -> *mut T
    opens_invariants none
    no_unwind
;
} // verus!
