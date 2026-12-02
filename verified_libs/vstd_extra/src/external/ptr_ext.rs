//! Pointer helpers.

use vstd::prelude::*;

verus! {
/// See [`<*mut T>::is_aligned`](https://doc.rust-lang.org/core/primitive.pointer.html#method.is_aligned).
pub assume_specification<T>[ <*mut T>::is_aligned ](p: *mut T) -> bool
    opens_invariants none
    no_unwind
;
} // verus!
