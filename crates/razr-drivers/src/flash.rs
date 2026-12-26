/// 5.5 MB internal NOR flash controller (1,408 x 4 KB sectors).
pub const NOR_FLASH_BYTES: usize = 5_767_168;

#[derive(Debug, Clone, Copy)]
pub struct NorFlashMmio {
    pub sector_count: usize,
    pub write_ops: u32,
}

impl Default for NorFlashMmio {
    fn default() -> Self {
        Self::new()
    }
}

impl NorFlashMmio {
    pub const fn new() -> Self {
        Self {
            sector_count: NOR_FLASH_BYTES / 4_096,
            write_ops: 0,
        }
    }

    pub fn record_write(&mut self) {
        self.write_ops = self.write_ops.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nor_flash_has_1408_sectors() {
        let mut f = NorFlashMmio::new();
        assert_eq!(f.sector_count, 1_408);
        f.record_write();
        assert_eq!(f.write_ops, 1);
    }
}
