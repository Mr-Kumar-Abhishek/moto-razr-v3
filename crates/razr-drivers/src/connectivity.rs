/// Bluetooth v1.2 (HSP/OBEX) + Mini-USB P2K/AT connectivity drivers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BtState {
    Off,
    OnHidden,
    Discoverable,
    ConnectedHeadset,
    ObexTransfer,
}

#[derive(Debug, Clone, Copy)]
pub struct ConnectivityDriver {
    pub bluetooth: BtState,
    pub usb_connected: bool,
    pub bt_bytes_transferred: u32,
}

impl Default for ConnectivityDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl ConnectivityDriver {
    pub const fn new() -> Self {
        Self {
            bluetooth: BtState::Off,
            usb_connected: false,
            bt_bytes_transferred: 0,
        }
    }

    pub fn set_bluetooth(&mut self, state: BtState) {
        self.bluetooth = state;
    }

    pub fn obex_send(&mut self, bytes: u32) -> bool {
        if matches!(
            self.bluetooth,
            BtState::Discoverable | BtState::ObexTransfer | BtState::OnHidden
        ) {
            self.bluetooth = BtState::ObexTransfer;
            self.bt_bytes_transferred = self.bt_bytes_transferred.saturating_add(bytes);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bluetooth_1_2_obex_requires_radio_on() {
        let mut conn = ConnectivityDriver::new();
        assert!(!conn.obex_send(1024));
        conn.set_bluetooth(BtState::Discoverable);
        assert!(conn.obex_send(4096));
        assert_eq!(conn.bt_bytes_transferred, 4096);
    }
}
