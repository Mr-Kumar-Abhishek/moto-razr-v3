/// Clamshell lid state from the RAZR V3 Hall-effect sensor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LidState {
    Open,
    Closed,
}

/// Etched anodized-aluminum keypad keys on the Motorola RAZR V3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RazrKey {
    Digit(u8),
    Star,
    Hash,
    SoftLeft,
    SoftRight,
    CenterSelect,
    NavUp,
    NavDown,
    NavLeft,
    NavRight,
    Send,
    EndPower,
    CameraShortcut,
    VoiceKey,
}

/// Controls the clamshell lid sensor, etched keypad matrix, and blue EL backlight.
#[derive(Debug, Clone, Copy)]
pub struct ClamshellController {
    pub lid: LidState,
    pub blue_el_backlight_pct: u8,
    pub keypad_locked: bool,
}

impl Default for ClamshellController {
    fn default() -> Self {
        Self::new()
    }
}

impl ClamshellController {
    pub const fn new() -> Self {
        Self {
            lid: LidState::Open,
            blue_el_backlight_pct: 100,
            keypad_locked: false,
        }
    }

    pub fn set_lid(&mut self, state: LidState) {
        self.lid = state;
        match state {
            LidState::Open => {
                self.blue_el_backlight_pct = 100;
                self.keypad_locked = false;
            }
            LidState::Closed => {
                self.blue_el_backlight_pct = 0;
                self.keypad_locked = true;
            }
        }
    }

    pub fn set_el_backlight(&mut self, pct: u8) {
        if self.lid == LidState::Open {
            self.blue_el_backlight_pct = if pct > 100 { 100 } else { pct };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blue_el_backlight_tracks_clamshell_lid() {
        let mut ctrl = ClamshellController::new();
        assert_eq!(ctrl.blue_el_backlight_pct, 100);
        ctrl.set_lid(LidState::Closed);
        assert_eq!(ctrl.blue_el_backlight_pct, 0);
        assert!(ctrl.keypad_locked);
        ctrl.set_lid(LidState::Open);
        assert_eq!(ctrl.blue_el_backlight_pct, 100);
        assert!(!ctrl.keypad_locked);
    }
}
