/// Static SRAM budget for the RAZR V3 micro-kernel (256 KB).
pub const TOTAL_SRAM_BYTES: usize = 262_144;
pub const KERNEL_STACK_BYTES: usize = 16_384;

#[derive(Debug, Clone, Copy)]
pub struct MemoryBudget {
    allocated_bytes: usize,
}

impl Default for MemoryBudget {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryBudget {
    pub const fn new() -> Self {
        Self {
            allocated_bytes: KERNEL_STACK_BYTES,
        }
    }

    pub fn reserve(&mut self, bytes: usize) -> bool {
        if self.allocated_bytes.saturating_add(bytes) > TOTAL_SRAM_BYTES {
            return false;
        }
        self.allocated_bytes += bytes;
        true
    }

    pub fn free_bytes(&self) -> usize {
        TOTAL_SRAM_BYTES.saturating_sub(self.allocated_bytes)
    }

    pub fn used_bytes(&self) -> usize {
        self.allocated_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sram_budget_enforces_256kb_cap() {
        let mut mem = MemoryBudget::new();
        assert!(mem.reserve(65_536));
        assert!(!mem.reserve(TOTAL_SRAM_BYTES));
        assert!(mem.free_bytes() < TOTAL_SRAM_BYTES);
    }
}
