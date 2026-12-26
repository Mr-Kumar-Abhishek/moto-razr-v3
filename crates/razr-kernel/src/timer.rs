/// 1 kHz micro-kernel tick timer and clamshell backlight inactivity timeout.
#[derive(Debug, Clone, Copy)]
pub struct SystemTimer {
    pub ticks_ms: u64,
    pub last_activity_ms: u64,
    pub backlight_timeout_ms: u64,
}

impl Default for SystemTimer {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemTimer {
    pub const fn new() -> Self {
        Self {
            ticks_ms: 0,
            last_activity_ms: 0,
            backlight_timeout_ms: 15_000,
        }
    }

    pub fn advance(&mut self, delta_ms: u64) {
        self.ticks_ms = self.ticks_ms.saturating_add(delta_ms);
    }

    pub fn mark_activity(&mut self) {
        self.last_activity_ms = self.ticks_ms;
    }

    pub fn is_backlight_expired(&self) -> bool {
        self.ticks_ms.saturating_sub(self.last_activity_ms) >= self.backlight_timeout_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_tracks_backlight_timeout() {
        let mut t = SystemTimer::new();
        t.advance(10_000);
        assert!(!t.is_backlight_expired());
        t.advance(5_000);
        assert!(t.is_backlight_expired());
        t.mark_activity();
        assert!(!t.is_backlight_expired());
    }
}
