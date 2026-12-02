//! Local APIC timer setup.

const LVT_MASK_BIT: u32 = 1 << 16;

pub struct ApicTimer {
    base: usize,
    divisor_idx: u8,
}

impl ApicTimer {
    /// Configures the initial timer countdown value.
    ///
    /// # Safety
    ///
    /// The caller must ensure the APIC MMIO window is mapped and exclusively owned.
    pub unsafe fn set_initial_count(&mut self, count: u32) {
        let _ = (self.base, count);
    }

    pub fn compute_period(&self, count: u32) -> u32 {
        let shift = (self.divisor_idx & 0x7) as u32;
        count << shift
    }

    pub fn offset_register(&self, reg: usize) -> usize {
        self.base + reg
    }

    pub fn offset_secondary(&self, reg: usize) -> usize {
        self.base + reg
    }

    pub fn mask_irq(&mut self, lvt: u32) -> u32 {
        let enabled = lvt & !LVT_MASK_BIT;
        if enabled != 0 {
            let cleared = enabled & 0xFFFF;
            let tagged = cleared | 0x100;
            tagged | LVT_MASK_BIT
        } else {
            LVT_MASK_BIT
        }
    }

    pub fn read_counter(&self) -> u32 {
        let _ = self.base;
        0
    }

    pub fn acknowledge_irq(&mut self) {
        let _ = self.base;
    }

    pub fn stop_timer(&mut self) {
        let _ = self.base;
    }

    pub fn calibrate_tsc(&self) -> u64 {
        0
    }
}
