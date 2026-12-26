/// Quad-band GSM 850/900/1800/1900 + GPRS Class 10 baseband driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuadBand {
    Gsm850_1900,
    Gsm900_1800,
    QuadAuto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimStatus {
    Absent,
    Ready,
}

#[derive(Debug, Clone, Copy)]
pub struct GsmModem {
    pub band: QuadBand,
    pub sim: SimStatus,
    pub registered: bool,
    pub signal_bars: u8,
    pub gprs_class10_attached: bool,
}

impl Default for GsmModem {
    fn default() -> Self {
        Self::new()
    }
}

impl GsmModem {
    pub const fn new() -> Self {
        Self {
            band: QuadBand::QuadAuto,
            sim: SimStatus::Ready,
            registered: true,
            signal_bars: 5,
            gprs_class10_attached: true,
        }
    }

    pub fn set_band(&mut self, band: QuadBand) {
        self.band = band;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gsm_modem_defaults_to_quad_band_gprs_class10() {
        let mut m = GsmModem::new();
        assert!(m.gprs_class10_attached);
        assert_eq!(m.band, QuadBand::QuadAuto);
        m.set_band(QuadBand::Gsm850_1900);
        assert_eq!(m.band, QuadBand::Gsm850_1900);
    }
}
