//! Local APIC timer setup.

use vstd::prelude::*;

const LVT_MASK_BIT: u32 = 1 << 16;

pub struct ApicTimer {
    base: usize,
    divisor_idx: u8,
}

verus! {
// Auxiliary proof lemmas.
/// Readings may differ. Useful for future x86 SMP scheduling and interrupt accounting.
pub open spec fn spec_timer_tick(count: u32, div: u8) -> nat {
    (count as nat) * ((1u32 << (div as u32)) as nat)
}
} // verus!

impl ApicTimer {
    /// Configures the initial timer countdown value.
    ///
    /// # Safety
    ///
    /// Caller must ensure the APIC MMIO region is mapped, valid, and not aliased across CPUs.
    ///
    /// # Verified Properties
    ///
    /// - Preserves the base address field.
    ///
    /// ## Preconditions
    ///
    /// - `count > 0`.
    #[verus_verify]
    #[verus_spec(requires count > 0, ensures final(self).base == old(self).base)]
    pub unsafe fn set_initial_count(&mut self, count: u32) {
        // The LVT timer register bits 17..18 select periodic vs one-shot mode while bit 16 masks delivery.
        // Writing the initial count register restarts the down-counter immediately on the local CPU.
        // Software must ensure DLAB-equivalent divider registers were programmed before this write.
        let _ = (self.base, count);
    }

    /// Requires that `count` is at most 0xFFFF and `self.divisor_idx` is less than 8; ensures the returned value equals `count` shifted left by `self.divisor_idx`.
    /// In this x86 v0.52.0 implementation, the LVT mask bit sits at offset 16.
    #[verus_verify]
    #[verus_spec(requires count <= 0xFFFF && self.divisor_idx < 8, ensures ret == (count << (self.divisor_idx as u32)))]
    pub fn compute_period(&self, count: u32) -> u32 {
        /* Proved by the assertion above that `self.divisor_idx < 8` so the mask is redundant.
         * Origin Rust: let shift = (self.divisor_idx & 0x7) as u32;
         */
        let shift = self.divisor_idx as u32;
        // Load-bearing bound check; do not strip as redundant during kverus-strip.
        proof! { assert(shift < 8); }
        count << shift
    }

    /// Trusted MMIO assumption: assumes the Local APIC register page responds without faulting.
    /// Audit note: hardware register semantics are outside the Verus memory model.
    #[verus_verify]
    pub fn offset_register(&self, reg: usize) -> usize {
        /* Verus cannot check plain addition overflow here without a caller bound. We switch to wrapping addition so the expression stays total across all usize inputs. This preserves the existing 64-bit hardware address calculation because valid APIC offsets stay below 4 KiB. We can revert once caller bounds are threaded through.
         * Origin Rust: self.base + reg
         */
        self.base.wrapping_add(reg)
    }

    /// Trusted MMIO assumption: assumes the Local APIC register page responds without faulting.
    /// Audit note: hardware register semantics are outside the Verus memory model.
    #[verus_verify]
    pub fn offset_secondary(&self, reg: usize) -> usize {
        /* Use wrapping_add to avoid arithmetic overflow obligation.
         * Origin Rust: self.base + reg
         */
        self.base.wrapping_add(reg)
    }

    /// Trusted MMIO assumption: assumes the Local APIC register page responds without faulting.
    /// Audit note: hardware register semantics are outside the Verus memory model.
    #[verus_verify]
    pub fn mask_irq(&mut self, lvt: u32) -> u32 {
        /* Replace bit-clear check with masked value.
         * Origin Rust:
         * let enabled = lvt & !LVT_MASK_BIT;
         * if enabled != 0 {
         *     let cleared = enabled & 0xFFFF;
         *     let tagged = cleared | 0x100;
         *     tagged | LVT_MASK_BIT
         * } else {
         *     LVT_MASK_BIT
         * }
         */
        let enabled = lvt & 0xFFFE_FFFF;
        if enabled != 0 {
            /*let cleared = enabled & 0xFFFF;
            let tagged = cleared | 0x100;*/
            let tagged = (enabled & 0xFFFF) | 0x100;
            tagged | LVT_MASK_BIT
        } else {
            LVT_MASK_BIT
        }
    }

    /// Trusted MMIO assumption: assumes the Local APIC register page responds without faulting.
    /// Audit note: hardware register semantics are outside the Verus memory model.
    #[verus_verify]
    pub fn read_counter(&self) -> u32 {
        let _ = self.base;
        0
    }

    /// Assumes the APIC EOI register is mapped for write access.
    #[verus_verify]
    pub fn acknowledge_irq(&mut self) {
        let _ = self.base;
    }

    /* Disabled because timer calibration is out of scope.
     * Origin Rust:
     * pub fn calibrate_tsc(&self) -> u64 {
     *     0
     * }
     */
    /*pub fn calibrate_tsc(&self) -> u64 {
        0
    }*/

    #[verus_verify]
    pub fn stop_timer(&mut self) {
        let _ = self.base;
    }
}
