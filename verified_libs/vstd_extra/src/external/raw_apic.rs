//! Opaque external wrapper for ApicTimerReg.

use vstd::prelude::*;

verus! {
/// Opaque external wrapper for ApicTimerReg.
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExApicTimerReg(::x86::apic::ApicTimerReg);
} // verus!
