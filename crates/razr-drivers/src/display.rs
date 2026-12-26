use razr_arch::mmio::WriteOnly;

pub const MAIN_WIDTH: usize = 176;
pub const MAIN_HEIGHT: usize = 220;
pub const MAIN_COLORS: u32 = 262_144; // 18-bit RGB666

pub const EXT_WIDTH: usize = 96;
pub const EXT_HEIGHT: usize = 80;
pub const EXT_COLORS: u32 = 65_536; // 16-bit RGB565

const MAIN_LCD_MMIO_BASE: usize = 0x5000_1000;
const EXT_LCD_MMIO_BASE: usize = 0x5000_2000;

/// 18-bit RGB666 color packed in a u32 (for 2.2" 176x220 262K-color internal TFT).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb666(pub u32);

impl Rgb666 {
    pub const BLACK: Self = Self(0x00_0000);
    pub const SILVER: Self = Self(0x30_3234);
    pub const RAZR_BLUE: Self = Self(0x08_243F);
    pub const EL_CYAN: Self = Self(0x0A_333F);
    pub const WHITE: Self = Self(0x3F_3F3F);
}

/// 16-bit RGB565 color (for 96x80 65K-color external CSTN CLI display).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb565(pub u16);

impl Rgb565 {
    pub const BLACK: Self = Self(0x0000);
    pub const RAZR_BLUE: Self = Self(0x02BF);
    pub const AMBER: Self = Self(0xFD20);
    pub const WHITE: Self = Self(0xFFFF);
}

/// Dual-display hardware controller (176x220 Main TFT + 96x80 External CLI CSTN).
#[derive(Debug, Clone, Copy)]
pub struct DualDisplayDriver {
    pub main_active: bool,
    pub main_backlight: u8,
    pub ext_active: bool,
    pub ext_mirror_mode: bool,
    pub main_frames_flushed: u32,
    pub ext_frames_flushed: u32,
    pub last_status_hash: u32,
}

impl Default for DualDisplayDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl DualDisplayDriver {
    pub const fn new() -> Self {
        Self {
            main_active: true,
            main_backlight: 80,
            ext_active: false,
            ext_mirror_mode: false,
            main_frames_flushed: 0,
            ext_frames_flushed: 0,
            last_status_hash: 0,
        }
    }

    /// Route active display based on clamshell lid state.
    pub fn set_lid_open(&mut self, open: bool) {
        self.main_active = open;
        self.main_backlight = if open { 80 } else { 0 };
        self.ext_active = !open;
        if open {
            self.ext_mirror_mode = false;
        }
    }

    /// Flush a status text line to whichever display is currently active.
    pub fn flush_line(&mut self, text: &[u8]) {
        let mut h: u32 = 2166136261;
        for &b in text {
            h ^= b as u32;
            h = h.wrapping_mul(16777619);
        }
        self.last_status_hash = h;
        if self.main_active {
            self.main_frames_flushed = self.main_frames_flushed.saturating_add(1);
        }
        if self.ext_active {
            self.ext_frames_flushed = self.ext_frames_flushed.saturating_add(1);
        }
    }

    /// Write active display register state to MMIO.
    ///
    /// # Safety
    /// Caller must ensure MMIO addresses are valid on target hardware.
    pub unsafe fn flush_mmio(&self) {
        let main_reg = WriteOnly::<u32>::new(MAIN_LCD_MMIO_BASE);
        let ext_reg = WriteOnly::<u32>::new(EXT_LCD_MMIO_BASE);
        unsafe {
            main_reg.write(((self.main_active as u32) << 8) | self.main_backlight as u32);
            ext_reg.write(((self.ext_active as u32) << 8) | self.ext_mirror_mode as u32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_display_specs_and_lid_routing() {
        assert_eq!(MAIN_WIDTH, 176);
        assert_eq!(MAIN_HEIGHT, 220);
        assert_eq!(MAIN_COLORS, 262_144);
        assert_eq!(EXT_WIDTH, 96);
        assert_eq!(EXT_HEIGHT, 80);
        assert_eq!(EXT_COLORS, 65_536);

        let mut disp = DualDisplayDriver::new();
        disp.flush_line(b"HELLO MOTO");
        assert_eq!(disp.main_frames_flushed, 1);
        assert_eq!(disp.ext_frames_flushed, 0);

        disp.set_lid_open(false);
        disp.flush_line(b"CALLER: MOTO");
        assert!(!disp.main_active);
        assert!(disp.ext_active);
        assert_eq!(disp.ext_frames_flushed, 1);
    }
}
