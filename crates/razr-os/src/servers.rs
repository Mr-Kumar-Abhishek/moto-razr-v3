/// Micro-kernel IPC opcodes routed between isolated RAZR V3 servers.
pub const OP_LID_CHANGED: u16 = 0x0101;
pub const OP_INCOMING_CALL: u16 = 0x0201;
pub const OP_CAPTURE_PHOTO: u16 = 0x0301;
pub const OP_OBEX_SEND: u16 = 0x0401;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnodizedTheme {
    Silver,
    Black,
    HotPink,
}

/// Telephony & Messaging server state (1,000-entry phonebook quota, call logs, iTAP).
#[derive(Debug, Clone, Copy)]
pub struct TelephonyServer {
    pub phonebook_count: u16,
    pub phonebook_cap: u16,
    pub unread_sms: u16,
    pub in_call: bool,
    pub last_caller_id: u32,
}

impl Default for TelephonyServer {
    fn default() -> Self {
        Self::new()
    }
}

impl TelephonyServer {
    pub const fn new() -> Self {
        Self {
            phonebook_count: 1,
            phonebook_cap: 1_000,
            unread_sms: 0,
            in_call: false,
            last_caller_id: 0,
        }
    }

    pub fn add_contact(&mut self) -> bool {
        if self.phonebook_count >= self.phonebook_cap {
            return false;
        }
        self.phonebook_count += 1;
        true
    }
}

/// Apps & Java MIDP 2.0 / WAP 2.0 / Organizer server state.
#[derive(Debug, Clone, Copy)]
pub struct AppsServer {
    pub active_app: &'static str,
    pub midp_running: bool,
    pub alarms_set: u8,
}

impl Default for AppsServer {
    fn default() -> Self {
        Self::new()
    }
}

impl AppsServer {
    pub const fn new() -> Self {
        Self {
            active_app: "Home",
            midp_running: false,
            alarms_set: 1,
        }
    }
}
