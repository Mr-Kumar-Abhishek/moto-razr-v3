/// Isolated micro-kernel service identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ServiceId {
    Kernel = 0,
    Compositor = 1,
    Telephony = 2,
    CameraMedia = 3,
    Connectivity = 4,
    Apps = 5,
}

impl ServiceId {
    pub const COUNT: usize = 6;

    pub const fn index(self) -> usize {
        self as usize
    }
}

/// Hardware capability bitflags enforced by the micro-kernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapRights(u16);

impl CapRights {
    pub const NONE: Self = Self(0);
    pub const DISPLAY: Self = Self(1 << 0);
    pub const CLAMSHELL: Self = Self(1 << 1);
    pub const CAMERA: Self = Self(1 << 2);
    pub const BASEBAND: Self = Self(1 << 3);
    pub const BLUETOOTH: Self = Self(1 << 4);
    pub const FLASH: Self = Self(1 << 5);
    pub const PMU: Self = Self(1 << 6);
    pub const AUDIO: Self = Self(1 << 7);
    pub const ALL: Self = Self(0x00FF);

    pub const fn bits(self) -> u16 {
        self.0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn contains(self, req: Self) -> bool {
        (self.0 & req.0) == req.0
    }
}

/// Capability table mapping each user-space server to its allowed hardware rights.
#[derive(Debug, Clone, Copy)]
pub struct CapabilityTable {
    rights: [CapRights; ServiceId::COUNT],
}

impl Default for CapabilityTable {
    fn default() -> Self {
        Self::new()
    }
}

impl CapabilityTable {
    pub const fn new() -> Self {
        Self {
            rights: [
                CapRights::ALL,                                 // Kernel
                CapRights::DISPLAY.union(CapRights::CLAMSHELL), // Compositor
                CapRights::BASEBAND.union(CapRights::AUDIO),    // Telephony
                CapRights::CAMERA
                    .union(CapRights::FLASH)
                    .union(CapRights::AUDIO), // CameraMedia
                CapRights::BLUETOOTH.union(CapRights::PMU),     // Connectivity
                CapRights::FLASH,                               // Apps
            ],
        }
    }

    pub fn check(&self, service: ServiceId, required: CapRights) -> bool {
        self.rights[service.index()].contains(required)
    }

    pub fn grant(&mut self, service: ServiceId, add: CapRights) {
        self.rights[service.index()] = self.rights[service.index()].union(add);
    }

    pub fn revoke(&mut self, service: ServiceId, remove: CapRights) {
        let cur = self.rights[service.index()].bits();
        self.rights[service.index()] = CapRights(cur & !remove.bits());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn least_privilege_capabilities_enforced() {
        let mut caps = CapabilityTable::new();
        assert!(caps.check(ServiceId::Compositor, CapRights::DISPLAY));
        assert!(!caps.check(ServiceId::Compositor, CapRights::BASEBAND));
        assert!(caps.check(ServiceId::CameraMedia, CapRights::CAMERA));
        assert!(!caps.check(ServiceId::Apps, CapRights::CAMERA));

        caps.grant(ServiceId::Apps, CapRights::AUDIO);
        assert!(caps.check(ServiceId::Apps, CapRights::AUDIO));
        caps.revoke(ServiceId::Apps, CapRights::AUDIO);
        assert!(!caps.check(ServiceId::Apps, CapRights::AUDIO));
    }
}
