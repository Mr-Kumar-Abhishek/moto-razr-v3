/// Rear VGA 0.3 MP camera (640x480 photo, QCIF 176x144 video, 4x digital zoom).
pub const VGA_WIDTH: u16 = 640;
pub const VGA_HEIGHT: u16 = 480;
pub const QCIF_WIDTH: u16 = 176;
pub const QCIF_HEIGHT: u16 = 144;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureMode {
    PhotoVga,
    VideoQcif,
}

#[derive(Debug, Clone, Copy)]
pub struct VgaCameraDriver {
    pub active: bool,
    pub mode: CaptureMode,
    pub zoom_x: u8,
    pub external_mirror_active: bool,
    pub shots_taken: u32,
}

impl Default for VgaCameraDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl VgaCameraDriver {
    pub const fn new() -> Self {
        Self {
            active: false,
            mode: CaptureMode::PhotoVga,
            zoom_x: 1,
            external_mirror_active: false,
            shots_taken: 0,
        }
    }

    pub fn open_viewfinder(&mut self, lid_open: bool) {
        self.active = true;
        self.external_mirror_active = !lid_open;
    }

    pub fn set_zoom(&mut self, zoom: u8) {
        self.zoom_x = zoom.clamp(1, 4);
    }

    /// Capture a VGA frame (returns estimated compressed JPEG/3GP byte size).
    pub fn capture(&mut self) -> u32 {
        self.shots_taken = self.shots_taken.saturating_add(1);
        match self.mode {
            CaptureMode::PhotoVga => 48_000,
            CaptureMode::VideoQcif => 128_000,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vga_camera_supports_closed_lid_mirror_and_4x_zoom() {
        let mut cam = VgaCameraDriver::new();
        cam.open_viewfinder(false);
        assert!(cam.external_mirror_active);
        cam.set_zoom(8);
        assert_eq!(cam.zoom_x, 4);
        assert_eq!(cam.capture(), 48_000);
        assert_eq!(cam.shots_taken, 1);
    }
}
