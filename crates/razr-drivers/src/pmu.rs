/// Motorola RAZR V3 BA700 Li-Ion 680 mAh battery PMU driver (280h standby, 7h talk).
pub const BATTERY_CAPACITY_MAH: u16 = 680;
pub const MAX_STANDBY_HOURS: u16 = 280;
pub const MAX_TALK_HOURS: u16 = 7;

#[derive(Debug, Clone, Copy)]
pub struct PmuDriver {
    pub percent: u8,
    pub millivolts: u16,
    pub charging_usb: bool,
}

impl Default for PmuDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl PmuDriver {
    pub const fn new() -> Self {
        Self {
            percent: 92,
            millivolts: 4_080,
            charging_usb: false,
        }
    }

    pub fn set_usb_charging(&mut self, charging: bool) {
        self.charging_usb = charging;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pmu_models_680mah_ba700() {
        assert_eq!(BATTERY_CAPACITY_MAH, 680);
        let mut pmu = PmuDriver::new();
        pmu.set_usb_charging(true);
        assert!(pmu.charging_usb);
    }
}
